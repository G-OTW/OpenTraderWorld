"""Lab code sandbox: runs one Python script per request, in a fresh process, in a temp dir.

Standard library only. The Lab (core) is the only caller: this service sits alone on an
internal network with core, with no route out, no published port, no volume from the app
and no secret. Every input file comes in the request; every file the script writes under
`out/` goes back in the answer, then the job directory is removed.

    GET  /health  -> {ok, python, packages: [{name, version}], requested: [name], extra: [line]}
    POST /run     {code, files: [{path, data (base64)}], timeout_s, output_max_bytes}
                  -> {exit_code, timed_out, stdout, stderr, duration_ms,
                      files: [{path, data (base64), size}], truncated, stdout_truncated,
                      stderr_truncated}
"""

import base64
import importlib.metadata
import json
import os
import re
import resource
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.environ.get("OTW_SANDBOX_WORK", "/work")
PORT = int(os.environ.get("OTW_SANDBOX_PORT", "8000"))
# Jobs that run at the same time; the next one waits for a free slot.
MAX_JOBS = max(1, int(os.environ.get("OTW_SANDBOX_MAX_JOBS", "2")))
# Largest request body (inputs included).
MAX_REQUEST = 512 * 1024 * 1024
MAX_TIMEOUT = 1800
# What is read back of stdout and stderr; the files themselves are capped by RLIMIT_FSIZE.
STREAM_CAP = 10 * 1024 * 1024
INPUT_PREFIXES = ("data/", "tables/", "pieces/")
SLOTS = threading.BoundedSemaphore(MAX_JOBS)


def requirement_names(path):
    """Package names of a requirements file (comments and blank lines skipped)."""
    names = []
    lines = []
    try:
        with open(path, encoding="utf-8") as f:
            for raw in f:
                line = raw.strip()
                if not line or line.startswith("#"):
                    continue
                lines.append(line)
                m = re.match(r"[A-Za-z0-9][A-Za-z0-9._-]*", line)
                if m:
                    names.append(m.group(0))
    except FileNotFoundError:
        pass
    return names, lines


def installed():
    seen = {}
    for d in importlib.metadata.distributions():
        name = d.metadata.get("Name")
        if name and name.lower() not in seen:
            seen[name.lower()] = {"name": name, "version": d.version}
    return sorted(seen.values(), key=lambda p: p["name"].lower())


BASE_NAMES, _ = requirement_names(os.path.join(HERE, "requirements.txt"))
EXTRA_NAMES, EXTRA_LINES = requirement_names(os.path.join(HERE, "requirements-extra.txt"))
PACKAGES = installed()


def health():
    return {
        "ok": True,
        "python": sys.version.split()[0],
        "packages": PACKAGES,
        "requested": BASE_NAMES + EXTRA_NAMES,
        "extra": EXTRA_LINES,
    }


def safe_input_path(root, rel):
    """The absolute path of an input file inside `root`, or None when it would leave it."""
    if not isinstance(rel, str) or not rel or rel.startswith("/") or "\\" in rel or "\x00" in rel:
        return None
    if rel != "inputs.json" and not rel.startswith(INPUT_PREFIXES):
        return None
    parts = rel.split("/")
    if any(p in ("", ".", "..") for p in parts):
        return None
    full = os.path.normpath(os.path.join(root, rel))
    if not full.startswith(root + os.sep):
        return None
    return full


def read_capped(path, cap):
    try:
        with open(path, "rb") as f:
            data = f.read(cap + 1)
    except FileNotFoundError:
        return "", False
    cut = len(data) > cap
    return data[:cap].decode("utf-8", "replace"), cut


def collect_outputs(out_dir, max_bytes):
    files = []
    total = 0
    truncated = False
    for dirpath, dirnames, filenames in os.walk(out_dir, followlinks=False):
        dirnames.sort()
        for name in sorted(filenames):
            full = os.path.join(dirpath, name)
            if os.path.islink(full) or not os.path.isfile(full):
                continue
            size = os.path.getsize(full)
            if total + size > max_bytes:
                truncated = True
                continue
            with open(full, "rb") as f:
                data = f.read()
            total += len(data)
            rel = os.path.relpath(full, out_dir).replace(os.sep, "/")
            files.append({"path": rel, "size": len(data), "data": base64.b64encode(data).decode("ascii")})
    return files, truncated


def run_job(job):
    code = job.get("code")
    if not isinstance(code, str) or not code.strip():
        raise ValueError("code is required")
    timeout = int(job.get("timeout_s") or 120)
    timeout = max(1, min(timeout, MAX_TIMEOUT))
    max_bytes = int(job.get("output_max_bytes") or 50 * 1024 * 1024)
    max_bytes = max(1024, max_bytes)
    root = tempfile.mkdtemp(prefix="job-", dir=WORK)
    try:
        for f in job.get("files") or []:
            path = safe_input_path(root, f.get("path"))
            if path is None:
                raise ValueError("input path refused: %r" % (f.get("path"),))
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as out:
                out.write(base64.b64decode(f.get("data") or ""))
        os.makedirs(os.path.join(root, "out"), exist_ok=True)
        logs = os.path.join(root, ".logs")
        os.makedirs(logs)
        home = os.path.join(root, ".home")
        os.makedirs(home)
        script = os.path.join(root, "script.py")
        with open(script, "w", encoding="utf-8") as s:
            s.write(code)
        env = {
            "HOME": home,
            "PATH": "/usr/local/bin:/usr/bin:/bin",
            "LANG": "C.UTF-8",
            "MPLBACKEND": "Agg",
            "MPLCONFIGDIR": os.path.join(home, "mpl"),
            "TMPDIR": os.path.join(home),
            "PYTHONUNBUFFERED": "1",
            "PYTHONDONTWRITEBYTECODE": "1",
        }

        def limits():
            # Each file the script writes, its output included, stays under the output cap.
            resource.setrlimit(resource.RLIMIT_FSIZE, (max_bytes, max_bytes))
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))

        started = time.monotonic()
        timed_out = False
        with open(os.path.join(logs, "stdout"), "wb") as so, open(os.path.join(logs, "stderr"), "wb") as se:
            proc = subprocess.Popen(
                [sys.executable, "script.py"],
                cwd=root,
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=so,
                stderr=se,
                start_new_session=True,
                preexec_fn=limits,
                close_fds=True,
            )
            try:
                proc.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
            # The whole process group goes, finished or not: nothing outlives its job.
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            proc.wait()
        duration_ms = int((time.monotonic() - started) * 1000)
        stdout, stdout_cut = read_capped(os.path.join(logs, "stdout"), STREAM_CAP)
        stderr, stderr_cut = read_capped(os.path.join(logs, "stderr"), STREAM_CAP)
        if timed_out:
            stderr += "\n[killed: the script ran past its %d s timeout]\n" % timeout
        files, truncated = collect_outputs(os.path.join(root, "out"), max_bytes)
        return {
            "exit_code": proc.returncode,
            "timed_out": timed_out,
            "stdout": stdout,
            "stderr": stderr,
            "stdout_truncated": stdout_cut,
            "stderr_truncated": stderr_cut,
            "duration_ms": duration_ms,
            "files": files,
            "truncated": truncated,
        }
    finally:
        shutil.rmtree(root, ignore_errors=True)


class Handler(BaseHTTPRequestHandler):
    server_version = "otw-lab-sandbox"

    def log_message(self, fmt, *args):
        sys.stderr.write("%s %s\n" % (self.log_date_time_string(), fmt % args))

    def answer(self, status, body):
        data = json.dumps(body).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path == "/health":
            self.answer(200, health())
        else:
            self.answer(404, {"error": "not found"})

    def do_POST(self):
        if self.path != "/run":
            self.answer(404, {"error": "not found"})
            return
        try:
            length = int(self.headers.get("Content-Length") or 0)
        except ValueError:
            length = -1
        if length <= 0 or length > MAX_REQUEST:
            self.answer(400, {"error": "a JSON body up to %d bytes is required" % MAX_REQUEST})
            return
        try:
            job = json.loads(self.rfile.read(length))
        except ValueError:
            self.answer(400, {"error": "the body is not JSON"})
            return
        with SLOTS:
            try:
                result = run_job(job)
            except ValueError as e:
                self.answer(400, {"error": str(e)})
                return
            except Exception as e:  # noqa: BLE001 (the caller gets the reason, the job is gone)
                self.answer(500, {"error": "the job failed: %s" % e})
                return
        self.answer(200, result)


def main():
    os.makedirs(WORK, exist_ok=True)
    server = ThreadingHTTPServer(("0.0.0.0", PORT), Handler)
    server.daemon_threads = True
    sys.stderr.write("lab sandbox listening on :%d, %d job slot(s)\n" % (PORT, MAX_JOBS))
    server.serve_forever()


if __name__ == "__main__":
    main()

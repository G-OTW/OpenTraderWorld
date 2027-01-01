# Lab code sandbox: a Python interpreter with the usual research packages and a tiny HTTP
# server (server.py, standard library only) that runs one script per request.
#
# Optional, built and started on the host only when asked for:
#   docker compose ... --profile lab up -d lab-sandbox core
# Extra packages: one per line in requirements-extra.txt (Lab > code sandbox, or by hand),
# installed here at build time, so a change needs a rebuild. The running container never
# installs anything and has no network route out.
FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PIP_NO_CACHE_DIR=1 \
    PIP_DISABLE_PIP_VERSION_CHECK=1 \
    MPLBACKEND=Agg

WORKDIR /opt/sandbox
COPY requirements.txt requirements-extra.txt ./
RUN pip install -r requirements.txt \
 && pip install -r requirements-extra.txt
COPY server.py ./

# Non-root, no home to keep: every job gets its own directory on the /work tmpfs.
RUN useradd --uid 10001 --no-create-home --shell /usr/sbin/nologin sandbox
USER 10001
EXPOSE 8000
CMD ["python", "-I", "/opt/sandbox/server.py"]

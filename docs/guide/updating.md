# Updating

OpenTraderWorld tells you when a new version is available in **Settings → Update app** (it checks GitHub). The app **cannot update itself by design** (it runs without shell or Docker access, to keep the attack surface small), so updates are a couple of commands on the host.

## Before you update

1. **Take a database backup**: see [Backup & restore](/guide/backup-restore).
2. Skim the release notes for breaking changes.

## Which install do you have?

Look at your install directory:

- Only `deploy/` inside, no `.git`: **image install** (the one-command installer, or
  `setup.sh` without `--build`). This is the default.
- `core/`, `frontend/` and a `.git`: **source build** (`install.sh --build`, or a clone
  plus `./setup.sh --build`).
- The `otw` command works on the machine: **server install** (the
  [server installer](/guide/hosting/when-it-breaks#installer-options)).

## Server install {#server-install}

One command:

```bash
otw update
```

It looks up the newest release on GitHub and stops if you already run it. Otherwise it
takes a full backup into `/var/backups/otw`, replaces the files in `deploy/` with the
release's (except `.env`, `network.env` and `dns.env`), pulls the images, restarts, and
updates the `otw` command itself. It then waits a few minutes for your address to answer
on `/api/health`; if it never does, it puts the previous files and images back and
restarts them. To go back to the backup by hand, see
[`otw restore`](/guide/backup-restore#server-installs).

An `otw` command from 0.0.17 or earlier only pulls the images already pinned in `deploy/`, so
it never moves to a new version. Replace it once, then update:

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/deploy/otw -o /tmp/otw
sudo install -m 755 /tmp/otw /usr/local/bin/otw
otw update
```

## Image install

Nothing is built and there is no git checkout, so refresh `deploy/` from the release
(that is where the new image tags are pinned), then pull and restart:

```bash
cd /path/to/opentraderworld
TMP=$(mktemp -d)
curl -fsSL https://codeload.github.com/G-OTW/OpenTraderWorld/tar.gz/master | tar -xz -C "$TMP"
cp -R "$TMP"/*/deploy/. deploy/
rm -rf "$TMP"
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  pull
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d
```

Your configuration survives: `.env`, `network.env` and `dns.env` are not part of the
release, so the copy never overwrites them. Everything else in `deploy/` is replaced by
the new version, which is the point: local edits to `docker-compose.yml` or `Caddyfile`
are lost, keep them in a patch if you need them.

## Source build

Refresh the checkout, then rebuild:

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

::: warning Use `git reset --hard`, not `git pull`
Each release is published as a fresh snapshot of the repository, so `git pull` reports
"divergent branches" and fails. `git reset --hard origin/master` makes your checkout
match the new release exactly. Your data and configuration are untouched: they live in
Docker volumes and in `.env` / `network.env`, which are not tracked by git. If you edited
tracked files locally, stash them first (`git stash`).

A clone made by `install.sh --build --ref <tag>` follows only that tag: run
`git fetch origin master`, then `git reset --hard FETCH_HEAD` instead.
:::

To pull the published images instead of rebuilding from your checkout, add
`-f deploy/docker-compose.images.yml` and use `pull` + `up -d` as in the image install.

That's it:

- Containers are recreated with the new version and restarted.
- **Database migrations run automatically** on the new core container's first boot.
- Your data is untouched: it lives in Docker volumes, independent of the images.

The app is briefly offline while containers recreate. The same commands are also shown in **Settings → Update app**: replace the `/path/to/` placeholder with your install directory.

## One-off: OAuth for AI agents (0.0.16) {#oauth-caddyfile}

OAuth sign-in for MCP clients needs the discovery documents under `/.well-known/oauth-*`
to reach core. The image install procedure above, `otw update` and source builds bring the new
`deploy/Caddyfile` with them, as do new installs. A Caddyfile you keep by hand needs this
block, or everything works except OAuth. Add it just before the
`# Everything else → static frontend` line:

```
	handle /.well-known/oauth-* {
		header Content-Security-Policy "default-src 'none'; frame-ancestors 'none'"
		reverse_proxy core:8080
	}
```

Then recreate Caddy (a reload is not enough: most editors replace the file, and the
container keeps the old one). Image install:

```bash
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d --force-recreate caddy
```

Source build:

```bash
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d --force-recreate caddy
```

## One-off: retire the bootstrap password {#retire-bootstrap-password}

If core logs this on startup, it is talking to you:

```
OTW_ADMIN_PASSWORD is still set but the admin account already exists.
```

`setup.sh` creates the admin from `deploy/.env` on first boot and then blanks that line. On
an install made before it did so, when it could not confirm the account within about two
minutes, or when you answered `n` to `Bring the stack up now?`, the value is still sitting in the file, and in the
container's environment where `docker inspect` hands it to anyone who can reach the Docker
daemon. It grants nothing at this point, it is simply one more copy of a password on disk.

```bash
sed -i.bak 's/^OTW_ADMIN_PASSWORD=.*/OTW_ADMIN_PASSWORD=/' deploy/.env
chmod 600 deploy/.env && rm -f deploy/.env.bak
```

Then recreate core so it drops out of the environment too. Image install:

```bash
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d core
```

Source build:

```bash
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d core
```

On a server install, `otw restart` does the same.

Keep `OTW_ADMIN_USER`: an empty password makes the whole bootstrap a no-op, which is what you
want, and the line still documents how a headless install creates its first account.

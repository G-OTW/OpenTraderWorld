# Mise à jour

OpenTraderWorld vous signale quand une nouvelle version est disponible dans **Paramètres → Mettre à jour l'app** (il interroge GitHub). L'application **ne peut pas se mettre à jour elle-même, par conception** (elle tourne sans accès au shell ni à Docker, pour limiter la surface d'attaque) : les mises à jour sont donc quelques commandes sur l'hôte.

## Avant de mettre à jour

1. **Faites une sauvegarde de la base** : voir [Sauvegarde et restauration](/fr/guide/backup-restore).
2. Parcourez les notes de version pour repérer d'éventuels changements incompatibles.

## Quelle installation avez-vous ?

Regardez votre dossier d'installation :

- Uniquement `deploy/` à l'intérieur, pas de `.git` : **installation par images** (l'installateur en une commande, ou
  `setup.sh` sans `--build`). C'est le cas par défaut.
- `core/`, `frontend/` et un `.git` : **build depuis les sources** (`install.sh --build`, ou un clone
  plus `./setup.sh --build`).
- La commande `otw` fonctionne sur la machine : **installation serveur**
  ([installateur serveur](/fr/guide/hosting/when-it-breaks#installer-options)).

## Installation serveur {#server-install}

Une seule commande :

```bash
otw update
```

Elle cherche la dernière version publiée sur GitHub et s'arrête si vous l'avez déjà. Sinon elle
fait une sauvegarde complète dans `/var/backups/otw`, remplace les fichiers de `deploy/` par ceux
de la version (sauf `.env`, `network.env` et `dns.env`), récupère les images, redémarre, et met à
jour la commande `otw` elle-même. Elle attend ensuite quelques minutes que votre adresse réponde
sur `/api/health` ; si elle ne répond jamais, elle remet les fichiers et les images précédents et
les redémarre. Pour revenir à la sauvegarde à la main, voir
[`otw restore`](/fr/guide/backup-restore#server-installs).

Une commande `otw` de la 0.0.17 ou antérieure ne fait que retélécharger les images déjà
fixées dans `deploy/` : elle ne passe jamais à une nouvelle version. Remplacez-la une fois,
puis mettez à jour :

```bash
curl -fsSL https://raw.githubusercontent.com/G-OTW/OpenTraderWorld/master/deploy/otw -o /tmp/otw
sudo install -m 755 /tmp/otw /usr/local/bin/otw
otw update
```

## Installation par images

Rien n'est construit et il n'y a pas de dépôt git, donc actualisez `deploy/` depuis la version publiée
(c'est là que les nouveaux tags d'images sont fixés), puis récupérez les images et redémarrez :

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

Votre configuration est conservée : `.env`, `network.env` et `dns.env` ne font pas partie de la
version publiée, la copie ne les écrase donc jamais. Tout le reste de `deploy/` est remplacé par
la nouvelle version, c'est le but : les modifications locales de `docker-compose.yml` ou de `Caddyfile`
sont perdues, gardez-les dans un patch si besoin.

## Build depuis les sources

Actualisez le dépôt, puis reconstruisez :

```bash
cd /path/to/OpenTraderWorld
git fetch origin
git reset --hard origin/master
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env \
  up -d --build
```

::: warning Utilisez `git reset --hard`, pas `git pull`
Chaque version est publiée comme un instantané neuf du dépôt, donc `git pull` signale
"divergent branches" et échoue. `git reset --hard origin/master` aligne exactement votre dépôt
sur la nouvelle version. Vos données et votre configuration ne sont pas touchées : elles vivent dans
les volumes Docker et dans `.env` / `network.env`, qui ne sont pas suivis par git. Si vous avez modifié
des fichiers suivis en local, mettez-les d'abord de côté (`git stash`).

Un clone fait par `install.sh --build --ref <tag>` ne suit que ce tag : lancez plutôt
`git fetch origin master`, puis `git reset --hard FETCH_HEAD`.
:::

Pour récupérer les images publiées au lieu de reconstruire depuis votre dépôt, ajoutez
`-f deploy/docker-compose.images.yml` et utilisez `pull` + `up -d` comme pour l'installation par images.

C'est tout :

- Les conteneurs sont recréés avec la nouvelle version et redémarrés.
- Les **migrations de base de données s'exécutent automatiquement** au premier démarrage du nouveau conteneur core.
- Vos données ne sont pas touchées : elles vivent dans des volumes Docker, indépendants des images.

L'application est brièvement hors ligne pendant la recréation des conteneurs. Les mêmes commandes sont aussi affichées dans **Paramètres → Mettre à jour l'app** : remplacez le chemin fictif `/path/to/` par votre dossier d'installation.

## Ponctuel : OAuth pour les agents IA (0.0.16) {#oauth-caddyfile}

La connexion OAuth pour les clients MCP exige que les documents de découverte sous `/.well-known/oauth-*`
atteignent le core. La procédure d'installation par images ci-dessus, `otw update` et les builds depuis les sources apportent le nouveau
`deploy/Caddyfile` avec eux, tout comme les nouvelles installations. Un Caddyfile que vous gardez à la main a besoin
de ce bloc, sinon tout fonctionne sauf OAuth. Ajoutez-le juste avant la ligne
`# Everything else → static frontend` :

```
	handle /.well-known/oauth-* {
		header Content-Security-Policy "default-src 'none'; frame-ancestors 'none'"
		reverse_proxy core:8080
	}
```

Puis recréez Caddy (un rechargement ne suffit pas : la plupart des éditeurs remplacent le fichier, et le
conteneur garde l'ancien). Installation par images :

```bash
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d --force-recreate caddy
```

Build depuis les sources :

```bash
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d --force-recreate caddy
```

## Ponctuel : retirer le mot de passe d'amorçage {#retire-bootstrap-password}

Si le core affiche ceci au démarrage, c'est à vous qu'il s'adresse :

```
OTW_ADMIN_PASSWORD is still set but the admin account already exists.
```

`setup.sh` crée l'admin depuis `deploy/.env` au premier démarrage puis vide cette ligne. Sur
une installation faite avant qu'il ne le fasse, quand il n'a pas pu confirmer le compte en deux
minutes environ, ou quand vous avez répondu `n` à `Bring the stack up now?`, la valeur est toujours dans le fichier, et dans l'environnement
du conteneur où `docker inspect` la remet à quiconque peut joindre le démon Docker. Elle ne donne plus rien à ce stade,
c'est simplement une copie de plus d'un mot de passe sur le disque.

```bash
sed -i.bak 's/^OTW_ADMIN_PASSWORD=.*/OTW_ADMIN_PASSWORD=/' deploy/.env
chmod 600 deploy/.env && rm -f deploy/.env.bak
```

Puis recréez le core pour qu'il disparaisse aussi de l'environnement. Installation par images :

```bash
docker compose -f deploy/docker-compose.yml -f deploy/docker-compose.images.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d core
```

Build depuis les sources :

```bash
docker compose -f deploy/docker-compose.yml \
  --env-file deploy/.env --env-file deploy/network.env up -d core
```

Sur une installation serveur, `otw restart` fait la même chose.

Gardez `OTW_ADMIN_USER` : un mot de passe vide rend tout l'amorçage sans effet, ce qui est le but, et la ligne
documente toujours comment une installation sans écran crée son premier compte.

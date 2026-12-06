# Fehlerbehebung

| Symptom | Wahrscheinliche Ursache / Lösung |
|---|---|
| `port is already allocated` | Der Port (80/443/5454/8443) wird von etwas anderem belegt. Setze in `deploy/network.env` einen anderen `OTW_HTTP_PORT` (oder in **Einstellungen → Netzwerk**, wenn die App sich noch öffnet) und starte dann mit beiden Env-Dateien neu, siehe [die Befehle](#port-conflict). Führe `./setup.sh` auf einer bestehenden Installation nicht erneut aus: Es erzeugt neue Geheimnisse, die nur mit gelöschten Volumes funktionieren. |
| Chrome/Edge öffnet die App nicht, Safari schon | Der Browser stellt die Adresse zwangsweise auf `https://` um, was die reinen HTTP-Modi nicht bedienen. Tippe `http://` ausdrücklich ein, oder wechsle in den [LAN-+-HTTPS-Modus](/de/config/network#lan-https). |
| Funktioniert über `localhost`, aber nicht über die IP der Maschine (macOS) | Die macOS-Firewall blockiert eingehende Verbindungen von Docker. Systemeinstellungen → Netzwerk → Firewall → Optionen… → **Docker** auf *Eingehende Verbindungen erlauben* setzen. |
| LAN + HTTPS: Zertifikat wird nicht ausgestellt | Prüfe `docker compose logs caddy`. Das DuckDNS-/Cloudflare-Token muss gültig und die Domain exakt geschrieben sein. |
| LAN + HTTPS: Domain wird auf manchen Geräten nicht aufgelöst | Dein Resolver blockiert Antworten mit privaten IPs (DNS-Rebind-Schutz). Siehe [die Lösungen](/de/config/network#dns-rebind). |
| Einrichtungsassistent erscheint nie / **Dienststatus** (Avatar-Menü) zeigt **Dienste nicht erreichbar** oder einen Dienst als **Ausgefallen** | Core erreicht Postgres nicht. Prüfe `docker compose logs core` und `logs postgres`; stelle sicher, dass `DATABASE_URL` zu `POSTGRES_PASSWORD` in `deploy/.env` passt. |
| Fehler zu `POSTGRES_PASSWORD` beim Start | `deploy/.env` fehlt oder ist leer. Führe `./setup.sh` aus, oder kopiere `.env.example` nach `.env` und fülle sie aus. |
| Öffentlicher Modus: HTTPS-Zertifikat wird nicht ausgestellt | Das DNS der Domain muss auf diesen Server zeigen, und die Ports 80/443 müssen aus dem Internet erreichbar sein. |
| Code-Änderungen erscheinen nicht | In `deploy/` neu bauen: `docker compose --env-file .env --env-file network.env up --build -d`. |
| Ausgesperrt, Passwort vergessen | Setze es über die Shell des Hosts zurück, siehe [Passwort vergessen](#forgot-password). |
| App nach falsch gewähltem Netzwerkmodus nicht erreichbar | Bearbeite `deploy/network.env` von Hand und starte neu, siehe [Modus über die CLI ändern](/de/config/network#change-mode-cli). |
| `Pool overlaps with other one on this address space` | Ein anderes Docker-Netz oder ein VPN nutzt bereits `172.28.53.0/24`, das Subnetz, das der Stack festlegt, damit core und der DNS-Proxy feste Adressen behalten. Entferne dieses Netz (`docker network ls`, dann `docker network rm`) oder gib den Bereich frei, dann starte erneut. |

## Port bereits belegt {#port-conflict}

Ändere `OTW_HTTP_PORT` in `deploy/network.env` (`OTW_HTTPS_PORT` für 8443), dann in `deploy/`:

```bash
# image install (the default)
docker compose -f docker-compose.yml -f docker-compose.images.yml \
  --env-file .env --env-file network.env up -d
# source build
docker compose --env-file .env --env-file network.env up -d
```

## Passwort vergessen {#forgot-password}

Es gibt weder eine Reset-Mail noch ein Reset-Formular ohne Anmeldung: OTW läuft auf deinem eigenen Server, und jeder Endpunkt, der ohne Anmeldung ein Passwort ändern könnte, wäre ein Einfallstor. Das Zurücksetzen läuft stattdessen über die **Shell des Hosts**, und der Link *Passwort vergessen?* auf der Anmeldeseite beschreibt dieselben Schritte.

Öffne eine Shell auf der Maschine, die OTW betreibt, und gib ein Einmalpasswort aus:

```bash
docker exec -it opentraderworld-core-1 /app/otw-core reset-password USERNAME
```

Melde dich damit an; die App verlangt sofort ein neues Passwort.

| Fall | Was auszuführen ist |
|---|---|
| Auch den Benutzernamen vergessen | `docker exec opentraderworld-core-1 /app/otw-core list-users` |
| Passwort selbst wählen | `printf '%s' 'my-new-password' \| docker exec -i opentraderworld-core-1 /app/otw-core reset-password USERNAME --stdin` |
| Container heißt anders | `docker ps`, dann den Core-Container anstelle von `opentraderworld-core-1` verwenden. |
| Kein Docker im Einsatz | Führe die Binärdatei `otw-core` mit denselben Argumenten und gesetztem `DATABASE_URL` aus. |

Übergib ein Passwort nie als Kommandozeilenargument: Die Kommandozeile eines Prozesses ist auf dem Host lesbar, deshalb gibt es `--stdin`.

Hinweise: Ein Zurücksetzen **meldet jedes Gerät ab**, und nichts geht verloren. Der Tresor und die gespeicherten Anbieter-Schlüssel sind mit `OTW_SECRET_KEY` versiegelt, nicht mit deinem Passwort.

## Authenticator verloren {#lost-authenticator}

Gleiches Prinzip wie beim Passwort: Stelle den Zugang über die Shell des Hosts wieder her.

```bash
docker exec -it opentraderworld-core-1 /app/otw-core disable-totp USERNAME
```

Der zweite Faktor wird entfernt und jede Sitzung abgemeldet. Ist die [Handelssperre](/de/config/trading#trading-lock) an, wird sie ebenfalls zurückgesetzt, und der Handel wird auf jedem Broker-Konto ausgeschaltet. Melde dich mit deinem Passwort an
und richte ihn dann auf dem neuen Gerät unter **Einstellungen → Sicherheit** neu ein. Siehe
[Zwei-Faktor-Authentifizierung](/de/config/security#totp).

## Von Social Login ausgesperrt {#social-locked}

Das verknüpfte Anbieterkonto ist gesperrt, gelöscht oder nicht erreichbar: Wähle auf der Anmeldeseite **Wiederherstellungscode verwenden**. Die Passwort-Anmeldung wird wieder eingeschaltet.

Auch die Wiederherstellungscodes verloren, auf dem Host:

```bash
docker exec -it opentraderworld-core-1 /app/otw-core disable-social USERNAME
```

Entfernt die Verknüpfung, schaltet die Passwort-Anmeldung ein und meldet jede Sitzung ab. Auch das Passwort verloren:
[Passwort vergessen](#forgot-password). Details: [Social Login](/de/config/social-login#rollback).

## Eine lange Anfrage wird abgebrochen {#request-timeout}

Ein Backtest, Sweep oder großer Import, der mit *diese Anfrage hat das Limit von N s überschritten* antwortet, ist am Anfrage-Timeout gescheitert, kein Fehler. Erhöhe es unter **Einstellungen → Sicherheit**; es gilt sofort, ohne Neustart. Siehe [Anfrage-Timeout](/de/config/security#timeout).

## Logs lesen

```bash
cd deploy
docker compose ps              # are all containers up?
docker compose logs -f core    # API server
docker compose logs -f caddy   # proxy / certificates
docker compose logs -f postgres
```

Die App hat außerdem eine eigene Log-Ansicht unter **Einstellungen → Protokolle** (durchsuchbar, mit konfigurierbarer Erfassungsstufe).

## Ganz von vorn beginnen

::: danger Dies löscht alle Daten
```bash
cd deploy
docker compose --env-file .env --env-file network.env down -v
./setup.sh
```

Antworte mit `y`, wenn `setup.sh` fragt, ob die vorhandene `.env` überschrieben werden soll.
:::

## Immer noch festgefahren?

Eröffne ein Issue auf [GitHub](https://github.com/G-OTW/OpenTraderWorld/issues) mit dem Symptom und den relevanten Logzeilen.

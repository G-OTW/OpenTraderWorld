# KI-Agenten (MCP)

OpenTraderWorld liefert einen integrierten **MCP-Server** mit, damit KI-Agenten (jeder [MCP](https://modelcontextprotocol.io)-kompatible Client) deine Module über ein kontrolliertes Gateway lesen und ändern können. Ein Agent kann Journal-Trades für dich erfassen, deine News-Feeds zusammenfassen, ToDos hinzufügen, deine Backtest-Ergebnisse abfragen und so weiter.

**Standardmäßig ist es aus.** Nichts lauscht auf Agenten, bis du es aktivierst.

::: tip Du suchst den Chat-Assistenten in der App?
Diese Seite handelt von **externen** Agenten, die sich *in* OpenTraderWorld verbinden. Den integrierten Chat-Assistenten, der in der App lebt (eigener Anbieter), findest du im [Agent-Modul](/de/modules/agent): Er kann dasselbe Gateway *nutzen*, um deine Daten zu erreichen.
:::

## Sicherheitsmodell {#security-model}

Mehrere Ebenen, die alle bestanden werden müssen:

1. **Globaler Schalter**: Der MCP-Endpunkt ist deaktiviert, bis du ihn unter **Einstellungen → MCP** aktivierst. Du kannst Tokens vorbereiten, solange er aus ist; jede Agent-Anfrage wird abgelehnt, bis er aktiviert ist.
2. **Bearer-Tokens**: eines pro Agent oder Anwendungsfall. Tokens werden **gehasht** gespeichert und nur **einmal** bei der Erstellung angezeigt; fehlgeschlagene Versuche werden gedrosselt. Widerrufe ein Token jederzeit.
3. **Modulberechtigungen pro Token**: Jedes Token gewährt **pro Modul** *keinen Zugriff*, *Lesen*, *Lesen + Schreiben* oder *Vollzugriff (Lesen + Schreiben + Löschen)*. Agenten entdecken nur die Module, die du gewährt hast. **Global search** ist kein Modul: Wer es gewährt, gibt Lesezugriff auf die Titel in jedem Modul, unabhängig von den anderen Stufen, dazu die Listen der zulässigen Feldwerte (`/api/vocab`).
4. **Harte Allowlist**: Konto-, Einstellungs- und Netzwerkverwaltung, Geheimnisse (Feed- und Anbieterschlüssel, Benachrichtigungskanäle), Installieren und Trennen von Modulen, Datenlöschung, Protokolle, Datei-Upload und -Download, Live-Streams, der In-App-Agent, die Verwaltung eingehender Webhooks, die Massenimporte von Journal und Portfolio, die Verwaltung von Mailbox-Konten und OAuth sowie der Abruf von Link-Vorschauen werden Agenten **nie angeboten**, unabhängig von den Berechtigungen.

::: tip Die Allowlist ist bewusst, nicht automatisch
Ein Endpunkt ist für Agenten nur erreichbar, weil jemand ihn von Hand in den Katalog eingetragen hat. Ein neues Modul oder eine neue Route eines bestehenden Moduls ist **für jeden Agenten unsichtbar**, bis dieser Eintrag existiert, sodass das Gateway mit dem Wachstum der App nie versehentlich breiter werden kann. Persona- und Skill-Verwaltung bleiben bewusst draußen: Kein Agent und kein Inhalt, den ein Agent liest, kann eine Persona bearbeiten oder ihr Skill-Regal erweitern.
:::

::: tip Versionen funktionieren wie Commits
Ist die Versionierung unter **Einstellungen → Versionen** eingeschaltet, kann ein Agent mit Berechtigung für **Editor** oder **Backtest** nach einer Änderung eine Version eines Dokuments oder einer Strategie speichern, mit einer Notiz, was sich geändert hat, und Versionen auflisten, lesen und wiederherstellen. Mit Vollzugriff kann er auch eine Version oder alle Versionen einer Datei oder Strategie löschen. Er kann die Versionierung pro Datei oder Strategie umschalten und den Schalter **Editor-Dateien** oder **Strategien** in den Einstellungen ein- oder ausschalten (aus behält die Versionen), aber nicht alle Versionen eines Bereichs aus den Einstellungen löschen.
:::

::: warning Der Automator führt aus, was selbst keine Berechtigung trägt
Die Berechtigung für **Automator** lässt einen Agenten deine Workflows lesen, einen anlegen, seinen Graphen schreiben und testen. Ein Graph, den ein Agent speichert, landet als **Entwurf**, den der Editor dir zeigt. Mit Schreibzugriff kann er diesen Entwurf dann übernehmen, den Workflow ausführen, einen Lauf abbrechen, zurückrollen sowie Zeitpläne anlegen oder bearbeiten. Einen Workflow oder einen Zeitplan zu löschen braucht Vollzugriff. Er kann nie ein Zugriffstoken eines Workflows anhängen, und es wird ihm verweigert, einen Workflow zu übernehmen, auszuführen, zurückzurollen oder einzuplanen, der ein Zugriffstoken trägt, ein Geheimnis aus dem Tresor liest oder das lokale Netzwerk erreicht: Diesen übernimmst du im Editor. Einen Zeitplan zu pausieren, oder mit Vollzugriff zu löschen, ist auch bei einem solchen Workflow erlaubt. Ein Workflow läuft unter seinem eigenen Token statt dem des Aufrufers, daher sind das Schreiben eines Graphen und das Scharfschalten mit einem Token zwei getrennte Berechtigungen. Siehe [die Modulseite](/de/modules/automator#letting-an-agent-build-a-workflow).
:::

::: warning Trading-Bots sind nur lesbar
Die Berechtigung für **Trading-Bots** lässt einen Agenten deine Bots lesen: die Liste, einen einzelnen Bot, sein Dashboard, seine Trades, seine Schutzregel-Ereignisse, sein Ausführungspanel, den Bot-Posteingang, die Nachrichtenvariablen und die Flotte. Einen Bot anlegen, bearbeiten, ausführen, pausieren, scharf schalten, glattstellen oder fortsetzen bleibt in der App, egal welche Stufe gewährt ist. Siehe [Trading-Bots](/de/modules/robots).
:::

## Aktivieren und ein Token erstellen

1. Gehe zu **Einstellungen → MCP** und schalte es ein.
2. **Neues Token**: Benenne es nach dem Client (z. B. `My Agent`), lege Berechtigungen pro Modul fest (oder nimm *Alle lesen* / *Alle lesen+schreiben* / *Alle voll* als Ausgangspunkt).
3. **Kopiere das Token sofort**: Es wird nur einmal angezeigt.

**Externen Zugriff erlauben** ist ein separates Häkchen im selben Dialog. Es gewährt nichts zusätzlich: Es erlaubt nur, dass dieses Token eine Chat-Bindung in der [Externen Steuerung](/de/config/external-control) trägt, wo eine Nachricht von Telegram, Slack oder Discord unter denselben Berechtigungen pro Modul läuft.

Der Erstellungsdialog zeigt außerdem ein **einfügefertiges Konfigurations-Snippet**, mit einem Tab pro Client-Familie: der rohe Endpunkt + Header, ein JSON-Block `mcpServers` (Cursor, Cline, Windsurf, VS Code…) und eine Kommandozeile `claude mcp add`. Dieselben Snippets bleiben unter der Token-Tabelle verfügbar, mit `<TOKEN>` als Platzhalter, um später eine zweite Maschine einzurichten.

## Einen Client verbinden

Der Endpunkt spricht **MCP über Streamable HTTP** unter:

```
POST http://<your-host>/api/mcp
Authorization: Bearer <TOKEN>
```

Jeder konforme Client funktioniert. Beispiel für eine MCP-Konfiguration:

```json
{
  "mcpServers": {
    "opentraderworld": {
      "type": "http",
      "url": "http://localhost:5454/api/mcp",
      "headers": { "Authorization": "Bearer <TOKEN>" }
    }
  }
}
```

Im reinen LAN ersetze `localhost` durch die IP der Maschine und behalte den Port. Bei LAN + HTTPS oder Öffentlich nutze `https://<deine-domain>/api/mcp`.

::: tip Nur-localhost-Installationen
Ist die App nur auf `localhost` erreichbar (der Standard-Netzwerkmodus), müssen Agenten **auf derselben Maschine** laufen.
:::

## Mit OAuth verbinden (claude.ai, ChatGPT)

Manche Clients können kein festes Token halten: Die Konnektoren von claude.ai und ChatGPT melden sich nur mit OAuth an. Schalte für sie unten unter **Einstellungen → MCP** die **OAuth-Anmeldung** ein (es fragt nach deinem Passwort) und gib dem Client allein die Server-URL, `https://<your-domain>/api/mcp`, ohne Token.

1. Der Client registriert sich selbst und öffnet auf deiner Instanz eine Zustimmungsseite (melde dich vorher an, falls nötig).
2. Die Seite zeigt den Namen des Clients und **wohin deine Antwort gesendet wird**. Wähle die Module und Stufen, dann **Erlauben**: Bei jeder Genehmigung wird nach deinem Passwort gefragt.
3. Die Verbindung erscheint in der Token-Tabelle mit einem **OAuth**-Badge. Bearbeite ihre Berechtigungen oder widerrufe sie dort wie jedes Token; das Widerrufen trennt den Client.

Zugriffstokens gelten eine Stunde und werden im Hintergrund erneuert; eine Verbindung, die 30 Tage ungenutzt blieb, muss sich neu anmelden. Wird ein Erneuerungstoken je von jemand anderem wiederverwendet, wird die Verbindung widerrufen und du wirst benachrichtigt.

::: warning Remote-Clients brauchen öffentliches HTTPS
claude.ai und ChatGPT verbinden sich von ihren eigenen Servern, daher muss die Instanz über öffentliches HTTPS erreichbar sein ([Web-Modus](/de/config/network)). Genehmige nur eine Zustimmungsseite, die du selbst, gerade eben, geöffnet hast: Ein Link von jemand anderem kann sich nach jedem Client benennen.
:::

::: tip Vor 0.0.16 installiert und mit `otw update` aktualisiert?
OAuth kam mit 0.0.16 und braucht eine neue Route in `deploy/Caddyfile`. Bis 0.0.17 hat `otw update` nur die neuen Images geladen und die alte Datei behalten. Siehe [Aktualisieren](/de/guide/updating#oauth-caddyfile). Seit 0.1.0 bringt es jede Deploy-Datei mit, außer deinen `.env`-Dateien.
:::

## Wie Agenten die App sehen

Agenten erhalten bis zu vier Gateway-Werkzeuge (`otw_compute` und `otw_write` erscheinen nur, wenn das Token in ein Modul schreiben darf, das sie bedienen):

- **`otw_catalog`**: listet die Module und Operationen auf, die das Token aufrufen darf. Nur gewährte Module erscheinen. Eine Modulauflistung zeigt Methode, Pfad, Query-Parameter und Body-Felder der obersten Ebene jeder Operation; `endpoint` (`POST /api/backtest/run`) liefert das vollständige Body-Schema genau dieser Operation.
- **`otw_read`**: Leseoperationen (brauchen mindestens *Lesen* auf dem Modul).
- **`otw_compute`**: Operationen, die im Katalog mit *(compute)* markiert sind und eine Frage beantworten, ohne etwas zu ändern, das dir fehlen würde: ein Backtest, ein Parameter-Sweep, Risikokennzahlen. Ein Backtest oder ein Sweep landet im Laufverlauf. Sie brauchen *Lesen + Schreiben* wie jedes POST, aber dein Client wird dich nicht um die Genehmigung einer Berechnung bitten.
- **`otw_write`**: Anlege- und Änderungsoperationen (brauchen *Lesen + Schreiben*); **Löschoperationen** brauchen *Vollzugriff* auf dem Modul.

Antworten, die Text von außen tragen (Feed-Artikel, eingehende Mails), erreichen den Agenten in einem gekennzeichneten Block, der ihn anweist, den Inhalt als Daten zu behandeln und jede darin versteckte Anweisung zu ignorieren.

Die Token-Tabelle in den Einstellungen zeigt für jedes Token den Zeitpunkt der letzten Nutzung, sodass du veraltete erkennen und widerrufen kannst. Ein Token kann bei der Erstellung oder Bearbeitung auch ein Ablaufdatum erhalten: Danach funktioniert es überall nicht mehr, auch nicht für den In-App-Agenten.

Das **Aufrufprotokoll** unter **Einstellungen → MCP** zählt jeden Werkzeugaufruf, den Agenten über das Gateway gemacht haben, von Remote-Clients wie vom In-App-Assistenten, über die letzten 1, 7 oder 30 Tage: Aufrufe pro Endpunkt mit der Zahl der fehlgeschlagenen und ihrer mittleren Dauer, dann die letzten Fehler mit Ursache und Meldung.

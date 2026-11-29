# Einstellungen im Überblick

Alles unter dem Eintrag **Einstellungen** des Modulwechslers, in den Gruppen der Einstellungsleiste.

## Allgemein {#general}

### Konto

Ändere deinen Benutzernamen oder dein Passwort. Zum Speichern von Änderungen ist dein aktuelles Passwort nötig, und eine Passwortänderung **meldet dich von allen Sitzungen ab**.

Ein neues Passwort muss mindestens 12 Zeichen lang sein und wird abgelehnt, wenn es in öffentlichen Leak-Listen vorkommt. Siehe [Passwortregeln](/de/config/security#password).

**Abmelden** meldet diesen Browser ab.

### Standardwerte

- **Sprache**: gilt sofort für die ganze App (en, fr, de, es, it, pt, zh).
- **Standardwährung** und **Zeitzone**: die Startwerte, die Module für neue Einträge und die Anzeige verwenden.
- **Börse in der oberen Leiste**: zeigt den Code dieser Börse in der oberen Leiste und ob dort gerade gehandelt wird. *Keine* zeigt nichts an.
- **Schwebende Agent-Schaltfläche anzeigen**: die Schaltfläche des [Agent](/de/modules/agent#the-floating-assistant) in der Ecke jeder Seite.

### Module

Module installieren und trennen. Alles wird mit der App ausgeliefert: Das Installieren macht ein Modul nur im Wechsler und im Dashboard verfügbar; es wird nichts heruntergeladen. Das Trennen blendet es aus und macht es unzugänglich; setze den Haken bei *auch Daten löschen*, um auch seine gespeicherten Daten zu löschen (endgültig).

## Sicherheit & Zugriff {#security-access}

### Sicherheit

Zwei-Faktor-Authentifizierung, die Handelssperre, Social Login, die Browser, die aktuell an deinem Konto angemeldet sind, und wie lange eine einzelne Anfrage laufen darf. Ausführlich in [Kontosicherheit](/de/config/security).

### Netzwerk

Wer die App erreichen kann: localhost, LAN, LAN + HTTPS oder öffentlich. Ausführlich in [Netzwerk & Fernzugriff](/de/config/network).

### Tresor {#vault}

Ein zentraler Ort für die API-Schlüssel und Geheimnisse, die die App in deinem Auftrag nutzt, statt denselben Schlüssel in jedes Modul einzufügen, das ihn braucht.

Ein **Tresor** steht für einen externen Dienst (z. B. *Binance*) und enthält benannte **Schlüssel**: `apikey`, `secretkey` und so weiter. Lege so viele Tresore und Schlüssel an, wie du brauchst; Module **stecken einen Schlüssel dann per Verweis ein**, über eine gemeinsame Auswahl, überall dort, wo ein Geheimnis verlangt wird (Anbieter-Konnektoren, Feed-Zugangsdaten…).

- **Nur schreibbare Werte.** Ein Geheimnis wird beim Speichern versiegelt und lässt sich nie wieder anzeigen, nur ersetzen oder löschen. Die *Namen* der Schlüssel bleiben sichtbar. Alles wird im Ruhezustand mit dem Hauptschlüssel der App verschlüsselt.
- **Erst abstecken, dann löschen.** Das Löschen eines Tresors oder Schlüssels, der noch in einem Modul eingesteckt ist, wird blockiert; entferne zuerst den Verweis dort. Jeder Tresor zeigt, wie viele Verbindungen ihn nutzen.
- **Anfrageverfolgung** ist optional und gilt **pro Tresor, nicht pro Schlüssel**: Alle Schlüssel eines Tresors zählen auf denselben Zähler. Das Limit dient nur der Information (beobachten und anzeigen); nichts wird je gedrosselt. Es speist dieselbe Ansicht wie [API-Rate](#api-rate).

Auch Geheimnisse von News-Feeds akzeptieren Inline-Platzhalter <code v-pre>{{vault.item}}</code>, die der Scheduler beim Abruf auflöst. Siehe [News](/de/modules/news-research#news).

## Verbindungen {#connections}

### Daten-Konnektoren

Die gemeinsame Liste der Marktdaten-Anbieterkonten, die von Historical Data, Charts, Watchlists, dem Trading Journal, Portfolio Tracker, Quant Tools, Fundamentals, Scanner, Optionen und den Trading-Bots genutzt werden: Zugangsdaten, Anfragelimits und welche Module jeden nutzen dürfen. Behandelt in [Daten-Konnektoren](/de/config/connectors). Dieselbe Ansicht öffnet sich über die Konnektor-Schaltfläche in jedem Datenmodul, und die alte Seite **/connectors** führt jetzt hierher.

### Broker {#brokers}

Die gemeinsame Liste der **Broker-Konten**, die vom Trading Journal, Portfolio Tracker, Charts, den Trading-Bots, MyWealth und dem Tax Calculator genutzt werden: Zugangsdaten, Einstellungen je Broker und welche Module jeden nutzen dürfen. Behandelt in [Broker-Konten](/de/config/brokers). Ein Konto liest nur, bis du seine Freigabe **Trading** einschaltest; dann kann der Chart darauf Orders aufgeben, ändern und stornieren und Positionen schließen. Live-Handel, Risikolimits und [Papierkonten](/de/config/paper-trading) werden ebenfalls hier eingestellt. Siehe [Handel aus dem Chart](/de/config/trading).

### Handelssitzungen {#sessions}

Benannte Handelszeitfenster (Beginn, Ende, Tage) in der Zeitzone des Börsenplatzes, sie folgen also der Sommerzeit. Ein Chart-Alarm kann einmal pro Sitzung auslösen.

### Börsen {#exchanges}

Die regulären Handelszeiten jeder Börse in ihrer eigenen Zeitzone, Mittagspausen, Feiertage und verkürzte Handelstage, und ob sie gerade geöffnet ist. Der Kalender wird einmal pro Woche vom Projekt aktualisiert; **Jetzt prüfen** lädt ihn sofort.

### Benachrichtigungen {#notifications}

Die gemeinsame Liste der **Benachrichtigungskanäle**: wohin die App pushen darf, einmal angelegt und von jedem benachrichtigenden Modul wiederverwendet.

Ein Kanal ist ein Ziel, das **dir gehört**. Jeder enthält ein Geheimnis, hier eingetippt oder aus dem [Tresor](#vault) eingesteckt, beim Speichern versiegelt und nie wieder angezeigt.

| Kanal | Was du mitbringst | Geheimnis | Weitere Felder |
|---|---|---|---|
| **E-Mail** | dein eigener SMTP-Server | Passwort | Host, Port (587 STARTTLS, 465 TLS), Absender, Empfänger, Benutzername |
| **Telegram** | ein BotFather-Bot | Bot-Token | Chat-ID |
| **Slack** | ein Incoming Webhook | die Webhook-URL | keine |
| **Discord** | ein Kanal-Webhook | die Webhook-URL | keine |

Alle vier sind für den Host kostenlos: Du bringst das Konto mit, die App bringt nichts mit, wofür man sich anmelden müsste. Einige **nicht geheime** Felder nehmen ebenfalls einen Tresor-Eintrag an, etwa die Telegram-**Chat-ID**, sodass ein Kanal eingerichtet werden kann, ohne dass diese ID im Klartext in der Konfiguration steht.

Die Module, denen ein Kanal gewährt werden kann:

| Modul | Was es pusht |
|---|---|
| **RemindMe** | eine ausgelöste Erinnerung |
| **Watchlists** | ein Kursalarm, die tägliche Übersicht der größten Bewegungen |
| **Mailbox** | ein Mail-Konto, das Aufmerksamkeit braucht |
| **Webhooks** | eine eingehende Nutzlast, an ein Modul umgeleitet |
| **Historical Data** | eine lange Pause, das Ende eines Download-Batches, ein Live-Feed, der zwei Minuten ausgefallen ist und wieder läuft |
| **Charts** | ein ausgelöster Chart-Alarm, ein an seinem Verlustlimit gestopptes Konto, eine abgewichene Position oder eine beim Broker unbestätigt gebliebene Order |
| **Journal** | die Marktdaten-Anreicherung eines neuen Trades, eine Broker-Synchronisierung, die Trades gebracht hat, eine fehlgeschlagene Synchronisierung, ein im Hintergrund abgeschlossener Broker-Abruf |
| **Trading-Bots** | ein Fill oder eine Schutzregel-Aktion eines Bots, oder seine gruppierte Zusammenfassung |
| **Portfolio Tracker** | Alarme zu Abweichung, Konzentration und geplanten Trades, die Übersicht, eine Broker-Synchronisierung, die Operationen geschrieben oder zurückgehalten hat, eine fehlgeschlagene Synchronisierung, ein im Hintergrund abgeschlossener Broker-Abruf |
| **Fundamentals** | eine neue Periode einer Reihe, neue Filings eines Unternehmens |
| **Scanner** | die Treffer eines Alarms (eine Übersicht pro Lauf oder eine Meldung pro Treffer), ein Alarm, der nicht laufen kann |
| **Subscriptions** | eine Verlängerung oder ein endender Testzeitraum, eine Kategorie über ihrem Monatsbudget |
| **MyWealth** | die wöchentliche Liste der zu aktualisierenden Bewertungen |
| **Tax Calculator** | ein Broker-Abruf im Hintergrund für ein Steuerjahr, abgeschlossen oder fehlgeschlagen |
| **Automator** | was immer ein `notify`-Block sendet |
| **Sicherheit (Anmeldungen, Token, Freigabe)** | kein Modul: eine Anmeldung von einer neuen Adresse, falsche Passwörter oder Codes, Agent-Token und Gateways, externe Steuerung, Netzwerkfreigabe, Anmeldemethoden, die Handelssperre, eine Sicherung mit Zugangsdaten. Siehe [Kontosicherheit](/de/config/security#sessions) |

- **Freigaben, pro Modul.** Jeder Kanal nennt die Module, die an ihn senden dürfen, oder *alle*. Die Prüfung läuft serverseitig: Ein Modul, dem nie ein Kanal gewährt wurde, kann ihn nicht erreichen, und das Geheimnis dieses Kanals wird für es nicht einmal entschlüsselt.
- **Ein Schalter pro Kanal.** Das Deaktivieren eines Kanals schaltet ihn überall stumm, ohne ihn oder seine Zugangsdaten zu löschen.
- **Testsendung**, bevor du dich auf einen verlässt.

**Alarmton.** Wähle einen von sieben kurzen Tönen (oder *Keiner*, der Standard) und drücke *Anhören*, um ihn zu hören. Er spielt in der geöffneten App, wenn ein Chart-, Watchlist- oder Scanner-Alarm feuert; Alarme, die gemeinsam feuern, läuten einmal. Der Browser hält den Ton gesperrt, bis du zum ersten Mal in den Tab klickst oder eine Taste drückst. Die Wahl wird in deinem Konto gespeichert und folgt dir daher in einen anderen Browser.

**Erinnerungston** funktioniert genauso, für eine RemindMe-Erinnerung, die bei geöffneter App auslöst.

Dieselbe Ansicht öffnet sich aus jedem benachrichtigenden Modul heraus, sodass ein Kanal im Moment hinzugefügt werden kann, ohne die aktuelle Seite zu verlassen. Sie fehlt bewusst im [MCP](#mcp)-Katalog: Kein Agent kann einen Kanal anlegen oder eine Freigabe erweitern.

### MCP {#mcp}

KI-Agenten die App über ein kontrolliertes Gateway nutzen lassen. Behandelt in [KI-Agenten (MCP)](/de/config/ai-agents).

### Externe Steuerung {#external-control}

Die App über einen Chat-Kanal steuern (Telegram, Slack, Discord). Behandelt in [Externe Steuerung (Chat)](/de/config/external-control).

## Sprache {#voice}

Push-to-talk-Befehle und Diktat. Behandelt in [Sprachsteuerung](/de/config/voice). Das Mikrofon funktioniert nur über HTTPS oder auf localhost.

### Sprache & Tastenkürzel

Die Spracherkennungs-Engine und die beiden Tastenkürzel.

### Sprachbefehle

Deine Sprachbefehle.

## Daten {#data}

### Daten verwalten

Speichernutzung je Modul (Tabellen, Zeilen, Größe) mit der Gesamtgröße der Datenbank und eine Aktion **Löschen**, um die Daten eines Moduls endgültig zu löschen (zur Bestätigung den Namen eintippen). Das Löschen lässt sich nicht rückgängig machen.

Module mit datierten Einträgen (Mails, News, Kalenderereignisse, Benachrichtigungen, Webhook-Ereignisse, Laufverlauf, Agent-Chats, Bot-Ereignisse, Scanner-Treffer, Download-Jobs, Fundamentals-Dokumente) haben außerdem **Bereinigen**: Es löscht nur, was älter ist als ein Alter, das du in Tagen, Wochen, Monaten oder Jahren wählst. Der Dialog sagt, was jedes Modul behält (markierte Mails, Erinnerungen, Workflows, Kerzen…). Auch das Bereinigen lässt sich nicht rückgängig machen.

### Chart-Cache {#chart-cache}

Die Kerzen, die ein Chart geladen hat, bleiben in diesem Browser, sodass die Rückkehr zu einem Symbol oder das Neuladen der Seite sofort neu zeichnet und nur die neuesten Kerzen abruft. Zwei Einstellungen, wie der Cache selbst je Browser gespeichert:

- **Geladene Kerzen behalten**: bis der Tab geschlossen wird, 1 Stunde, 6 Stunden, 1 Tag (Standard), 3 Tage oder 7 Tage, gezählt ab dem letzten Mal, an dem ein Chart die Reihe geschrieben hat.
- **Beim Abmelden leeren** (standardmäßig an): Abmelden leert den Cache in diesem Browser.

### Versionen {#versioning}

Zwei Schalter: **Editor-Dateien** und **Strategien**, jeweils mit der Anzahl gespeicherter Versionen und ihrer Größe. Beim Einschalten wirst du gewarnt, dass jede Version eine vollständige Kopie ist und die Datenbank mit jeder wächst (Bilder und Videos werden nie dupliziert). Beim Ausschalten wirst du gefragt, ob die Versionen behalten (verborgen, bis du wieder einschaltest) oder alle gelöscht werden sollen. Ist ein Bereich eingeschaltet, wird die Versionierung pro Datei oder Strategie über ihr Verlaufsmenü aktiviert: siehe [Editor](/de/modules/productivity#editor) und [Backtest](/de/modules/market-data#strategies-and-custom-indicators).

### Sicherung & Wiederherstellung

Zwei Tabs, jeweils mit einer Seite **Sicherung** und einer Seite **Wiederherstellung**:

- **Vollständig**: kopierfertige `pg_dump`- und `psql`-Befehle für dein Deployment, auch verschlüsselte Varianten, plus der Status der automatischen Sicherung auf Instanzen, die eine betreiben.
- **Teilweise**: wähle die gewünschten Module, lade sie als ein Zip herunter und lade dieses Zip hier oder auf einer anderen Instanz wieder ein. Beide Seiten werden vorher gezählt: was du entnimmst, je Modul und Tabelle, und was eine Datei enthält, die du lädst, im Vergleich zu dem, was schon hier ist.

Siehe [Sicherung & Wiederherstellung](/de/guide/backup-restore).

## System {#system}

### App aktualisieren

Zeigt die aktuelle Version, prüft GitHub auf eine neuere und listet die Update-Befehle, die auf dem Host auszuführen sind. Siehe [Aktualisieren](/de/guide/updating).

### Protokolle

Der eigene Log-Speicher der App, durchsuchbar nach Meldung/Target. Die **Erfassungsstufe** legt den minimalen Schweregrad fest, der im Speicher abgelegt wird (wirkt sofort). Niedrigere Stufen erfassen mehr Details und brauchen mehr Platz. Hier kannst du gespeicherte Logs löschen.

### API-Rate {#api-rate}

Ein Dashboard der ausgehenden Aufrufe an externe Datenanbieter (Marktdaten, FX, Kurse, Feeds), gezählt pro UTC-Tag: Anfragezahlen je Anbieter, Fehler, Rate-Limit-Antworten, veröffentlichte Limits, wo bekannt, und eine Liste der letzten Rate-Limit-Treffer. Sie existiert, damit du siehst, wie nah du den Limits des kostenlosen Kontingents eines Anbieters bist.

**Diese Seite drosselt nie etwas**: Sie beobachtet nur. Das [eigene Anfragelimit eines Konnektors](/de/config/connectors#request-limits) ist das einzige Limit, an das sich die App hält, und nur an wenigen Stellen: Die Abrufe auf Anforderung im Chart stoppen daran, Downloads in Historical Data pausieren, bis sein Fenster weiterrückt, per Polling abgefragte Live-Feeds pausieren, und Aktualisierungen in Fundamentals warten. Überall sonst informiert und warnt ein Limit, und der Anbieter bleibt derjenige, der Nein sagt.

### Danksagungen

Die Datenquellen und Upstream-Projekte, die jedes Modul nutzen kann, auch Anbieter, die du nicht konfiguriert hast.

### Über

Version, Projektlinks und Teilen-Schaltflächen.

## Recht & Risiken {#legal-risk}

Drei Seiten zum Lesen.

### Bedingungen & Haftung

Die Nutzungsbedingungen.

### Lizenz

Die Lizenz FSL-1.1-MIT in einfacher Sprache; maßgeblich ist der Text der Datei `LICENSE`.

### Handels- & Datenrisiken

Handels-, Drittanbieter- und Cyberrisiken.

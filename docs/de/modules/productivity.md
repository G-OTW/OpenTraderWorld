# Notizen & Organisation

Die Alltagsmodule: Dokumente, Aufgaben, Ziele, Kalender, Erinnerungen, plus einige für die Disziplin eines Traders.

## Editor {#editor}

Ein Rich-Dokumenteditor im Notion-Stil. Dokumente liegen in einem Ordnerbaum; tippe `/` für das Blockmenü.

- **Blöcke**: Überschriften, Listen, To-do-Listen, Zitate, Codeblöcke, Trennlinien, Links, Bilder (hochgeladen oder per URL), Videos (YouTube- oder Vimeo-Link), Textfarbe, Hervorhebung, Schriftgröße, normale oder volle Breite. Speichert automatisch.
- **Datenbanken**: ein Dokumenttyp mit typisierten Spalten (Text, Auswahl, URL…), darstellbar als **Tabelle**, **Kanban** (gruppiert nach einer Auswahlspalte) oder **Galerie** (mit einer Titelbild-Spalte). Zeilen und Spalten per Ziehen umsortieren.
- **Zur Veröffentlichung einreichen**: ein Dokument mit erhaltener Formatierung, Sprache, Kategorien und optionaler Autorennennung in die Prüfwarteschlange der [Community-Docs](/de/modules/news-research#community-docs) senden.
- **Versionen** (optional): schalte die Versionierung unter [Einstellungen → Versionen](/de/config/settings#versioning) ein, dann pro Seite oder Datenbank über ihr Verlaufsmenü. **Version speichern** legt einen Snapshot mit Datum und optionaler Notiz ab; öffne eine, um sie schreibgeschützt anzusehen, sie wiederherzustellen (der wiederhergestellte Zustand wird als eine neue Version gespeichert, mit dem Datum der wiederhergestellten Version vermerkt) oder zu löschen. Der Verlauf öffnet sich in einem Fenster mit einer Suche über Notizen und Daten; die Version, die der aktuellen Datei entspricht, ist markiert. Notizen sind auf 500 Zeichen begrenzt. Bilder und Videos werden nicht kopiert: Eine Version zeigt auf dieselben Uploads. Beim Ausschalten der Versionierung für eine Datei wirst du gefragt, ob ihre Versionen behalten oder gelöscht werden sollen. Das Löschen einer Datei löscht nach einer Bestätigung auch ihre Versionen. Agenten mit Schreibzugriff auf den Editor können über [MCP](/de/config/ai-agents) Versionen speichern, wiederherstellen und löschen.

## ToDo {#todos}

Eine Aufgabenliste, die nicht im Weg steht: Aufgaben mit Fälligkeitsdatum, Uhrzeit, Kategorie und Notizen. Filtere nach offen/erledigt/überfällig oder nach Kategorie, sortiere nach Fälligkeit; Markierungen für überfällig/heute/bald erledigen das Erinnern. Die **Zeitleiste** zählt die datierten Aufgaben nach Jahr, Monat oder Tag: Klicke auf einen Abschnitt, um hineinzuzoomen und die Liste darauf zu filtern, **Herauszoomen**, um zurückzugehen. Ein Dashboard-Widget zeigt, was offen ist.

## Goals {#goals}

Ziele mit **messbaren Kennzahlen**. Gib jedem Ziel eine Frist, eine Kategorie, eine Farbe und eine oder mehrere Kennzahlen mit aktuellem Wert, Zielwert und Punkten. Erhöhe sie mit deinem Fortschritt oder markiere eine Kennzahl als erreicht, und der Erfüllungsgrad des Ziels folgt den Punkten. Filtere offen/erreicht/überfällig oder nach Kategorie; per Ziehen ordnen oder nach Frist sortieren. **Statistiken** stellt deine Ziele nach Status, nach Frist, nach verbleibender Zeit und nach erreichten Kennzahlen dar, mit dem durchschnittlichen Fortschritt und den Zielen, die innerhalb einer Woche fällig sind.

## Calendar {#calendar}

Ein persönlicher Kalender (Jahr/Monat/Woche/Tag) für Termine mit Kategorie, Farbe, Ort und Notizen. Sein Kniff sind **Overlays**: Er kann auch deine **Erinnerungen**, **ToDos mit Fälligkeitsdatum** und **Ziel-Fristen** anzeigen, jeweils einzeln schaltbar: ein Ort, um die Woche zu sehen. Beim Anlegen eines Termins kann auch eine synchronisierte Erinnerung zur Startzeit angelegt werden. Ein späteres Speichern des Termins gibt nur weiter, was sich am Termin geändert hat, sodass bleibt, was du an der Erinnerung in RemindMe geändert hast.

## RemindMe {#remindme}

Erinnerungen, einmalig oder wiederkehrend (mit Startdatum, Enddatum oder maximaler Anzahl), die als **In-App-Benachrichtigungen** mit einem Benachrichtigungseingang auslösen. Erinnerungen, [Routinen](#routines) und [Automator-Zeitpläne](/de/modules/automator#schedules) stellen ihre Wiederholung alle mit derselben Auswahl ein.

- **Verknüpfte Erinnerungen**: hänge eine Erinnerung an ein Ziel oder ein ToDo, und sie verlinkt direkt dorthin zurück. Die meisten anderen Module haben eine Schaltfläche *Erinnerung hinzufügen*, die eine Erinnerung anlegt, ohne die Seite zu verlassen (eine Abo-Zeile befüllt ihr nächstes Abrechnungsdatum vor), ohne Rückverweis. Diese Schaltfläche und das Erinnerungs-Widget des Dashboards bieten dieselben Felder wie RemindMe.
- **Kanäle**: Zustellung auch per **E-Mail, Telegram, Slack oder Discord**, gewählt aus den gemeinsamen [Benachrichtigungskanälen](/de/config/settings#notifications). Eine Erinnerung listet die Kanäle, die RemindMe gewährt wurden; die Zugangsdaten und Freigaben liegen in den Einstellungen, einmal für die ganze App.

## Webhooks {#webhooks}

Gib jedem externen Dienst eine private URL, um **Alarme per POST in OpenTraderWorld zu senden**: Charting- und Alarmplattformen, Broker-Benachrichtigungen, Uptime-Monitore, Skripte, alles, was eine HTTP-Anfrage auslösen kann. Die Nutzlast wird empfangen und in ein Modul geleitet.

- **Private URL, keine Header**: Jeder Endpunkt trägt ein **256-Bit-Token im URL-Pfad** (`/api/hooks/<token>`), weil viele Alarm-Sender keinen `Authorization`-Header setzen können. Tokens werden **gehasht** gespeichert und bei der Erstellung **einmal** angezeigt; fehlgeschlagene Abfragen werden gedrosselt.
- **Großzügige Nutzlasten**: Sende Klartext oder JSON; der Parser akzeptiert lockere Feldnamen, sodass die meisten Sender ohne besondere Formatierung funktionieren.
- **Routing**: Jeder Endpunkt leitet seine Nutzlast an ein Zielmodul um. Drei Ziele: **[RemindMe](#remindme)**, wo eine eingehende Nutzlast zu einer In-App-Benachrichtigung wird, die an deine aktivierten Kanäle weitergepusht wird (E-Mail/Telegram/Slack/Discord); der **[Automator](/de/modules/automator)**, wo sie einen Lauf des Workflows startet, an den der Endpunkt gebunden ist (gibt es noch keinen Workflow, benenne einen im Formular: Er wird leer angelegt und ausgewählt, und du baust ihn danach im Automator); und **Historical Data**, wo dein eigenes Skript Bars oder Ticks in eine [eigene Push-Quelle](/de/modules/market-data#custom-push) pusht.
- **Zustellungslog**: Die jüngsten Zustellungen pro Endpunkt werden aufbewahrt, damit du bestätigen kannst, dass ein Sender dich erreicht, und siehst, was er gesendet hat.

Verwalte Endpunkte unter **/webhooks**.

::: warning Der Sender muss dich erreichen können
Ein Webhook ist nur nützlich, wenn der sendende Dienst eine Verbindung zu deinem Host öffnen kann. Im Netzwerkmodus `local` (und einfachem LAN) kann das von außen niemand, und die Seite warnt dich, wenn der aktuelle Modus nicht aus dem Internet erreichbar ist. Ändere entweder den Modus unter [Einstellungen → Netzwerk](/de/config/network), oder richte einen Tunnel (z. B. Cloudflare Tunnel) auf den Host und halte die App sonst privat.
:::

## Trading Routines {#routines}

Wiederkehrende **Sitzungs-Checklisten**: Vorbereitung vor Marktöffnung, Disziplin während der Sitzung, Review nach Marktschluss. Jede wird nach dem Zeitplan fällig, den du festlegst: alle N Tage, an gewählten Wochentagen alle N Wochen, an bestimmten Tagen des Monats, am n-ten Wochentag des Monats oder an einem einzelnen Datum. Hake Punkte pro Tag ab und blättere durch vergangene Tage. **Tag als erledigt** markiert einen Tag, an dem du gehandelt und die Routine befolgt hast; im Kalender **Konstanz** markierst du jeden Tag von Hand, grün (gehandelt, Routine befolgt) oder bernsteinfarben (gehandelt, Routine ausgelassen), und das Board zählt die erledigten Tage über Woche, Monat oder Jahr. Start-Checklisten sind enthalten.

## Time Tracker {#time}

Projekte mit Start/Stopp-**Timern** (oder manuell hinzugefügten Zeiträumen), optionalen **Zeitbudgets** mit Warnungen bei Überschreitung, geplanten Enddaten und einem **Stundensatz**, um die Zeit zu bewerten. Der Tab **Aufschlüsselung** zeigt erfasste Stunden nach Tag/Woche/Monat im Chart, filterbar nach Projekt und Kategorie. Lief ein Timer weiter, während die App geschlossen war, fragt er, ob diese Zeit behalten oder zurückgesetzt werden soll. **In der oberen Leiste anheften** legt den Timer eines Projekts in die obere Leiste, um ihn von jeder Seite aus zu starten oder zu pausieren.

## Mindset {#mindset}

Ein tägliches **Check-in** für die Psyche des Traders. Beantworte vor oder nach der Sitzung ein paar Fragen: Skalen (Fokus, Disziplin), Auswahl (ruhig / ängstlich / FOMO), Freitext. Die Fragen sind **vollständig anpassbar**; ein Startsatz ist enthalten.

- **Dashboard**: Jeder Tag erhält einen Mindset-Score von 0 bis 100, verglichen mit dem vorherigen Zeitraum. Es zeigt extreme Tage, ungewöhnliche Antworten, eine Heatmap der Fragen nach Tag und den Fortschritt je Frage. Wörter, die sich in deinen Freitexten und Tagesnotizen wiederholen, bilden eine Wortwolke. Die Wolke lässt Trading-Wörter weg und zählt die Formen eines Worts (Plurale eingeschlossen) als eines; **Ignorierte Wörter** bearbeitet diese Liste, und **Standard wiederherstellen** stellt die mitgelieferte wieder her.
- **Bewertung**: In den Vorlagen legt jede Skalen- oder Auswahlfrage fest, ob höher oder niedriger besser ist. Tags und Freitext werden nie bewertet.
- **Mindset vs. Trading**: Wähle ein Journal, um Score, Tags und Wörter mit dessen Tages-P&L zu vergleichen. Ein Tag mit nur offenen Trades zählt weder als Gewinn noch als Verlust.
- **Verlauf**: Eine Zeile pro Tag, klappe einen Tag auf, um seine Antworten erneut zu lesen.
- **Journal-Tag** im Check-in des Tages öffnet den Bericht dieses Tages im [Trading Journal](/de/modules/journal#day-report), der hierher zurückverlinkt.

## Prompt Store {#prompt-store}

Eine Bibliothek für die **KI-Prompts**, die du wiederverwendest: Marktrückblicke, Journaling-Fragen, Recherche-Vorlagen. Prompts erscheinen als Raster aus Vignetten (Name, Tags, zuletzt gespeichert) mit einer Suche über Name, Tags und Inhalt.

- **Tags**: Füge im Editor frei wählbare Tags hinzu; filtere das Raster mit der Tag-Leiste.
- **Bewerten & filtern**: Gib einem Prompt Daumen hoch oder runter und filtere schnell auf eines von beiden.
- **Versionsverlauf**: Jedes Speichern wird aufbewahrt; öffne den **Verlauf** eines Prompts, um eine frühere Revision in der Vorschau zu sehen und darauf **zurückzugehen** (die Wiederherstellung wird als neue Version gespeichert, nichts geht verloren).
- **Duplizieren**: Verzweige einen Prompt, um eine Variante abzuleiten.

# Lab

Ein **Recherche-Arbeitsplatz**. Eine Studie enthält eine Frage, die Werte, zu denen sie gestellt wird, jeden Lauf, der sie beantworten soll, die Tabellen, die heruntergeladenen Dateien und den Bericht. Du führst die Analysen selbst aus oder übergibst einem Agenten ein Ziel, der dieselben nutzt.

Das Lab bringt keine eigene Engine für das mit, was die App schon kann: Statistiken kommen aus Quant Tools, Signale aus dem Scanner, Strategien aus Backtest, Unternehmensdaten aus Fundamentals, Tabellen aus dem Editor. Es braucht **Historical Data** und den **Editor** installiert.

Das Lab dient der Recherche. Es sendet keine Order und berührt keine Trading-Bots.

## Studien

**Lab → Neue Studie** beginnt mit einer leeren Studie oder mit einer Vorlage:

| Vorlage | Verlangt | Gestellte Frage |
|---|---|---|
| Eine Idee testen | einen Datensatz | Hat dieses Muster oder diese Regel in der Historie des Werts gehalten? |
| Einen Wert kennenlernen | einen Datensatz | Welche Eigenschaften hat dieser Wert? |
| Ähnliche Werte finden | einen Datensatz | Welche Werte bewegen sich mit ihm oder teilen sein Profil? |
| Fundamentalanalyse | ein Unternehmen | Was sagen seine Kennzahlen, sein Umsatz, seine Margen und sein Wachstum? |
| Eine Gruppe von Werten scannen | ein Universum | Welche Werte der Gruppe stechen heraus? |

Eine Vorlage füllt die Frage aus, hängt die Werte an, stellt ihre empfohlenen Aktionen an den Anfang des Katalogs und schreibt ein Agentenziel, das du bearbeiten kannst. Nichts startet von selbst.

Studien liegen in **Ordnern** (verschachtelt), tragen **Tags** und lassen sich suchen, verschieben, duplizieren und archivieren. Eine archivierte Studie ist schreibgeschützt. Das Löschen einer Studie löscht ihre Läufe, Dateien und Notizen; zwei Kontrollkästchen entscheiden, ob ihre Tabellen (ihr Editor-Ordner) und ihre temporären Objekte in anderen Modulen mitgelöscht werden.

## Universen

Ein **Universum** ist eine benannte Liste von Instrumenten (Symbol, Anbieter, Zeitrahmen) mit einem Datumsbereich. Die Bibliothek (**Lab → Universen**) ist gemeinsam: Ein Universum kann an mehrere Studien angehängt werden, und eine Studie kann mehrere enthalten.

**Instrumente hinzufügen** öffnet dieselbe Auswahl wie Charts: Durchsuche jede Quelle, aus der Historical Data laden darf, oder nimm ein zuletzt verwendetes, favorisiertes oder gespeichertes Instrument, und hake dann für jedes einen oder mehrere Zeitrahmen an. Zeilen lassen sich umsortieren oder entfernen, und **Duplizieren** kopiert ein Universum.

**Beginn** und **Ende** legen den größten Bereich fest, den das Universum hält; ein leeres Ende bedeutet bis jetzt. Ohne Beginndatum wird nichts heruntergeladen, und Läufe lesen, was bereits gespeichert ist.

Die Tabelle zeigt zu jedem Instrument den Zeitraum und die Anzahl der gespeicherten Bars sowie seinen Status: bereit, zu laden, lädt oder Download fehlgeschlagen mit dem Grund.

Du musst die Daten nicht vorher vorbereiten: Ein aus dem Lab gestarteter Lauf lädt die fehlenden Bars über Historical Data, wartet auf sie und startet dann. **Herunterladen** erledigt das im Voraus. Nur der noch nicht gespeicherte Teil des Bereichs wird geholt. Das Löschen eines Universums behält die Bars in Historical Data.

Das Lab liest keine eigene Datei. Importiere eine CSV zuerst in Historical Data und wähle sie dann unter **Gespeichert**.

### Laufumfang

Unten im Reiter **Universum** einer Studie engt der **Laufumfang** jeden Lauf dieser Studie ein, ob von Hand oder durch den Agenten:

- ein Datumsbereich innerhalb dessen des Universums. Ein leeres Datum übernimmt das des Universums;
- Wochentage und Intraday-Sitzungen. Sitzungen gelten nicht für Bars von einem Tag oder mehr;
- Daten, die allein behalten oder ausgeschlossen werden.

Ein Backtest eröffnet Trades nur innerhalb des Umfangs. Jede andere Aktion liest nur die Bars darin. Das Ergebnis eines Laufs nennt den verwendeten Umfang.

## Aktionen

Der Reiter **Aktionen** listet den Katalog. Wähle eine Aktion, hake die Datensätze an, fülle das Formular aus, starte.

| Familie | Aktionen |
|---|---|
| Entdecken | Wertprofil (Rendite, Risiko, Verteilung, Volatilitätsregime, Trend, Saisonalität, Liquidität), Ähnliche Werte |
| Quant und Statistik | Risiko, Statistik, Volatilität, Regime, Paare, Korb, Portfolio, Regression, Vol-Targeting |
| Wahrscheinlichkeiten und Ereignisse | Ereignisse (was auf eine Bedingung folgte), Kelly, Ruinrisiko |
| Signale | Signal-Scan: wo ein Scanner-Signal in der Historie jedes Werts zutraf und was folgte |
| Ideen | Backtest: eine Strategie über jeden Wert |
| Fundamentaldaten | Fundamentaldaten eines Unternehmens, Unternehmen im Vergleich, Makroreihe |
| Code | Python-Skript, siehe [Code-Sandbox](#code-sandbox) |

Prozentfelder nehmen Prozente: Gib `2` für 2 % ein, `95` für eine Konfidenz von 95 %.

### Signale und Strategien, ohne das Formular zu verlassen

**Signal-Scan** nimmt ein im Scanner gespeichertes Signal oder eines, das im Formular gebaut wird: ein Ereignis (Bewegung, Gap, neues Hoch oder Tief, Volumenspitze, Range-Ausweitung), ein Kerzenmuster (Engulfing, Pin Bar, Inside Bar, Breakout, Konsolidierung und andere) oder eine Tages- oder Wochenzeit. **Auch im Scanner anlegen** erstellt einen Hive aus diesen Werten und einen aktivierten Alarm, der dann bei jedem Treffer benachrichtigt.

**Backtest** nimmt eine im Modul Backtest gespeicherte Strategie, die von dessen Engine ausgeführt wird, oder eine im Formular gebaute Regel: einsteigen, wenn eine Bedingung auslöst, N Bars halten, mit optionalem Stop und Ziel. Diese Regel läuft im Lab über die gespeicherten Bars. Die Bedingung wird beim Schluss einer Bar beurteilt, der Einstieg erfolgt zur Eröffnung der nächsten, und das Ergebnis nennt die verwendeten Kostenannahmen.

### Ein Ergebnis lesen

Ein Ergebnis beginnt mit seinen Kennzahlen, dann folgen Diagramme und Tabellen. Ereignisse, Signal-Scan, Backtest, Paare und Ähnliche Werte fügen **einen Satz als Urteil** gegenüber einer Referenz hinzu (eine beliebige Bar, Buy and Hold, ein Kointegrationstest), mit der Regel, die es ergeben hat. Bei zu wenigen Fällen sagt das Urteil das, statt zu folgern.

Werte, die nicht nach demselben Kalender handeln, werden auf einem gröberen Takt verglichen, und das Ergebnis nennt ihn.

### Alle Werte auf einmal

Eine Aktion, die einen Datensatz nimmt, kann auf **jedem Wert** eines Universums laufen, bis zu 100. Der Vergleich stellt die Werte in einer Tabelle nebeneinander: Sortiere sie, wähle die Spalten, exportiere sie als CSV oder speichere sie als Tabelle der Studie. Ein fehlgeschlagener Wert wird mit seinem Grund aufgeführt und hält die anderen nicht auf.

Hake in einer Rangliste von Ähnliche Werte Zeilen an, um eine mit dem Zielwert zu paaren, sie zu profilieren oder sie als neues Universum zu speichern.

## Tabellen

Eine Tabelle einer Studie ist eine **Editor-Datenbank**, gespeichert im Editor-Ordner `Lab/<Studie>`. Der Reiter Tabellen listet sie, und **Im Editor öffnen** bietet die Ansichten, Sortierungen und Filter des Editors. Es gibt nur eine Kopie, eine Änderung auf einer Seite ist also dieselbe Änderung auf der anderen.

## Dateien und Verknüpfungen

**Dateien** sind die Dateien einer Studie: Uploads, von einer URL geholte Seiten, Exporte, Skripte und was sie erzeugt haben. Der Betrachter zeigt PDF, HTML, Markdown, CSV, JSON, Bilder und Text. Eine geholte HTML-Seite wird ohne Skripte und ohne Netzwerkzugriff angezeigt. Hake mehrere Dateien an, um sie auf einmal zu löschen.

**Verknüpfte Objekte** sind Objekte anderer Module, auf die sich die Studie stützt: ein Dokument, ein Datensatz, ein gespeicherter Backtest, eine Strategie, ein Indikator, ein Signal, Alarm oder Hive des Scanners, eine Chart-Liste. Das Lösen einer Verknüpfung löscht das Objekt nie. Ein in seinem eigenen Modul gelöschtes Objekt wird als „fehlt“ angezeigt.

**Temporäre Objekte** sind die, die ein Lauf für diese Studie in einem anderen Modul angelegt hat. Sie heißen dort `lab:<Studienkürzel>/...`, damit man sie unterscheiden kann. **Behalten** macht eines dauerhaft und entfernt das Präfix. Sie lassen sich einzeln, pro Lauf oder alle auf einmal löschen; nichts wird ohne Anforderung gelöscht.

## Agent

Der Reiter **Agent** nimmt ein Rechercheziel. Der Lauf arbeitet auf dem Server: Schließe die Seite und komm zurück, der Verlauf wird von Anfang an wiedergegeben. Du kannst eine Anweisung senden, während er arbeitet (sie wird am Ende der laufenden Runde gelesen), pausieren, fortsetzen, stoppen und einen beendeten Lauf mit einem Folgeauftrag weiterführen. Ein durch einen Serverneustart unterbrochener Lauf kann fortgesetzt werden.

Der Agent nutzt die Anbieter, Modelle, Personas, das Gedächtnis und die externen MCP-Server des [Agent-Moduls](/de/modules/agent). Kein Anbieter ist vorausgewählt, und das Lab arbeitet erst als Agent, wenn dort einer konfiguriert ist. Der manuelle Teil des Labs braucht keinen.

Was er in einem Lauf tut:

- er startet die Aktionen des Katalogs, einzeln oder im Stapel, und liest ihre Ergebnisse;
- er legt Tabellen an und füllt sie;
- er holt Webseiten in Dateien und liest sie;
- er führt Python in der Sandbox aus, wenn sie gestartet ist;
- er führt eine Seite **Plan und Notizen** im Editor-Ordner der Studie (Ziel, Plan, Entscheidungen, Fortschritt, Befunde, offene Fragen), die bei jedem Fortsetzen erneut gelesen wird;
- er startet **Unteragenten** für begrenzte Aufgaben. Jeder arbeitet in seinem eigenen Kontext und gibt ein kurzes Ergebnis zurück;
- er schreibt den Bericht, mit einer Quelle zu jeder Zahl.

Ein Werkzeugergebnis, das zu lang für den Kontext ist, wird als Datei gespeichert und in Abschnitten gelesen. Lange Läufe werden zu einer Zusammenfassung verdichtet.

### Zugriff

**Zugriff über das Lab hinaus** legt fest, was ein Lauf außerhalb der Studie erreichen darf:

- **Lab-Recherche** (Standard): liest alle Module außer denen des Handels (Broker, Orders, Bots), legt in Lab, Editor, Scanner, Backtest, Charts, Quant Tools, Fundamentals und Historical Data an, löscht nichts außerhalb der Studie. Seine Stufen lassen sich unter **Einstellungen → MCP** beim Token namens „Lab research“ ändern.
- **Eines meiner Tokens**: die Module und Stufen eines MCP-Tokens, das du wählst.
- **Nur Lab**: die Studie, ihre Aktionen, Tabellen, Dateien und Notizen.

**Automatikmodus** aus: Jeder Schreibzugriff außerhalb der Studie fragt dich zuerst, egal was die Persona erlaubt. An: Anlagen gehen durch. Ein Löschen fragt in beiden Fällen.

### Laufeinstellungen

Pro Studie: das Modell des Hauptagenten, der Unteragenten und der Zusammenfassungen, die Denkstufe, das Kontextfenster und die Verdichtungsschwelle, maximale Ausgabe-Tokens, Werkzeugrunden pro Lauf und pro Unteragent, gleichzeitige Unteragenten, Prompt-Caching und ein Limit pro Lauf in Ausgabe-Tokens oder in Dollar. **Verbrauch des Agenten** zeigt Tokens, Cache-Lese- und Schreibvorgänge, Anfragen und Kosten nach Lauf, nach Rolle und nach Modell.

## Graph

Der Reiter **Graph** zeichnet den Weg einer Studie in Bahnen: Eingaben (Datensätze, Webquellen), Läufe, was Agenten gestartet haben, Ausgaben (Tabellen, Dateien, Objekte in anderen Modulen), Bericht. Er wird aus den Läufen und den Verknüpfungen gebaut und aktualisiert sich, während ein Lauf arbeitet. Klicke auf einen Knoten, um den Lauf, die Tabelle, die Datei oder das Objekt in seinem Modul zu öffnen.

## Bericht

Der Reiter **Bericht** enthält einen Markdown-Bericht pro Studie. Es gibt drei Wege, ihn zu füllen, und sie lassen sich kombinieren:

- **Mit KI schreiben** startet den Agenten der Studie. Er liest den aktuellen Bericht, die Notizen und jedes Ergebnis und schreibt dann den vollständigen Bericht oder ergänzt den vorhandenen. Die Seite zeigt den Text, während er geschrieben wird. Dafür ist ein konfigurierter Agent nötig, siehe [Agent](#agent).
- **Rohergebnisse einfügen** entwirft ihn aus den Läufen, Tabellen und Dateien. Vor dem Ersetzen eines Berichts mit Inhalt wird nachgefragt.
- Bearbeite ihn von Hand.

Eine Quelle wird mit `[run:<id>]`, `[group:<id>]` (ein Stapel), `[piece:<id>]` oder `[table:<id>]` zitiert und erscheint als nummerierter Link darauf. Export als Markdown, Text oder PDF.

### Diagramme in einem Bericht

Ein eingezäunter Codeblock der Sprache `chart` zeichnet ein Diagramm. Er nennt eine Quelle der Studie, nie die Zahlen, sodass ein Diagramm immer zeigt, was seine Quelle enthält:

````md
```chart
{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"], "title": "Sharpe by asset"}
```
````

| Quelle | Block |
|---|---|
| Ein Diagramm eines Laufs | `{"run": "<id>", "chart": "equity"}` |
| Eine Kennzahl eines Stapels, ein Balken pro Wert | `{"group": "<id>", "y": "max_drawdown"}` |
| Spalten einer Tabelle | `{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"]}` |
| Spalten einer CSV-Datei | `{"piece": "<id>", "kind": "line", "x": "time", "y": ["rsi"]}` |
| Ein Bild, zum Beispiel eines aus einem Skript | `{"piece": "<id>"}` |

Der Agent schreibt diese Blöcke selbst. Diagramme erscheinen auf der Seite und im PDF; eines, das nicht gezeichnet werden kann, nennt den Grund.

## Code-Sandbox {#code-sandbox}

Für das, was der Katalog nicht abdeckt, kann eine Studie ein **Python-Skript** ausführen. Die Sandbox ist ein optionaler, separater Container. Ohne sie funktioniert der Rest des Labs.

Starte sie auf dem Host (der Befehl steht auch in den **Lab-Einstellungen**, mit einer Schaltfläche zum Kopieren):

```bash
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core
```

- Das Skript erhält die Datensätze, Tabellen und Dateien, die du anhakst, in `data/`, `tables/` und `pieces/`, aufgeführt in `inputs.json`. Es schreibt unter `out/`. Dort geschriebene Dateien werden zu Dateien der Studie, und CSV-Dateien können zu Tabellen werden.
- Der Container hat kein Netzwerk, keinen Zugriff auf die Datenbank und kein Geheimnis. Er kann auch die App nicht aufrufen.
- Zeitlimit pro Lauf: standardmäßig 120 s, höchstens 1800 s. Speicher und CPU sind durch `OTW_LAB_SANDBOX_MEM` (2 GB) und `OTW_LAB_SANDBOX_CPUS` (2) begrenzt.
- Installiert: pandas, numpy, scipy, statsmodels, scikit-learn, matplotlib, pyarrow. Füge Pakete unter **Lab-Einstellungen → Zusätzliche Pakete** hinzu und führe den Befehl dann erneut aus, um das Image neu zu bauen. Das Netzwerk wird nur beim Bauen genutzt.

Das Skript und seine Ausgabe bleiben als Dateien des Laufs erhalten, sodass eine Berechnung nachgelesen und erneut ausgeführt werden kann.

Code startet nur aus der App: Die Skriptausführung ist nicht im MCP-Katalog.

## Von einem externen Agenten

Die Studien, Universen, Aktionen, Läufe, Tabellen, Dateien, Verknüpfungen, der Graph und der Bericht des Labs sind im [MCP-Katalog](/de/config/ai-agents), unter dem Modul `lab` eines Tokens. Ein externer Agent kann eine Studie so steuern wie der eingebaute. Codeausführung und das Herunterladen von Binärdateien bleiben außen vor.

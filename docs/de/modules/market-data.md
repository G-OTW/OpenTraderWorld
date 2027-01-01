# Marktdaten & Backtesting

Diese Module bilden eine Kette: **Historical Data** lädt Kurshistorie in lokale Datensätze; **Backtest** und **Quant Tools** arbeiten mit diesen Datensätzen, **Charts** zeichnet jedes Instrument, das ein Konnektor bedient, gespeichert oder nicht, und **Scanner** durchsucht Instrumente auf denselben Konnektoren. Alle vier setzen voraus, dass Historical Data installiert ist, da es den Datensatzkatalog besitzt, den sie lesen. **Optionen** liest seine Ketten direkt von einem Konnektor und braucht keinen Datensatz.

## Historical Data {#histdata}

Lade OHLCV-Candles von externen Anbietern in Datensätze, die in deiner Datenbank gespeichert werden, oder [importiere eine Datei](#import), die du bereits hast. Einmal gespeichert, gehören die Daten dir: charten, backtesten, exportieren, ohne erneutes Abrufen.

### Anbieter & Zugangsdaten

Anbieter werden einmal zentral als **[Daten-Konnektoren](/de/config/connectors)** konfiguriert: ein benanntes Anbieterkonto mit seinen Zugangsdaten, einem optionalen Anfragelimit und den Modulen, die es nutzen dürfen. Historical Data hat **keine eigenen Anbieter-Einstellungen**: Die Schaltfläche **Konnektoren** im Seitenkopf, neben den Tabs *Download* und *Datensätze*, öffnet dieselbe gemeinsame Ansicht, die du in den Einstellungen findest, in einem Pop-up. Fehlen dem gewählten Konnektor seine Zugangsdaten, nennt das Formular sie und bietet *Einstellungen öffnen* an, was dieses Pop-up öffnet.

Manche Anbieter sind **schlüssellos** (Binance und Binance Futures, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo Finance) und funktionieren sofort; andere brauchen einen API-Schlüssel, und die meisten haben Gratis-Tarife. Ein Konnektor, dem die Zugangsdaten fehlen, zeigt *braucht Zugangsdaten* und wird übersprungen, bis du sie setzt.

Ausgehende Aufrufe werden unter **Einstellungen → API-Rate** gezählt, damit du deine Nutzung des Gratis-Kontingents beobachten kannst.

### Herunterladen

Wähle Anbieter, Anlageklasse, Timeframe, Ticker und Datumsbereich, dann **Herunterladen**. Hinweise:

- **Ticker werden zuerst geprüft.** Das Ticker-Feld schlägt beim Tippen Symbole des Anbieters vor. Bei **Herunterladen** muss jeder Ticker beim Anbieter aufgelöst werden, bevor etwas eingereiht wird: Einer, den er nicht führt, wird mit den nächstliegenden Treffern abgelehnt, die er führt, und nichts wird eingereiht. Ein Anbieter ohne Symbolsuche prüft den Ticker stattdessen mit seinem ersten Download.
- **Futures** nutzen Kontraktcodes: Basis + Monatsbuchstabe + Jahresziffer (`F G H J K M N Q U V X Z` = Jan…Dez), z. B. `GCJ5` für Gold April 2025.
- **Optionen** werden aus Basiswert, Verfall, Call/Put und Strike gebaut.
- **Intraday-Limits**: Yahoo Finance liefert Intraday-Bars nur für einen begrenzten Rückblick: 30 Tage bei 1m, 60 Tage bei 5m und 15m, 730 Tage bei 1h. Ältere Historie ist bei **1d / 1w** ohne Limit verfügbar. Bei einem Yahoo-Konnektor warnt dich das Formular, bevor du einen unmöglichen Bereich einreihst.

::: warning Vor v0.0.15 heruntergeladene Datensätze
Vor v0.0.15 konnte ein Download oder ein Update, das die aktuelle Zeit erreichte, die noch entstehende Candle speichern, und spätere Updates begannen danach. Ein solcher Datensatz kann **unvollständige Candles** enthalten (High, Low, Close und Volumen abgeschnitten). Lade ihn erneut herunter, um sie zu ersetzen. Seit v0.0.15 wird eine Candle erst gespeichert, wenn ihre Periode beendet ist.

| Anbieter | Datensätze, die unvollständige Candles enthalten können |
|---|---|
| Coinbase, Kraken, Yahoo Finance, Alpaca, Massive, EODHD, Alpha Vantage, Capital.com, Interactive Brokers | vor v0.0.15 heruntergeladen oder aktualisiert |
| Binance (Spot) | vor v0.0.12 heruntergeladen oder aktualisiert |
| Binance USDⓈ-M, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, OANDA, TradeStation, FOREX.com | keine |
:::

### Mehrere auf einmal

Ein Formular reiht einen ganzen Batch ein: Kreuze **so viele Timeframes** an, wie du brauchst, und tippe **mehrere Ticker durch Kommas getrennt** (`BTCUSDT, ETHUSDT, SOLUSDT`). Pro Paar aus Symbol × Timeframe wird ein Download eingereiht (3 Symbole × 2 Timeframes = 6 Downloads), alle über denselben Konnektor und denselben Datumsbereich.

Bevor du auf Herunterladen drückst, **beziffert das Formular den Batch**: wie viele Downloads es sind, ungefähr wie viele Anbieter-Anfragen das kostet und die Mindestdauer (sie laufen nacheinander, um die Rate-Limits des Anbieters einzuhalten). Trägt der Konnektor ein [Anfragelimit](/de/config/connectors#request-limits), zeigt ein kleines Messgerät, wie viel des aktuellen Fensters schon verbraucht ist, und die Zeile warnt dich, wenn der Batch darüber hinausgeht. Er wird nicht blockiert: Der Rest wartet, bis das Kontingent zurückgesetzt wird, und läuft von selbst weiter.

### Die Jobs beobachten

Downloads laufen als **Jobs** im Hintergrund, Chunk für Chunk, mit Live-Fortschritt. Filtere Jobs nach Status, Anbieter, Timeframe oder Ticker; ein Batch ist unter einer Kopfzeile gruppiert, die zeigt, wie viele seiner Downloads fertig sind.

- **Ein Job, der ein Limit erreichte, ist `wartend`, nicht fehlgeschlagen.** Die Zeile sagt warum (*Kontingent erreicht* oder *Anbieter-Rate-Limit*) und zählt bis zu dem Moment herunter, an dem er von selbst weiterläuft.
- **Abbrechen** stoppt jeden unfertigen Job, und ein Klick bricht **den Rest eines Batches** ab. Ein Abbruch wirkt innerhalb einer Sekunde, auch mitten in einer Anfrage: Der laufende Chunk wird verworfen, und die bereits geschriebenen Bars bleiben erhalten.
- **Neu starten** bei einem fehlgeschlagenen, abgebrochenen oder unvollständigen Job reiht ihn erneut ab der Stelle ein, an der er aufhörte; die bereits gespeicherten Bars bleiben erhalten.
- Eine lange Pause und das Ende eines Batches lösen eine Benachrichtigung aus, an die [Kanäle](/de/config/settings#notifications) gepusht, die Historical Data gewährt wurden.

### Datensätze

Der Tab **Datensätze** listet alles Gespeicherte: Bar-Anzahl, Datumsbereich, Größe. Filtere die Liste nach Anbieter, Timeframe, Ticker, Tag oder einer Mindestgröße (*Min. MB*) und sortiere sie nach Dateigröße. Jede Zeile trägt drei Schaltflächen dorthin, wo die Reihe als Nächstes hingeht: **Chart**, **Backtest** und **Quant**, jede öffnet das Modul auf diesem Datensatz. Alles, was die Reihe pflegt, liegt im Menü **Weitere Aktionen** der Zeile:

- **Neuere abrufen**: Bars holen, die neuer sind als die zuletzt gespeicherte (einen Datensatz auffüllen).
- **Aktualisieren**: ein [geplantes Aktualisieren](#refresh) seiner letzten Bars.
- **Lücken prüfen**: findet fehlende Candles, unterschieden von Feiertagen und ruhigen Minuten, und holt die ausgewählten nach Anzeige der Request-Schätzung.
- Als **CSV** oder **Parquet** **exportieren**. CSV öffnet sich in jeder Tabellenkalkulation; Parquet sind dieselben Bars typisiert und komprimiert, etwa ein Zehntel der Größe, von `pd.read_parquet` ohne Datums-Parsing oder Dtype-Raten gelesen. Die Parquet-Datei trägt außerdem Instrument, Timeframe und Quelle in ihren eigenen Metadaten, sodass das Zurückimportieren irgendwo in der App das Formular von selbst ausfüllt.
- Einen Datensatz **löschen** (verwirft alle seine Bars).

Downloads von Capital.com, OANDA und FOREX.com speichern auch **Bid und Ask** jeder Candle; bei den anderen Anbietern holt ein Backtest sie, wenn er sie [braucht](#bid-ask-providers).

Importierte Datensätze stehen in derselben Liste, benannt nach der Herkunft ihrer Datei statt nach einem Anbieter. Ihr Menü **Weitere Aktionen** hat kein *Neuere abrufen*: Es steht kein Anbieter dahinter, und einen zu erweitern geht nur über eine weitere Datei.

#### Geplantes Aktualisieren {#refresh}

**Aktualisieren** an einem Datensatz legt fest, wie oft seine letzten Bars neu geholt werden: aus, jede Minute, alle 5 Minuten, 15 Minuten, jede Stunde oder jeden Tag, über ein Fenster der letzten *N* Bars (standardmäßig 200). Jeder Durchlauf geht über den eigenen Konnektor des Datensatzes, eine benutzerdefinierte HTTP-Quelle eingeschlossen, hält dessen Pause zwischen Anfragen ein und stoppt an seinem erklärten Kontingent; geschrieben werden nur Bars, deren Periode zu Ende ist, über das Gespeicherte. Die Zeile zeigt, wann es zuletzt lief, oder warum es fehlschlug.

Ein importierter Datensatz wird aktualisiert, wenn er weiß, wo seine Datei liegt: eine **URL** (abgerufen unter demselben Schutz vor privaten Adressen wie eine benutzerdefinierte HTTP-Quelle) oder ein Pfad im **Import-Ordner** des Servers (`OTW_IMPORT_DIR`, standardmäßig `/data/import`; das Volume in `deploy/docker-compose.yml` auskommentieren). Die Datei wird mit dem Mapping des letzten Imports erneut gelesen, und ihre letzten *N* Bars werden geschrieben. Ein Pfad, der den Ordner verlässt, per `..` oder per Link, wird abgelehnt. Eine Push-Quelle hat nichts abzurufen, und ein Import ohne Quelle hat nichts zu lesen: Beide lehnen ein Aktualisieren ab und sagen es.

### Eigene Datei importieren {#import}

**Import** im Tab Datensätze liest Kurshistorie, die du schon hast: einen Börsen-Dump, einen Broker-Export, eine Tabelle, ein Anbieterarchiv. CSV, TSV, TXT, JSON oder **Parquet**, bis zu 20 MB, eine Zeile pro Bar.

Die Datei verlässt zwischen den Schritten nie deinen Browser und wird nie auf dem Server gespeichert: Jeder Schritt sendet sie erneut, es gibt also keinen halb fertigen Upload, der fortzusetzen oder aufzuräumen wäre.

**Die Spalten werden vorgeschlagen, du bestätigst sie.** Header werden gegen ein mehrsprachiges Wörterbuch (sechs Sprachen) *und* gegen das abgeglichen, wie die Werte tatsächlich aussehen, sodass `Date;Ouverture;Plus haut;…` und `open_time,open,high,low,close,volume` beide zugeordnet landen. Ein Punkt neben jeder Spalte zeigt, wie sicher der Detektor ist; was er nicht sicher weiß, überlässt er dir. Eine Spalte zu korrigieren lehrt ihn: Die nächste Datei mit diesem Header ordnet sich selbst zu. **Bereinigte** Open-, High-, Low- und Close-Spalten (das `Adj Close` eines Anbieters) werden ihren eigenen Feldern zugeordnet und nie als Preis gelesen.

Eine Datei, die mehrere Tabellen stapelt (ein Broker-Auszug, jede Zeile mit ihrem Abschnitt gekennzeichnet), bekommt eine Auswahl **Tabelle**: Wähle die Tabelle mit den Bars oder *Ganze Datei, flach*, um sie als ein Raster zu lesen.

Eine Parquet-Datei wird in dasselbe Raster gelesen wie eine CSV, Spaltenerkennung, Zuordnungsschritt und Vorschau funktionieren also identisch. Ihre Typen werden respektiert: Ein altes INT96-Timestamp (was Spark und ältere pandas schreiben) und ein `DATE` werden zu Daten, ein `DECIMAL` behält seine Skala, ein Null bleibt eine leere Zelle. Derselbe Reader bedient die Importe von Journal und Portfolio, auch diese akzeptieren also Parquet.

**Zeitstempel** werden als Daten oder als Unix-Ganzzahlen in Sekunden, Millisekunden, Mikrosekunden oder Nanosekunden gelesen, pro Spalte erkannt und überschreibbar. Ein Text-Zeitstempel ohne Zeitzone wird mit dem von dir gewählten Offset gelesen, der entscheidet, *zu welcher Periode* jede Zeile gehört, nicht bloß, wie sie angezeigt wird.

**Was fehlt, wird aufgefüllt, nie erfunden.** Eine Datei mit einer einzelnen Preisspalte ist eine Close-Serie (ein NAV, ein Indexstand): Open, High und Low werden aus dem Close gefüllt, was eine flache Bar ergibt, und das Formular sagt das. Eine Spalte, die du zugeordnet hast und die in einer Zeile leer ist, ist ein Fehler, der ihre Zeile nennt, keine Null.

Bevor etwas geschrieben wird, meldet die Vorschau über die ganze Datei: Bars, Zeilen, Spalten, das erste und letzte Datum, den Abstand, den deine Zeitstempel tatsächlich haben (als Timeframe angeboten), bei diesem Abstand fehlende Perioden, Zeilen, die sich eine Periode teilen, Bars, deren High/Low ihr Open/Close nicht einschließt, und jede Zeile, die nicht gelesen werden konnte.

**Was die Datei nicht sagen kann, sagst du.** Eine Datei sagt „Close“; sie sagt nicht, dass die Bars AAPL täglich sind. Der Import fragt also nach:

- **Ticker**, **Anlageklasse** und **Timeframe** (der Timeframe ist aus dem eigenen Abstand der Datei vorbefüllt).
- **Quelle**: der Broker, Handelsplatz oder Anbieter, von dem die Datei stammt, Freitext. Sie ist *Teil der Serienidentität*, sodass dasselbe Instrument, von zwei Brokern exportiert, zwei Datensätze bleibt statt zwei zu einem gemittelten Band.
- **Name** und **Tags**: deine eigenen Bezeichnungen, mit denen du die Serie im Katalog wiederfindest und filterst.

**Zweimal zu importieren ist sicher.** Ein erneuter Import landet im selben Datensatz und überschreibt Periode für Periode: gleiche Datei, gleiches Ergebnis. Überlappende Perioden werden in der Vorschau gezählt, bevor du festschreibst.

Eine von hier exportierte Parquet-Datei überspringt den Großteil dieses Formulars: Sie kennt ihren Ticker, ihre Anlageklasse, ihren Timeframe und ihre Quelle bereits und füllt nur die Felder, die du leer gelassen hast, sodass alles, was du getippt hast, weiter gewinnt. Exportieren, in pandas bearbeiten, zurückimportieren.

Einmal importiert, ist die Serie ein gewöhnlicher Datensatz: Backtests, Quant Tools, Journal-Anreicherung und die Faktor-Proxys des Portfolios lesen sie wie jeden heruntergeladenen.

### Eine benutzerdefinierte HTTP-Quelle {#custom-http}

Ein REST-Endpunkt, der Candles als JSON beantwortet, kann ohne Code ein Konnektor sein: **Konnektor hinzufügen**, **Custom HTTP source** wählen, den Endpunkt beschreiben, dann **Verbindung testen**. Jeder solche Konnektor ist eine eigene Quelle mit eigener Anbieter-ID, zwei davon teilen sich also nie einen Datensatz.

| Feld | Was es sagt |
|---|---|
| URL-Vorlage | Der Bars-Endpunkt. `{symbol}` ist Pflicht; `{tf}`, `{from}`, `{to}`, `{limit}` und `{asset_type}` werden gefüllt, wenn vorhanden. `{from}`/`{to}` folgen der Zeitstempel-Einheit; `{from_s}`, `{from_ms}`, `{from_iso}` (und dasselbe für `to`) erzwingen eine. |
| Methode, POST-Body | `GET` oder `POST`. Ein POST-Body ist JSON mit denselben Platzhaltern. |
| Timeframes | JSON vom Chart-Timeframe zum eigenen Token der Quelle, z. B. `{"1m": "1", "1h": "60", "1d": "D"}`. Nur diese Timeframes werden angeboten. |
| Zeilenpfad | Punktpfad zu den Zeilen (`data.candles`, `result.0`). Leer, wenn die Antwort die Zeilen sind. |
| Spalten | JSON, das benennt, wo `ts`, `open`, `high`, `low`, `close` und `volume` stehen. Eine Zahl ist eine Position (jede Zeile ist eine Liste), ein Text ein Schlüssel (jede Zeile ist ein Objekt, oder die Antwort ist ein Objekt aus parallelen Listen). `ts` und `close` sind Pflicht; ein fehlendes open, high oder low ergibt eine flache Bar auf dem Schlusskurs. |
| Zeitstempel-Einheit | `s`, `ms` oder `iso`. Eine ISO-Zeit ohne Offset wird als UTC gelesen. |
| Bar-Stempel | `open` (Standard) oder `close`. Ein Close-Stempel wird um eine Bar zurückgeschoben. |
| Tageszeitzone | IANA-Name des Ortes, an dem der Tag der Quelle beginnt (`America/New_York`). Tages- und Wochenbars werden zur Mitternacht dieses Tages gespeichert. |
| Anlageklassen | Kommagetrennte Gruppen, unter denen die Bars abgelegt werden. Leer bedeutet `other`. |
| Bars pro Anfrage, Pause | Die meisten Bars, die eine Anfrage liefert (`{limit}`), und die Pause zwischen zwei Anfragen. |
| Auth-Header oder Query-Parameter | Wohin die Zugangsdaten `auth_value` gehen. Der Wert selbst ist ein versiegeltes Credential, aus dem Tresor gesetzt. |
| Symbole, Symbol-URL, Pfad, Schlüssel | Eine feste Liste für die Symbolsuche oder ein Endpunkt, der eine beantwortet. Ohne beides tippst du das Symbol im Chart. |
| Testsymbol | Wonach **Verbindung testen** fragt. Der Test zeigt die letzten geparsten Bars, genau so, wie ein Download sie speichern würde. |
| Private Hosts erlauben | `true`, um einen Server in deinem eigenen Netzwerk zu erreichen. Standardmäßig wird eine Adresse, die auf Loopback, Link-Local oder einen privaten Bereich auflöst, abgelehnt, und der Fehler nennt sie. |

Ein Download läuft Fenster für Fenster: Deckt eine Antwort nur einen Teil ab, wird der Rest erneut angefragt, und eine Quelle, die nach vielen Anfragen noch zu kurz ist, ist ein Fehler, der *Bars pro Anfrage* nennt, nie eine stille Lücke. Eine Zeile, die nicht gelesen werden kann, ist ein Fehler, der die Zeile nennt.

**Presets.** *Preset exportieren* an einem Konnektor liefert seine Einstellungen als JSON, nie seine Zugangsdaten. Füge eines unter *Preset einfügen* im Hinzufügen-Formular ein, um dieselbe Quelle anderswo einzurichten.

Eine benutzerdefinierte HTTP-Quelle geht per Polling live, wie die REST-Anbieter: siehe [Live-Feed per Polling](/de/modules/charts#polled-live). Ein Skript kann außerdem per Webhook Bars in eine pushen, wie bei einer Push-Quelle unten.

### Push-Quelle {#custom-push}

Eine Quelle, die OpenTraderWorld nicht abrufen kann (signierte Anfragen, OAuth, Cursor-Paging, Protobuf, mehrere Symbole pro Antwort), wird stattdessen von deinem eigenen Skript gespeist: **Konnektor hinzufügen**, **Custom push source** wählen, dann in [Webhooks](/de/modules/productivity#webhooks) einen Webhook mit dem Ziel **Historical data** anlegen, das daran gebunden ist. Das Skript POSTet JSON an die Webhook-URL, in jeder Sprache.

| Feld | Was es sagt |
|---|---|
| Timeframes | Kommagetrennte Timeframes, in denen das Skript Bars pusht (`1m, 1d`). Ein Live-Chart kann außerdem Ticks in jeden davon falten. |
| Spalten, Zeitstempel-Einheit, Bar-Stempel, Tageszeitzone, Anlageklassen | Genau wie bei einer benutzerdefinierten HTTP-Quelle gelesen. |
| Symbole | Eine optionale feste Liste für die Symbolsuche. |

Zwei Payloads:

- `{"symbol": "ACME", "timeframe": "1m", "bars": [...]}`: die Bars, als Liste von Listen oder Liste von Objekten gemäß *Spalten*. Bars, deren Periode zu Ende ist, werden in den Datensatz von `(Quelle, Anlageklasse, Symbol, Timeframe)` geschrieben, beim ersten Schreiben angelegt. Die entstehende Bar erreicht die Charts, die sie beobachten, wird aber nicht gespeichert: Pushe sie erneut, wenn ihre Periode vorbei ist. Die neuesten Bars erreichen die Charts, die sie beobachten. Die Antwort nennt `written`, `first`, `last` und `forming_skipped` (ausgelassene entstehende Bars). Eine Bar, die nicht gelesen werden kann, lässt die ganze Payload mit dem Grund fehlschlagen; nichts wird halb geschrieben.
- `{"symbol": "ACME", "tick": {"ts": ..., "price": ..., "size": ...}}`: ein Trade, `ts` in der Zeitstempel-Einheit. Er wird in die entstehende Candle jedes Timeframes auf dem Bildschirm gefaltet. Ein Tick ist nur live: Beobachtet kein Chart, wird er mit `ignored` beantwortet und nirgends gespeichert, und ein Chart, der aufzeichnet, speichert die geschlossenen Candles, die er gefaltet hat.

Ein optionales `asset_type` wählt eine der Anlageklassen der Quelle (Standard: die erste). Ein Body ist höchstens 64 KB groß, sende lange Historie also in Stapeln. Eine Push-Quelle lädt nichts herunter: Der Chart zeigt, was das Skript gesendet hat. Die Demo lehnt Pushes ab.

### Wertereihen {#value-series}

Eine Quelle kann **eine Zahl pro Periode** statt Candles tragen: VPI, einen Zins, einen Stimmungsindex, jede Zeitreihe. Setze **Form** (*Shape*) bei einer benutzerdefinierten HTTP- oder Push-Quelle auf `value` und mappe in *Spalten* `period_start` und `value` (beide Pflicht) und optional `released_at`, den Zeitpunkt, zu dem der Wert veröffentlicht wurde. **Frequenz** ist `1d`, `1W`, `1M`, `1Q`, `1Y` oder `irregular` (jede Zeile steht für sich: Zinsentscheide, Veröffentlichungen), und **Einheit** ist freier Text. Timeframes werden nicht abgefragt. Eine Zeile ohne Wert (leer, `null`, `NA`, `N/A`, `NaN`, `.`, `-`) wird übersprungen und gezählt, nie als 0 oder als vorheriger Wert gespeichert; jeder andere Text in der Wertspalte ist ein Fehler.

Eine Wertquelle ist kein Markt: Ihre Reihen werden in [Fundamentals](/de/modules/fundamentals#macro) gespeichert, nicht als Datensätze, und ihre Symbole sind Reihencodes.

- **HTTP.** `{symbol}` in der URL ist der Reihencode. Füge die Reihe aus Fundamentals hinzu (**Reihe hinzufügen**, deine Quelle in der Anbieterliste): Sie wird einmal abgerufen, um den Code zu prüfen, und dann mit den anderen Makroreihen aktualisiert.
- **Push.** POSTe `{"series": "CPI", "observations": [...]}` (Zeilen gemäß *Spalten*, optional `"title"`) an den an die Quelle gebundenen Webhook. Die Reihe entsteht mit ihrem ersten Push.
- **Datei.** Der Import speichert eine mit `shape: value` gemappte Datei genauso, unter dem Reihencode, den du angibst.

Eine Periode wird einmal gespeichert: Ein späterer Wert für sie ersetzt den früheren (die letzte Vintage gewinnt; keine Revisionshistorie), und eine fehlende Veröffentlichungszeit löscht nie eine bereits gespeicherte. Eine Zeile, die nicht gelesen werden kann, lässt die Payload mit ihrer Zeilennummer fehlschlagen.

Im Chart wird eine Reihe über den Tab **Datenreihen** des Indikatorblatts gezeichnet (siehe [Datenreihen im Chart](/de/modules/charts#data-series)).

### Ansehen, bevor du herunterlädst

Du musst keinen Job einreihen, um herauszufinden, ob ein Symbol das Speichern lohnt. Der Chart holt ein Fenster über einen Konnektor und **speichert nichts**; sieht das Fenster richtig aus, **speichere** es, und der normale Download-Job wird für genau diesen Bereich eingereiht. Das Speichern über bereits gehaltene Bars konsolidiert statt zu duplizieren, das Auffüllen eines Datensatzes aus dem Chart ist also sicher.

## Charts {#histviz}

Charts hat eine eigene Seite: [Charts](/de/modules/charts).

## Backtest {#backtest}

*Kombiniere Indikatorsignale, dimensioniere mit Pyramidisierung, miss den Edge.* Wähle einen Datensatz oder ein ganzes Portfolio, definiere Regeln, führe aus. Kein Code.

Ein Instrument, das du noch nicht gespeichert hast, ist eine Suche entfernt: **Live-Symbol suchen** in der Datensatzauswahl öffnet die Instrumentensuche des Charts, und das gewählte Fenster wird in Historical Data heruntergeladen und gespeichert, sodass jeder Lauf dieselben Bars liest und sich wiederholen lässt. Quant Tools hat dieselbe Schaltfläche.

### Strategie

- **Einstiegs- / Ausstiegsregeln** pro Seite, aus Vergleichen zwischen Indikatoren, Preis und festen Werten gebaut. Gruppiere Regeln mit **UND** (alle müssen gelten) oder **ODER** (eine genügt).
- **Richtung**: long, short oder beides. Optionen: die Short-Seite als Spiegel der Long-Seite ableiten (inverse Operatoren, Oszillator-Level gespiegelt: RSI unter 30 wird zu RSI über 70; ADX-, ATR- und Volumenfilter bleiben, wie sie sind), und **Stop & Reverse** (die Position umdrehen, wenn das Gegensignal feuert).
- **Stop-Loss / Take-Profit** pro Seite: Jeder ist ein Kästchen, das du unabhängig ein- oder ausschaltest (Prozent des durchschnittlichen Einstiegs oder ein Vielfaches der ATR der letzten Candle, die vor dem Einstieg schloss). Ohne Ausstiegsregeln erfolgen Ausstiege über SL/TP, den Trailing-Stop oder Umkehr.
- **Trailing-Stop** pro Seite: ein Prozentsatz des besten Preises seit dem Einstieg oder ein Preisabstand (*Abstand*), optional erst ab diesem Gewinn aktiv (*Start bei*), mit optionalem Nachziehen auf den Einstiegskurs (*Break-even bei*). Sein Level wird bei jedem Candle-Schluss neu berechnet und wird nie lockerer; der Ausstieg löst innerhalb der Candle aus, wie der Stop-Loss.

### Sizing, Konto & Kosten

- Dimensioniere nach **Prozent des Eigenkapitals** oder **fester Menge/Lots/Kontrakte**, mit **Hebel** und **Startkapital**. Eine feste Menge **skaliert mit dem Hebel**, nach der Retail-Konvention, ein Hebel von 3 bei fester Größe 1 eröffnet also 3 Einheiten.
- **Pyramidisierung**: bis zu N gestapelte Einstiege erlauben, wenn das Einstiegssignal erneut feuert; SL/TP folgen dann dem durchschnittlichen Einstiegspreis. Ein Zukauf wird zur Eröffnung gesendet, bevor die Candle getestet wird: Eine Candle, die dann den Stop trifft, schließt die vom Zukauf gemachte Position, und ein vom Zukauf verschobener Stop (Breakeven) wird auf derselben Candle getestet.
- **Kosten**: Gebühr (fest oder % des Notionals, pro Trade oder pro Einheit) und **Spread %**, damit die Ergebnisse keine Fantasie sind. Eine Gebühr kann negativ sein, für einen Maker-Rebate oder einen Broker, der pro Fill zahlt. Die Einstiegsgebühr verlässt das Cash beim Fill, wie ein Broker sie belastet, sodass Eigenkapital, Drawdown und Zukäufe einer offenen Position netto davon sind.
- Einstellungen ohne Bedeutung (kein Kapital, eine Größe oder ein Hebel von null oder darunter, ein Kontrakt ohne Wert, ein nicht handelbares Gitter) werden vor dem Lauf abgelehnt, ebenso ein Datensatz mit einer Candle, die keine ist (ein High unter dem Low, ein Preis, der keine Zahl ist), wobei diese Candle benannt wird.

### Sizing (erweitert)

Jenseits von Prozent des Eigenkapitals und fester Menge:

- **Risiko pro Trade**: so dimensionieren, dass ein Stop-Loss-Treffer einen festen % des Eigenkapitals kostet (braucht einen Stop auf der gehandelten Seite).
- **Fraktionales Kelly**: Dimensioniere aus Trefferquote und Payoff der letzten *N* Signal-Trades der Strategie, übersprungene eingeschlossen (ein Breakeven-Trade ist weder Gewinn noch Verlust), skaliert mit dem von dir gewählten Bruchteil und gedeckelt; bis das Fenster sich füllt, wird eine Warm-up-Größe genutzt. Eine Verlustphase pausiert Einstiege, ohne sie für immer zu stoppen: Sie setzen wieder ein, sobald der Edge zurückkommt.
- **Eigenkapitalstufen**: eine Tabelle von Schwellen; die höchste Stufe, deren Level ≤ aktuelles Eigenkapital ist, legt die Größe fest.

### Portfolio (Multi-Asset)

Füge mehrere Datensätze hinzu (bis zu 8) und führe eine Strategie über alle auf einer **zusammengeführten Uhr** aus (alle auf denselben Timeframe festgelegt):

- Eine **Ausrichtungsvorschau** zeigt die Länge der zusammengeführten Uhr, das überlappende Fenster, Indikator-Warm-up-Bars (einschließlich des kumulierten Rückblicks eines verketteten eigenen Indikators) und fehlende Bars pro Asset, alles vor der Simulation.
- **Portfolio-Limits**: begrenze die Zahl offener Positionen und das Gesamt-/Pro-Asset-Exposure. Eine Position, die zu einer Eröffnung gehalten wird, behält dort ihren Platz, auch wenn sie später in dieser Candle schließt.
- **Sitzungen**: Assets, deren Candles zu unterschiedlichen Stunden öffnen (ein Krypto-Tag um 00:00 UTC, ein New Yorker um 13:30), handeln in dieser Reihenfolge. Eine Order bei der früheren Eröffnung dimensioniert und prüft ihre Limits am vorherigen Schluss des späteren Assets, nicht an einer Eröffnung, die noch nicht stattgefunden hat.
- Eine **Aufschlüsselung pro Asset** meldet Trades, Netto-PnL, Gebühren, Trefferquote und Exposure je Instrument.

### Grid-Strategie

Eine Leiter von Preislevels auf **einem** Datensatz, zwischen einer unteren und oberen Grenze; jede Zelle kauft tief und verkauft am nächsthöheren Level, **long**, **short** oder **neutral**. Dimensioniere eine feste Menge pro Level oder teile ein Gesamtbudget auf die Zellen auf, mit optionalen Stops über/unter der Leiter. Ergebnisse melden Fills, Round Trips und den End-Bestand.

- **Neutral** handelt beide Seiten der Mittellinie: Die Zellen darunter kaufen und verkaufen ein Level höher, die Zellen darüber verkaufen short und kaufen ein Level tiefer zurück. Es braucht eine ungerade Zahl von Leveln.
- Ein Kauf liegt nur auf einer Linie **unter** dem letzten Schluss (ein Verkauf darüber) und füllt an der Linie oder zur Eröffnung, wenn die Candle darüber hinaus öffnet. Ziele füllen genauso.
- Ein **Stop** unter oder über der Leiter füllt an seinem Level (zur Eröffnung bei einer Lücke), nach den Fills, die der Kurs auf dem Weg dorthin traf, und hält dann das Grid an.
- Ohne Grenzen erstreckt sich die Leiter über die bisher bekannte Spanne: das tiefste Tief und höchste Hoch der Candles vor jeder.
- Außerhalb des Handelsfensters mit *schließen* geht der Bestand zur Eröffnung, vor allem anderen in der Candle.

### DCA (Sparplan)

Ein dritter Modus neben Signalregeln und dem Grid, für die Art, wie das meiste Geld tatsächlich angelegt wird: ein **gewichteter Korb**, über die Zeit gekauft, nie rebalanciert.

- **Gewichte, fest.** Jeder eingesetzte Euro wird nach den Gewichten aufgeteilt, die du pro Ticker setzt. Nichts wird rebalanciert, eine Regel, die bei einem von fünf Assets feuert, setzt also den eigenen Anteil dieses Assets ein.
- **Geld hinein.** Das Startkapital wird in einem Zug bei der ersten Bar jedes Assets gekauft. Alles danach ist **neues Geld**: ein wiederkehrender Beitrag (pro Bar, Tag, Woche, Monat, Quartal oder Jahr, bei Eingang investiert oder als Cash gehalten) und Kaufregeln, die einen Betrag einzahlen, wenn ihre Bedingung gilt.
- **Kaufregeln**: ein fester Betrag, ein % des Cash, des Portfolios oder der Einstandsbasis, mit einer maximalen Zahl an Auslösungen und einem Cooldown, gefüllt zur Eröffnung der nächsten Bar.
- **Verkaufsregeln**: ein % der Position, die ganze Position, eine Zahl Einheiten oder ein Betrag, ausgelöst durch ein **Gewinnziel**, eine Bedingung oder beides, mit dem Erlös als Cash gehalten oder entnommen.
- **Bedingungen** sind die gewöhnlichen Regelgruppen der Engine plus zwei für diesen Modus geschriebene Familien: **Marktkennzahlen** (Rückgang vom Hoch, Anstieg vom Tief, Veränderung über N Bars, Veränderung seit Beginn, relatives Volumen) und die **Live-Position** (P&L %, Drift seit dem letzten Kauf, Durchschnittskurs, Einheiten, Wert, Gewicht %, Cash %, Drawdown). Sie werden standardmäßig auf einem **gewichteten Korbindex** ausgewertet oder pro Asset, was dann nur die Assets kauft, die gelten.
- **Kennzahlen für einen Sparplan**, nicht für eine Strategie: Drawdown und Sharpe auf der **einzahlungsbereinigten (zeitgewichteten)** Kurve, damit eine Einzahlung nicht als Rally gelesen wird; Rendite auf das eingezahlte Geld; **IRR** für die kapitalgewichtete Rendite; und ein Benchmark mit demselben insgesamt eingezahlten Betrag, in einer Summe zu Beginn angelegt.

Sizing, Pyramidisierung und Stops gelten hier nicht: Die eigenen Regeln des Plans entscheiden jeden Fill.

### Handelsfenster

Ein Schritt **Filter** entscheidet, *wann* die Strategie eröffnen darf, auf der von dir gewählten Uhr: eine benannte Zeitzone (`America/New_York`), die der Sommerzeit folgt, oder ein fester UTC-Offset, der das nicht tut:

- **Wochentage** und **Sitzungen** (mehrere pro Tag, ein Ende vor dem Start läuft über Mitternacht).
- **Kalender**: nur an bestimmten Daten handeln oder nie an ihnen. *Nie* schlägt *nur*.
- Außerhalb des Fensters wird die Position entweder **gehalten** oder **geschlossen**, und Pyramiden-Zukäufe können ebenfalls blockiert werden. Einstiege werden gesperrt; Ausstiege, Stops und Take-Profits laufen auf jeder Bar weiter.

### Kosten & Ausführungsrealismus

- **Slippage**: eine feste Zahl Ticks oder ein Prozent des Preises, auf jeden Fill angewendet.
- **Funding**: ein konstanter Jahressatz auf das offene Notional für Perp-Schätzungen (Longs zahlen, Shorts erhalten).
- **Circuit Breaker**: Handel anhalten nach einem maximalen Tagesverlust (für den Tag) oder einem maximalen Drawdown (für den Lauf).
- **Instrumentenprofil**: Preis-Tick, Lot-Schritt, Mindestmenge und Kontraktmultiplikator, damit Größen und Preise auf einen realistischen Kontrakt einrasten. Jeder Fill und jeder Stop, jedes Ziel, Limit und jede Grid-Linie wird auf den Tick gerundet, gegen den Trader: Ein Kauf zahlt den Tick darüber, der Stop eines Longs sitzt einen Tick tiefer.

### Order-Ausführung {#execution}

Wie Stops und Ziele immer füllen:

- Ein Trade wird **auf der Candle, in der er eröffnet**, gegen seinen Stop und Take-Profit getestet, nicht erst ab der nächsten.
- Der **Take-Profit ist eine Limit-Order**: Er füllt am Ziel, ohne Slippage und ohne berechneten Spread, sobald die handelnde Seite es erreicht (Bid für einen Long, Ask für einen Short), oder erst, wenn der Preis es **durchhandelt**, falls du das wählst (Erweitert, *Ausführung*). Eine Candle, die **über das Ziel hinaus eröffnet**, füllt es zu dieser Eröffnung, vor allem anderen in der Candle.
- Der **Stop-Loss ist eine Stop-Order**: Er füllt am Stop oder zur Eröffnung, wenn die Candle darüber hinaus gappt, und zahlt Spread und Slippage.
- Erreicht eine Candle **sowohl** den Stop als auch das Ziel und nichts anderes sagt, was zuerst kam, gewinnt der Stop.
- Ein innerhalb einer Candle geschlossener Trade (Stop, Ziel, Limit) wird nicht zur Eröffnung dieser Candle neu eröffnet, einem Preis von vor dem Ausstieg: Ein neuer Einstieg wartet auf die nächste Candle.
- Jedes bei einem Schluss entschiedene Signal wird zur **nächsten Eröffnung** ausgeführt: ein Einstieg, die Ausstiegsbedingung und *Ausstieg, wenn der Einstieg nicht mehr gilt*. Nichts füllt zum Schluss, der seine eigene Entscheidung erzeugte.
- MAE und MFE zählen nur, was der Trade erlebt hat: von seinem Fill bis zu seinem Ausstieg, nie den Rest der Candle, nachdem er sie verließ.

Optionen im Schritt **Erweitert** (*Ausführung*), alle standardmäßig aus:

- **Einstiegs-Order**: Market oder **Limit**. Ein Limit liegt zum Kaufen unter und zum Verkaufen über der Referenz, mit einem Offset (Prozent, Preisabstand oder ATR-Vielfaches) vom Schluss der Signal-Candle oder der Eröffnung der nächsten Candle. Es bleibt für die von dir gesetzte Anzahl Candles gültig, füllt bei Berührung oder nur, wenn der Preis es durchhandelt, und füllt zum eigenen Preis ohne Slippage (zur Eröffnung, wenn eine Candle darüber hinaus öffnet). Ein Signal, das weiter gilt, bewegt keine ruhende Order. Pyramiden-Zukäufe folgen derselben Regel.
- **Ausstiegs-Order**: dieselbe Wahl für Signal-Ausstiege (die Ausstiegsbedingung und *Ausstieg, wenn der Einstieg nicht mehr gilt*). Ein Ausstiegs-Limit, das nicht rechtzeitig füllt, **geht entweder zur nächsten Eröffnung auf Market** oder wird **storniert**. Ein Stop-and-Reverse bleibt ein Market-Flip.
- **Niedrigeren Timeframe für SL/TP prüfen**: Erreicht eine Candle sowohl Stop als auch Ziel oder füllt ein Limit mitten in der Candle, liest der Lauf einen niedrigeren Timeframe desselben Instruments (gleicher Anbieter) *nur innerhalb dieser Candle*, um zu sehen, was zuerst kam. Er liest zuerst einen gespeicherten Datensatz bei diesem Timeframe, dann von einem früheren Lauf heruntergeladene Candles, die für spätere Läufe aufbewahrt werden. *Auto* nimmt den feinsten gespeicherten Timeframe, sonst den feinsten, den der Anbieter in einer Anfrage pro Candle liefert. Candles des niedrigeren Timeframes, die nicht zur Candle passen (andere Extrema), werden nicht genutzt.
- **Fehlende Candles des niedrigeren Timeframes herunterladen**: Mit dieser Option werden die Candles, die ein Lauf braucht und nicht hält, vom Anbieter heruntergeladen, und nur diese. Nach einem Lauf sagt ein Hinweis, wie viele Candles mangels dieser als Stop entschieden wurden, mit den Kosten (Anfragen und Zeit) und einem Kästchen zum Abrufen. Ein Download bis etwa 4 Minuten startet von selbst in einem Fortschrittsfenster; ein längerer wartet auf dich, mit dem Rate-Limit des Anbieters und dem auf seinem Konnektor verbleibenden Kontingent, da er scheitern kann, wenn nicht genug übrig ist. Der Lauf wird dann mit den heruntergeladenen Candles wiederholt. Lehnt der Anbieter ab (keine Berechtigung oder kein Abo für diese Daten, ein Schlüssel, ein Rate-Limit) oder scheitert dreimal in Folge, hört der Lauf auf, ihn zu fragen, und sagt das neben den Ergebnissen. Ein [Bot](/de/modules/robots) mit der Option lädt die Candles unter der gerade geschlossenen Candle herunter, wenn sie sie braucht, und wartet einen Moment, bis der Anbieter sie veröffentlicht; ohne die Option oder wenn sie nie kommen, gewinnt der Stop.
- **Bid-/Ask-Preise nutzen**: Fills lesen Bid und Ask statt Mitte und Spread (ein Market-Kauf zahlt den Ask, Stop und Ziel eines Longs lösen am Bid aus). Sie werden vom Anbieter nur für die Candles geholt, in denen ein Fill stattfinden kann, auf dem einfachsten Weg, den er bietet (siehe Tabelle unten), und für spätere Läufe aufbewahrt. Ein kurzer Abruf startet nach dem Lauf von selbst, ein langer fragt vorher, mit demselben Fortschrittsfenster wie beim niedrigeren Timeframe. Eine Candle ohne Bid/Ask nutzt den Spread, und das Ergebnis sagt, wie viele das taten. Anbieter ohne historisches Bid/Ask lassen die Option aus und sagen warum.
- **Separate Maker-Gebühr** (im Block Kosten): Limit-Fills (Einstiegs- und Ausstiegs-Limits, Take-Profit) zahlen ihre eigene Gebühr, negativ für einen Rebate.
- **Rohpreise**: Aktien und ETFs werden auf Bars bepreist, die um Splits und Dividenden bereinigt sind, wo der Anbieter sie liefert (Yahoo, EODHD, Alpaca; Bars von Interactive Brokers kommen splitbereinigt). Hake dies an, um auf gehandelten Preisen zu laufen. Ein Aktien-Datensatz ohne bereinigte Serie wird neben den Ergebnissen markiert.

Das Ergebnis zeigt platzierte, gefüllte und verfallene Limit-Orders, bei wie vielen Candles sowohl ein Stop als auch ein Ziel in Reichweite waren und wie sie entschieden wurden (niedrigerer Timeframe oder Worst Case), und wie viele Fills auf Bid/Ask bepreist wurden.

#### Bid/Ask und Live-Preis je Anbieter {#bid-ask-providers}

| Anbieter | Historisches Bid/Ask (Backtest) | Live-Preis (Stops, Ziele, Limits der Bots) | Live-Bid/Ask (Fills der Bots) |
|---|---|---|---|
| Capital.com | Bid- und Ask-Candles | Ja | Ja |
| OANDA | Bid- und Ask-Candles | Nein, bei Candle-Schluss geprüft | Nicht genutzt |
| Interactive Brokers | Bid- und Ask-Candle-Serien | Ja | Ja |
| FOREX.com | Bid- und Ask-Candles | Nein, bei Candle-Schluss geprüft | Nicht genutzt |
| Alpaca | Quotes bei Eröffnung und Schluss der Candle (Aktien, ETFs, Krypto) | Ja | Ja |
| Massive | Quotes bei Eröffnung und Schluss der Candle (Aktien, ETFs, Optionen, Forex) | Ja | Ja |
| Binance, Binance Futures, Kraken, OKX, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, Coinbase | Keine, der Spread gilt | Ja | Ja |
| TradeStation, Yahoo, EODHD, Alpha Vantage | Keine, der Spread gilt | Nein, bei Candle-Schluss geprüft | Nicht genutzt |

Bei Quotes, die zur Eröffnung und zum Schluss gelesen werden, ist der Spread innerhalb der Candle ihr Durchschnitt um das eigene High und Low der Candle.

#### Bot auf dem Live-Preis {#paper-live}

Ein [Trading-Bot](/de/modules/robots) (daraus wurden die Paper-Sitzungen) liest seine Signale auf geschlossenen Candles, in seinem Timeframe, und beobachtet seine Level dazwischen auf dem Live-Preis:

- **Stop-Loss, Take-Profit und Limit-Orders** (Einstieg und Ausstieg) lösen beim ersten Live-Preis aus, der sie erreicht, ohne auf den Schluss der Candle zu warten. Der **Trailing-Stop** bewegt sich weiterhin bei jedem Schluss, und der Live-Preis löst ihn auf dem dann gesetzten Level aus.
- Der Fill wird auf dem Live-Bid/Ask bepreist, wenn die Strategie Bid/Ask nutzt, sonst auf dem Live-Preis: Spread und Slippage der Strategie werden nicht hinzugerechnet, da die Kosten die des Brokers sind. Er wird **sofort gemeldet**, und der nächste Lauf wiederholt ihn auf seiner Candle, wie er geschah, ohne zweiten Alarm.
- Ein Anbieter ohne Live-Preis für das Instrument wird im Bot-Assistenten und in den Einstellungen des Bots benannt: Dort werden Stops, Ziele und Limits bei Candle-Schluss geprüft. Stoppt der Live-Feed oder ist die App offline, übernimmt wieder die Candle, und das Log des Bots sagt das.
- Ein Einstieg wird **beim Schluss gemeldet, der sein Signal gibt**. Eine Market-Order wird zum Preis dieses Schlusses angekündigt, mit ihrer Größe (auf dem zu diesem Schluss bewerteten Eigenkapital genommen) und ihrem **Betrag** an Geld für einen Broker, der eine Notional-Order in Bruchteilseinheiten nimmt, und füllt dann zur nächsten Eröffnung: beim ersten Live-Preis, wenn der Anbieter einen streamt (ihr Stop und Ziel werden dann ab diesem Fill live beobachtet), sonst zur Eröffnung dieser Candle, sobald sie geschlossen hat. Der Preis wird ohne zweiten Alarm aktualisiert. Eine Limit-Order wird beim Platzieren angekündigt (*Triggering limit order*), und ihr Fill wird gemeldet, wenn er geschieht.
- Ein live gefüllter Limit-Einstieg erhält seinen Stop und sein Ziel vom nächsten Lauf; bis dahin ist diese Position bei Candle-Schluss geschützt.

Ein Bot läuft auf derselben Engine wie der Backtest, mit den Signalen, dem Stop, dem Ziel und den Ausführungsoptionen der Strategie, aber nicht mit ihren Kosten, ihrem Handelsfenster, ihrem Kapital oder ihrem Instrument (siehe [Als Bot starten](#run-as-robot)). Bei aktivem *Fehlende Candles des niedrigeren Timeframes herunterladen* oder Bid/Ask holt ein Lauf, was die gerade geschlossene Candle braucht, und wartet einen Moment, bis der Anbieter sie veröffentlicht. Das Dashboard des Bots listet die Orders, die er ausstehend hat.

### Strategien und eigene Indikatoren {#strategies-and-custom-indicators}

- **Benannte Strategien**: vollständige Strategiekonfigurationen speichern, suchen, duplizieren und bearbeiten. Das Fenster **Strategien** sucht sie nach Name oder Tag, filtert nach Tag und sortiert neueste oder älteste zuerst; jede Zeile hat *Öffnen*, *Automatisieren* (siehe [Als Bot starten](#run-as-robot)), Duplizieren und Löschen. Das Speichern fragt nach Name und Tags und bietet über einer gespeicherten Strategie *Als neue speichern* oder *Überschreiben*.
- **Strategie-Versionen** (optional): Ist die Versionierung unter [Einstellungen → Versionen](/de/config/settings#versioning) an, kann eine gespeicherte Strategie über das Verlaufsmenü in der Kopfzeile versioniert werden. Speichere eine Version (datiert, mit optionaler Notiz), sieh nach, was jeder Schritt sagte, stelle sie wieder her (der wiederhergestellte Zustand wird als eine neue Version gespeichert, mit dem Datum der wiederhergestellten Version vermerkt, und behält seinen Namen) oder lösche sie. Der Verlauf öffnet sich in einem Fenster mit einer Suche über Notizen und Daten; die Version, die der aktuellen Strategie entspricht, ist markiert. Notizen sind auf 500 Zeichen begrenzt. Nicht gespeicherte Änderungen werden gespeichert, bevor die Version erstellt wird. Beim Ausschalten der Versionierung für eine Strategie wirst du gefragt, ob ihre Versionen behalten oder gelöscht werden sollen. Das Löschen einer Strategie mit Versionen fragt, ob sie behalten werden sollen; behaltene können sie unter **Gelöschte Strategien** in der Kopfzeile des Fensters **Strategien** wiederherstellen. Agenten mit Schreibzugriff auf Backtest können dasselbe über [MCP](/de/config/ai-agents), mit einer Version nach jedem Update wie bei einem Commit.
- **Eigene Indikatoren**: baue deine eigenen aus benannten Schritten, ohne Code. Jeder Schritt wendet entweder einen eingebauten Indikator auf eine **Quelle** an (ein Preisfeld oder die Ausgabe eines früheren Schritts) oder berechnet eine **Formel**, die frühere Schritte beim Namen nennt (`@volume / @vol_avg`, mit `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). So kannst du Indikatoren verketten: eine Hull MA eines RSI, ein MACD eines RSI, ein geglättetes Volumenverhältnis und so weiter. Indikatoren, die ganze Candles lesen (ATR, Stochastic, ADX, VWAP…), gelten nur für den Preis, nicht für einen abgeleiteten Schritt. Die hervorgehobenen Schritte sind die Ausgabe. Eigene Indikatoren werden im Regel-Editor neben den eingebauten zu Operanden, und die Bibliothek wird **mit dem Chart geteilt**, der dieselbe Definition zeichnet ([Eigene Indikatoren im Chart](/de/modules/charts#custom-indicators-on-the-chart)).
- **Durchsuchbare Indikatorauswahl**: Wähle Indikatoren aus einer gruppierten Liste mit Tipp-zum-Filtern (im Regel-Editor und im Builder für eigene Indikatoren), statt ein langes Dropdown zu scrollen.

### Datumsfenster und Parameter-Sweeps (API)

**Datumsfenster.** Der *Backtest-Zeitraum* (*Start*, *Ende*) im Schritt **Daten** beschränkt die simulierte Spanne jedes gewählten Datensatzes, jeweils auf die Candles beschnitten, die er enthält; leer gelassen, nutzt der Lauf alle Daten. Das brauchen Walk-Forward-Validierung und Regime-Slicing: 2019 bis 2021 ausführen, dann 2022 bis 2024, und vergleichen. Über die API ist dasselbe Fenster `from` / `to` bei einem Lauf (und bei der Ausrichtungsvorschau), `to` schließt den ganzen Tag ein.

**Parameter-Sweeps** leben in der API statt im Formular. Sie existieren für den [Assistenten](/de/modules/agent) und für alle, die die App über [MCP](/de/config/ai-agents) steuern:

- **`POST /api/backtest/sweep`**: ein Parameter-Raster serverseitig ausführen und **jeden Trial zurückbekommen**, zusammen mit der Trial-Anzahl. Raster-Pfade reichen in Arrays (`long.entry.conditions.0.left.period`), Indikatorperioden sind also sweepbar; auf 4 Achsen und 64 Trials begrenzt.

Ein Sweep liefert außerdem einen **Deflated Sharpe**: den Sharpe, den der Beste von N *wertlosen* Strategien erwartungsgemäß erreichen würde, angesichts dessen, wie stark diese konkreten Trials variierten. Vergleiche den Gewinner mit dieser Latte, nicht mit null: Bei echten Tagesbars heißt der Beste von acht Moving-Average-Crossovers mit 0,59 gegenüber einer Selektionslatte von 0,70 *kein Beleg für einen Edge*, was das Maximum allein verborgen hätte.

Er liefert auch die **Wahrscheinlichkeit des Backtest-Overfittings** (PBO) des Rasters: Die Equity-Kurven der Trials werden in 16 Blöcke geschnitten, jede Hälfte wird einmal als In-Sample- und einmal als Out-of-Sample-Menge genutzt, und PBO ist der Anteil der Splits, in denen der In-Sample-Gewinner Out-of-Sample in der unteren Hälfte landet. Der Quant-Tab [Vergleichen](#quant) berechnet dieselbe Zahl auf gespeicherten Läufen.

### Optimizer

Nimm einen fertigen Lauf und **variiere seine Parameter**: Indikatorlängen und Schwellen pro Seite, Stops (Trailing-Stop eingeschlossen), Sizing, Kosten, Portfolio-Limits, Grid-Einstellungen und welche Wochentage ausgeschlossen werden (jede Teilmenge wird probiert). Jeder Parameter bekommt ein von / bis / Schritt, und die Kopfzeile zählt die Varianten, während du sie weitest, gedeckelt, damit ein Raster endlich bleibt.

- **Vor dem Start** schätzt er die Kosten aus dem, was frühere Läufe auf deiner Maschine gemessen haben: Millisekunden pro Variante, Worker, Gesamtzeit. Du kannst jederzeit stoppen und behalten, was berechnet wurde.
- **Ranking** nach der gewählten Kennzahl (Sharpe, Sortino, Rendite, Netto-P&L, Profit Factor, Trefferquote, Expectancy, Ø Trade, max. Drawdown, Trades); jede Spalte sortiert danach neu. Mit einem Out-of-Sample-Split ist jede gerankte Zahl die **In-Sample**-Zahl, und die Out-of-Sample-Rendite wird gezeigt, aber nie gerankt: Ein darauf gewählter Gewinner hätte sie gesehen.
- **Analyse** zeigt die Streuung der gewählten Kennzahl über jede Variante: schlechteste, durchschnittliche, beste und wie viele positiv ausfielen. Eine einzelne gute Zahl bedeutet wenig, wenn ihre Nachbarn schrecklich sind. Pro Parameter zeigt sie, was jeder seiner Werte im Schnitt erreichte und sein Bestes: Ein Parameter, dessen Balken alle gleich hoch sind, spielte keine Rolle.
- **3D-Wolke** zeichnet einen Punkt pro Variante auf drei Achsen deiner Wahl (eine Kennzahl oder ein variierter Parameter), gefärbt nach profitabel, verlustbringend oder flach. Ziehe zum Drehen, nutze das Mausrad zum Zoomen, grenze jede Achse mit ihrem Schieberegler ein und klicke auf einen Punkt, um diese Variante zu öffnen.
- **Multiple-Testing-Abschlag**: gemessen an den Candles pro Jahr, die die Daten tatsächlich haben (ein 24/7-Markt hat etwa fünfmal mehr Stunden-Candles als eine Aktie), wird der beste Sharpe der **Selektionslatte** gegenübergestellt, dem Sharpe, den der Beste von so vielen *wertlosen* Strategien erwartungsgemäß erreichen würde. Unter der Latte genügt das Probieren so vieler Varianten, um den Gewinner zu erklären.
- Klicke eine Variante an, um ihren **vollständigen Backtest** zu lesen, aus ihren eigenen Einstellungen wiederholt. Nichts wird gespeichert, bis du sie im Verlauf **behältst**.

### Out-of-Sample-Split

Teile die Daten in einen **In-Sample**-Kopf und einen **Out-of-Sample**-Schwanz; die Strategie läuft auf beiden, und die beiden Statistikblöcke (Rendite, Profit Factor, Trefferquote, max. Drawdown, Trades) werden nebeneinander gezeigt. Eine große Lücke zwischen den Spalten ist ein Zeichen für Overfitting.

### Als Bot starten {#run-as-robot}

*Ein fertiger Lauf, der vorwärts weiterläuft.* **Als Bot starten** bei einem Ergebnis oder **Automatisieren** bei einer gespeicherten Strategie im Fenster **Strategien** öffnet den Assistenten der [Trading-Bots](/de/modules/robots), wo Instrumente, Konto, Kapital, Schutzregeln, Zeitplan und Benachrichtigungen eingestellt werden. Die Paper-Sitzungen leben jetzt dort, mit ihren Daten, Freigaben und Kanälen; ein alter Paper-Link öffnet die Seite des Bots.

Ein Bot führt die gewöhnliche Backtest-Engine aus, zu seinen eigenen Bedingungen:

- **Nur die Signale sind eingefroren.** Einstiege, Ausstiege, Stop und Ziel der Strategie bleiben, wie sie liefen; das spätere Bearbeiten der Strategie ändert am Bot nichts, bis du ihn aktualisierst. Das Geld gehört dem Bot: seine Zuteilung, sein Anteil an einer Position, sein Hebel und seine Einstiege pro Position (einer auf einem Broker-Konto). Seine Ausschlüsse ersetzen das Handelsfenster der Strategie. Gebühren, Spread, Slippage und Funding bleiben dem Broker überlassen, und Tickgröße, Punktwert und Größenschritt kommen vom Handelsplatz.
- **Seine eigenen Instrumente.** Der Schritt *Instrumente* des Assistenten wählt, was der Bot handelt, jedes mit seiner Datenquelle, die sich später ändern lässt.
- **Er startet jetzt, nicht in der Vergangenheit.** Ein Signal-Bot handelt nur auf der letzten geschlossenen Candle: Was das Fenster davor zeigt, wird nie erfasst oder gemeldet, und die Positionen, die er eingeht, werden so fortgeführt, wie sie gefüllt wurden. Ein Grid- oder DCA-Bot füllt sein Buch einmal aus dem Fenster, in einem einzigen Ereignis zusammengefasst.
- **Nach der Uhr der Strategie.** Der Bot läuft bei jedem Schluss des Timeframes seiner Strategie und entscheidet auf der gerade geschlossenen Candle. Er **lädt die Candle herunter, auf die er wartet**, sobald sie geschlossen hat; ein Lauf, der keine neue Candle findet, kostet nichts. Der im Assistenten gesetzte Zeitplan plant einen **Statusbericht**, nicht die Läufe.
- **Erster Lauf beim Anlegen.** Der Bot läuft sofort, in einem Fenster, das seinem Historien-Download folgt (*Im Hintergrund ausführen* schließt es). Auf einem Broker-Konto bietet dasselbe Fenster dann an, ihn *scharf zu schalten*.
- **Ausschlüsse**: ganze Tage, Stundenbereiche und Datumsbereiche in der Zeitzone des Bots, in denen er nichts eröffnet und seine Ausstiege weiter verwaltet. Mit *Markt verlassen* storniert er außerdem seine Orders und schließt seine Positionen, wenn ein Zeitraum beginnt.
- Seine Stops, Ziele und Limits werden zwischen den Schlüssen [auf dem Live-Preis](#paper-live) beobachtet.

### Ergebnisse

- Kennzahlen: Rendite (gegenüber **Buy & Hold**), Netto-PnL und Gebühren, Trefferquote, Profit Factor, Expectancy, max. Drawdown, Sharpe/Sortino. Bei einem Portfolio ist Buy & Hold ein gleichgewichteter Korb seiner Assets.
- **Warnungen** über den Ergebnissen sagen, was die Zahlen verbergen: kein Trade eröffnet (mit dem, was zu prüfen ist), weniger als 30 Trades, Trades, die etwa eine Bar dauern, ein Lauf ohne Kosten, ein Out-of-Sample-Schwanz ohne Trade.
- **Lücken in den Daten.** Kein Trade wird über eine Strecke fehlender Candles getragen: Ein davon unterbrochener Trade wird aus den Ergebnissen weggelassen, gezählt und gelistet (*Ausgeschlossene Trades anzeigen*). Jede Lücke sagt, ob sie noch nicht heruntergeladen ist, gerade heruntergeladen wird oder beim Anbieter keine Daten hat, und *Fehlende Daten herunterladen* reiht die Downloads direkt aus dem Ergebnis ein.
- **Equity-Kurve** über dem Preis mit Einstiegs-/Ausstiegsmarkierungen.
- Eine vollständige **Performance-Zusammenfassung** (Bruttogewinn/-verlust, Payoff Ratio, größter Gewinn/Verlust, max. aufeinanderfolgende Gewinne/Verluste, durchschnittliche Bars im Trade…) und die vollständige **Trade-Liste** mit **MAE/MFE** pro Trade (schlechtester offener Verlust / bester offener Gewinn im Trade), filterbar, und Ausstiegsgründen (Signal verblasst, Ausstiegssignal, Stop-Loss, Trailing-Stop, Take-Profit, umgekehrt, Raster-Reset, Fenster geschlossen, Datenende).
- **Insights** auf einem gespeicherten Lauf liest seine Trades auf Muster, nach denen es sich zu handeln lohnt, siehe [Insights](/de/modules/journal#insights).
- **Verlauf** behält jeden Lauf von selbst, die letzten 300; ein Lauf, den du markierst oder mit *Ergebnisse speichern* benennst, wird nie entfernt. Das Fenster **Verlauf** sucht nach Symbol oder Name, zeigt *Alle* oder *Markiert* und bietet pro Lauf *Einstellungen laden*, *Bericht*, Markieren und Löschen, dazu *Verlauf leeren*. Das Menü **Berichte** eines fertigen Laufs exportiert ihn vollständig, pro Seite und pro Asset: ein **PDF** mit jedem Chart (*Drucken / PDF* öffnet die Berichtsseite, die dein Browser druckt) oder **Markdown** nur mit den Zahlen (*.md herunterladen*). Keines trägt die Trade-Liste; die Datei wird nach der Strategie und dem Zeitpunkt des Exports benannt.

## Quant Tools {#quant}

Analysen auf deinen Datensätzen, deinen gespeicherten Backtests und, bei Derivaten, direkt von einem Anbieter. Die Tabs kommen in sechs Gruppen.

Welche Tabs was brauchen:

- **Asset** und **Multi-Asset** lesen gespeicherte [Historical Data](#histdata)-Datensätze. **Live-Symbol suchen** in der Auswahl speichert einen sofort, wie im [Backtest](#backtest).
- **Strategie** liest gespeicherte [Backtest](#backtest)-Läufe.
- **Sizing** und **Rechner** nehmen Zahlen, die du tippst (Vol Targeting liest zusätzlich einen Datensatz).
- **Derivate** liest einen Interactive-Brokers- oder Massive-[Konnektor](/de/config/connectors), der Quant gewährt ist.

### Asset

Ein Datensatz und ein Zeitfenster, von jedem Tab der Gruppe geteilt.

- **Risiko**: annualisierte historische Volatilität, max. Drawdown, **Value at Risk** und **Conditional VaR** bei deinem Konfidenzniveau. Der Tail jenseits des VaR wird auf drei Arten geschätzt (Normal, Cornish-Fisher, ein Generalized-Pareto-Fit der schlechtesten Verluste). Eine Tabelle listet die schlimmsten Drawdowns mit Tiefe, Daten und den Bars, die bis zum Tief und bis zur Erholung brauchten, denn eine einzelne Max-Drawdown-Zahl verbirgt, wie lange das Loch zum Füllen brauchte.
- **Statistik**: was für eine Art Serie das ist.
  - Verteilung gegenüber einer Normalverteilung mit gleichem Mittelwert und gleicher Volatilität: Schiefe, Excess-Kurtosis, ein QQ-Plot.
  - Serielle Abhängigkeit: Autokorrelation der Renditen und der absoluten Renditen, mit Ljung-Box-p-Werten. Renditen zeigen selten eine, absolute Renditen meist: Das ist Volatilitäts-Clustering.
  - Trend oder Mean Reversion: Hurst (R/S und DFA), Varianzverhältnisse nach Horizont und die Preis-Halbwertszeit.
  - Stationarität: ADF und KPSS, zusammen gelesen.
  - Ob sich die Sharpe Ratio vom Zufall unterscheiden lässt: t-Statistik, Probabilistic Sharpe, minimale Track-Record-Länge.
- **Volatilität**:
  - Fünf Schätzer auf denselben Bars. Close-to-Close nutzt nur die Schlusskurse; Parkinson, Garman-Klass, Rogers-Satchell und Yang-Zhang lesen auch die Spanne der Bar.
  - Ihre gleitenden Verläufe.
  - Ein **Volatilitätskegel**, der sagt, ob der heutige Wert für seinen Horizont hoch oder niedrig ist.
  - Eine **GARCH(1,1)**-Prognose mit ihrer Persistenz und der Halbwertszeit von Schocks.
- **Regime**:
  - Ein Gaußsches Hidden-Markov-Modell teilt die Renditen in 2 bis 4 Zustände, den ruhigsten zuerst, und schattiert den Preis-Chart nach dem wahrscheinlichsten Zustand.
  - Rendite, Volatilität, verbrachte Zeit und typische Verweildauer jedes Zustands.
  - Die Übergangswahrscheinlichkeiten und in welchem Zustand der Markt jetzt am wahrscheinlichsten ist.
- **Ereignisse**: wähle eine Bedingung (Gap, großer Schluss, SMA- oder RSI-Kreuzung, neues N-Bar-Hoch oder -Tief, Serie, Volumenspitze) und sieh, was der Markt danach tat.
  - Forward-Renditen bei mehreren Horizonten gegenüber der unbedingten Basislinie über dieselben Bars, mit einem p-Wert pro Horizont.
  - Der durchschnittliche Verlauf rund um das Ereignis.
- **Saisonalität**:
  - Eine Heatmap Monat × Wochentag für mittlere Rendite, Volatilität, Bar-Spanne oder Volumen, plus Streifen nach Monat, Wochentag und (nur Intraday) Stunde.
  - Jede Zelle zeigt ihre Stichprobenzahl und Trefferquote. Die Stundenuhr ist **UTC**.

### Multi-Asset

Zwei oder mehr Datensätze mit demselben Timeframe.

- **Portfolio**: Korrelationsmatrix, **Efficient Frontier** (eine Wolke zufälliger Allokationen; klicke den Max-Sharpe- oder Min-Volatilitäts-Punkt, um seine Gewichte zu lesen) und **Risk Parity**.
- **Paare**:
  - Kointegration (Engle-Granger und Johansen in beide Richtungen) und der Spread mit Hedge-Ratio, Z-Score und Halbwertszeit.
  - Gleitende Korrelation und Beta.
  - Lead-Lag-Korrelation und Granger-Kausalität, um zu sehen, ob eine Serie zuerst zieht.
- **Basket**:
  - **PCA**: wie viele unabhängige Wetten der Basket wirklich hält.
  - Ein Korrelations-**Dendrogramm**: wer sich gemeinsam bewegt.
  - Eine **Hierarchical-Risk-Parity**-Allokation.
  - Eine Relative-Stärke-Tabelle über 1, 3, 6 und 12 Monate.
  - Ein Stresstest, der eine Gewichtung durch jede vergangene Krise hält, die die Daten abdecken (2008, 2020, 2022 und andere).
- **Regression**:
  - Die Renditen eines Assets auf einen oder mehrere Faktor-Datensätze (einen Index, Anleihen, Gold, einen Sektor).
  - Alpha mit seiner t-Statistik, Beta jedes Faktors, R², Tracking Error und Information Ratio.
  - Up-/Down-Capture und ein gleitendes Beta.

Asset-Klassen zu mischen ist in Ordnung, auch verschiedene Anbieter: Bars werden nach der **Periode** zugeordnet, zu der sie gehören, nicht nach dem Zeitstempel, den der Anbieter ihnen gab. Eine tägliche Krypto-Candle öffnet um 00:00 UTC und eine US-Aktien-Candle zum Beginn der New Yorker Sitzung, und beide sind derselbe Tag. Zwei Dinge folgen daraus, und das Panel sagt, welches galt:

- Ein Basket, der einen 24/7-Markt mit einem mit Börsenzeiten mischt, wird **wöchentlich** gemessen. Täglich ausgerichtet würde die Wochenendbewegung des durchgehenden Assets auf dieselbe Zeile wie der Montag des anderen fallen und unterschätzen, wie stark sie sich wirklich gemeinsam bewegen.
- Die Annualisierung wird **an der Uhr gezählt**, nicht angenommen: Dieselben Tages-Datensätze sind 252 Perioden im Jahr an einer Börse und 365 in einem 24/7-Markt.

Intraday-Datensätze sind die Ausnahme: 4h-Bars, die an einer Handelssitzung verankert sind, und 4h-Bars, die an der Uhr verankert sind, liegen 90 Minuten auseinander, daher wird ein Intraday-Basket mit gemischten Anbietern abgelehnt, statt angenähert. Nutze Tages-Datensätze oder einen Anbieter für den ganzen Basket.

### Strategie

Gespeicherte Backtest-Läufe. Jeder Lauf wird auf dem Server wiederholt, um seine exakten Trades neu zu erzeugen.

- **Monte Carlo**: Trades eines Laufs tausendfach neu ziehen (einzeln oder in Blöcken, um Serien beisammen zu halten).
  - **Perzentilbänder** auf dem Equity-Pfad, dem Endkapital und dem max. Drawdown.
  - Die Wahrscheinlichkeit, mit Verlust zu enden.
  - Ein **Ruinrisiko**: der Anteil der Pfade, deren Eigenkapital je auf eine von dir gesetzte Schwelle fiel.
  - Die echte Equity-Kurve obendrauf gezeichnet.
- **Trades**: was die Trades pro Risikoeinheit wert sind.
  - Expectancy in Währung und in **R**, die R-Multiple-Verteilung und **SQN** (auf höchstens 100 Trades, mit Van Tharps Einstufung).
  - Das **MAE/MFE**-Streudiagramm: wie viel Hitze die Gewinner abbekamen, wie weit die Verlierer zuerst liefen.
  - 1R ist der Stop, wenn der Lauf einen prozentualen Stop hat, sonst der durchschnittliche Verlust, und die Seite sagt welcher. Grid- und DCA-Läufe erfassen kein MAE/MFE, das Streudiagramm entfällt dafür also.
- **Vergleichen**: 2 bis 20 Läufe auf ihren gemeinsamen Daten.
  - Rebasierte Equity-Kurven, eine Tabelle mit Rendite, Volatilität, Sharpe und Drawdown, und die Korrelation ihrer Renditen.
  - Der **Deflated Sharpe** des besten Laufs, wobei die anderen als die Trials zählen, aus denen er gewählt wurde.
  - Die **Wahrscheinlichkeit des Backtest-Overfittings** (PBO, per kombinatorisch symmetrischer Kreuzvalidierung über 8 bis 16 Blöcke). Ein PBO über 50 % heißt, dass der In-Sample-Gewinner Out-of-Sample meist in der unteren Hälfte landet.

### Sizing

- **Positionsgröße**: aus deinem Stack, Einstieg, Stop und Risiko (Prozent oder fest) die **Größe, das Notional, die Margin, das Exposure und das Reward:Risk**. Sie kann **Stops vorschlagen** aus einem Datensatz (Volatilität, ATR, Swing) und den Einstieg aus dem letzten Schluss füllen.
- **Kelly**: der Kelly-Bruchteil aus Trefferquote und Payoff, mit halbem und Viertel-Kelly. Volles Kelly maximiert das langfristige Wachstum, schwankt aber stark; die meisten Trader dimensionieren mit halbem oder Viertel-Kelly.
- **Vol Targeting**:
  - Halte Ziel-Volatilität ÷ geschätzte Volatilität des Assets, wobei die Schätzung gleitend oder EWMA ist, auf einen maximalen Hebel gedeckelt.
  - Jede Bar wird auf der Schätzung dimensioniert, die vor ihr bekannt war, es gibt also keinen Look-ahead.
  - Zeigt das Gewicht und die jetzt zu haltenden Einheiten für dein Eigenkapital, und den skalierten Verlauf gegenüber dem flachen Halten des Assets.
- **Ruinrisiko**: die Chance, dass eine Trefferquote, ein Payoff und ein Risiko pro Trade einen gegebenen Drawdown erreichen, bei festem Betrag oder festem Bruchteil, der pro Trade riskiert wird. Drei Antworten:
  - Die geschlossenen Formen: Vince, für einen festen Betrag; die Cramér-Lundberg-Schranke, für beide Sizing-Arten.
  - Eine Simulation über die von dir gesetzte Zahl an Trades, mit ihrem Standardfehler und der Kurve der Ruin-Wahrscheinlichkeit nach Trade-Anzahl.

### Rechner

- **Optionen**: Black-Scholes-Merton-Preis und Greeks (Vega und Rho pro Punkt, Theta pro Tag), ein Binomialbaum für amerikanische Ausübung mit der Prämie für vorzeitige Ausübung, und die **implizite Volatilität** eines notierten Preises.
- **Futures-Basis**: aus einem Spot- und einem Futures-Preis die Basis, das daraus folgende Carry pro Jahr, den impliziten Repo, den fairen Wert bei deinem Zins und deiner Rendite und die Roll-Rendite zum nächsten Kontrakt.
- **Zinseszins**:
  - Wohin ein Kapital und eine Rendite pro Periode führen, mit Einzahlungen.
  - Die nötige Rendite, um ein Ziel zu erreichen, und wie viele Perioden es dauert.
  - Der Gewinn, den es braucht, um aus einem Drawdown zurückzuklettern.
- **Sharpe-Test**: für einen Sharpe, der ohne seine Daten genannt wird.
  - Lässt er sich von null oder von einem Benchmark unterscheiden?
  - Wie lange einen Track Record braucht er?
  - Was bleibt davon, wenn man die Zahl der probierten Strategien einrechnet (Deflated Sharpe, mit Schiefe und Kurtosis)?

### Derivate

Diese lesen den Anbieter direkt statt eines gespeicherten Datensatzes und brauchen daher einen **Interactive-Brokers**- oder **Massive**-Konnektor, der Quant gewährt ist.

Ein Lauf sind Dutzende Anbieteranfragen, vom Anbieter getaktet. Die Seite zeigt die erledigten Anfragen von den geplanten und was gerade geholt wird. Das Geholte wird sechs Stunden aufbewahrt, sodass das Ändern eines Zinses oder einer Roll-Regel neu rechnet, ohne den Anbieter erneut zu fragen.

- **Futures-Kurve**: die Kontrakte mit Fälligkeit eines Produkts (`ES@CME` bei Interactive Brokers, `ES` bei Massive), abgelaufene eingeschlossen.
  - Die **Terminstruktur** der letzten abgeschlossenen Sitzung.
  - Die **Roll-Rendite** zwischen dem Front- und dem nächsten Kontrakt über die Zeit.
  - Eine fortlaufende Serie aus Halten des Fronts und Rollen, per Verhältnis rückwärts bereinigt, sodass sie auf dem heutigen Preis endet, neben der zusammengespleißten, die bei jedem Roll springt.
  - Das Rollen ist eine Kalenderregel: Der Front ist der nächste Kontrakt mit mehr als *N* verbleibenden Tagen.
  - Mit einem Spot-Ticker (zum Beispiel `SPX` als Index) kommen die Basis, das Carry `ln(F/S)` pro Jahr, der implizite Repo und die Fehlbewertung gegenüber dem fairen Wert bei dem von dir eingegebenen Zins und der Rendite hinzu.
  - Massive-Kurven nutzen den Settlement-Preis jeder Sitzung.
- **IV-Fläche**: die Optionskette eines Basiswerts.
  - Einige Verfälle, zwischen der von dir gesetzten Mindest- und Höchsttageszahl verteilt, Out-of-the-Money-Strikes auf jeder Seite, jeder Preis in eine implizite Black-Scholes-Merton-Volatilität verwandelt.
  - Smiles nach Verfall, die **ATM-Terminstruktur**, 25-Delta-**Risk-Reversal** und -**Butterfly** und eine Prüfung, dass die ATM-Gesamtvarianz von einem Verfall zum nächsten nie fällt.
  - Interactive Brokers bepreist jede Option zum letzten Stunden-Mittelpunkt, in derselben Stunde wie der Basiswert genommen, sodass kein Optionsmarktdaten-Abo nötig ist. Massive bepreist jede zum Sitzungsschluss.
  - Die Seite nennt dir die Zahl der Anfragen vor dem Start: Mit einem kostenlosen Massive-Schlüssel (5 pro Minute) braucht eine Kette mehrere Minuten.
- **Implizit vs. realisiert** (nur Interactive Brokers): die 30-Tage-implizite Volatilität des Basiswerts, bis zu zehn Jahre zurück, gegenüber der Close-to-Close-Volatilität vor und nach jedem Tag.
  - Die **Volatilitätsprämie**: IV minus die Volatilität, die folgte.
  - **IV-Rang** und **Perzentil** über einen von dir gewählten Rückblick.
  - Wie gut IV die realisierte Volatilität prognostizierte (eine Regression der folgenden realisierten auf IV).
  - Die Korrelation von IV-Änderungen mit Preisbewegungen.

## Optionen {#options}

*Die Optionskette eines Basiswerts lesen, eine Strategie aufbauen, sehen, was sie einbringen kann und was sie bindet.* Nur zur Analyse: OpenTraderWorld sendet keine Optionsorders und lehnt sie auf jedem Konto ab. Eine offene Optionsposition kann weiterhin über das Broker-Buch geschlossen werden.

### Quellen

Ketten kommen von einem Datenkonnektor, der für Optionen freigegeben ist: **Interactive Brokers**, **Massive** oder **Alpaca**. Ein kostenloser Alpaca-Schlüssel liest den indikativen Feed: Trades sind 15 Minuten verspätet, und Bid und Ask sind modifizierte Kurse, was die Seite anzeigt. Den Market-data-feed des Konnektors bei einem bezahlten Tarif auf `sip` setzen, um OPRA-Kurse zu erhalten. Alpaca hat keine Indexoptionen und führt ETFs unter Aktie.

### Kette

Eine Quelle und einen Basiswert wählen, dann die zu ladenden Verfallstermine und Strikes. Ein Abruf liest höchstens 8 Verfallstermine und 400 Kontrakte. Ein Klick auf einen Kontrakt zeigt Kurs, Wert, Griechen neben denen des Anbieters und Payoff. **Spalten** (das Zahnrad) wählt die Spalten der Kette und ordnet sie. Neben dem Basiswert wirken *Im Chart öffnen*, *Zur Watchlist hinzufügen* und *Herunterladen* (seine Historie, in Historical Data) darauf, ohne die Seite zu verlassen.

Aktien- und ETF-Optionen werden als **amerikanisch** bewertet, mit vorzeitiger Ausübung; Indexoptionen als **europäisch**. Eine leere IV bedeutet nicht fehlende Daten: Der Kurs liegt auf oder unter dem, was die Ausübung jetzt einbringt, daher kann keine Volatilität ihn erklären.

### Dividenden

Die Kette wird mit den **Bardividenden** Ihres Fundamentals-Dividendenanbieters bewertet: zuerst die angekündigten, danach das fortgeschriebene Muster der Aktie, als projiziert markiert. *Mit Bardividenden bewerten* abwählen, um stattdessen eine Rendite einzugeben.

### Builder

Mit einer Handbuch-Vorlage, der Kette oder von Hand beginnen. **Gespeicherte Strategien** bewahrt die Legs unter einem Namen mit Notizen auf: eine wieder laden, duplizieren, löschen oder dem Vergleich hinzufügen (*Vergleichen*), um ihren Payoff über den aktuellen zu zeichnen. Der Payoff zeigt die Position bei Verfall, an einem gewählten Datum und auf dem Weg bis zum Verfall. Legs mit unterschiedlichem Verfall werden beim vorderen Verfall gelesen, die späteren vom Modell bewertet, daher sind ihre Extremwerte Schätzungen.

- **IV-Verschiebung** verschiebt die Volatilität jedes Legs um denselben Betrag.
- **Sticky strike** behält die Volatilität jedes Strikes bei, wenn sich die Kassa bewegt. **Sticky delta** verschiebt sie entlang des Smiles der geladenen Kette.
- **Kaufkraft** ist eine strategiebasierte Reg-T-Schätzung. Ihr Broker kann mehr verlangen, und Portfolio-Margin funktioniert anders.
- **Vorzeitige Zuteilung**: Eine Short-Option amerikanischen Stils kann an jedem Tag zugeteilt werden. Der Builder markiert einen Short Call, dessen Zeitwert unter der nächsten Dividende liegt, einen Short Put, dessen Zeitwert unter den Zinsen auf seinen Strike liegt, und jeden im Geld liegenden Short in seiner letzten Woche. Die Prüfung liest den Preis jedes Legs, keine Warnung heißt also nicht kein Risiko.
- **Gewinnwahrscheinlichkeit** ist eine Modellschätzung, keine echten Chancen. Reale Ergebnisse liegen oft darunter.
- **Provisionen, Gebühren und Slippage sind nicht eingerechnet**: Kein Konnektor veröffentlicht sie.

### Volatilität

Die Panels IV-Fläche und IV-Verlauf der Quant Tools. Sie nutzen Black-Scholes, daher können ihre IVs leicht von denen der Kette abweichen.

## Scanner {#scanner}

Der Scanner beobachtet eine Liste von Instrumenten bei jeder geschlossenen Bar und meldet dir, wenn deine Bedingungen erfüllt sind. Er platziert nie eine Order: Ein Treffer verlinkt auf den Chart. Er setzt Historical Data voraus, liest über die dem Scanner gewährten [Daten-Konnektoren](/de/config/connectors) und benachrichtigt über die [Kanäle](/de/config/settings#notifications), die ihm gewährt sind.

### Elemente und Hives

- Ein **Element** ist ein Instrument auf einem Konnektor in einem Timeframe. Füge Elemente über die Symbolsuche hinzu, oder importiere eine Chart-Liste oder eine Watchlist.
- Ein Watchlist-Symbol wird nur bei exakter Übereinstimmung auf genau einem dem Scanner gewährten Konnektor hinzugefügt. Die übrigen werden mit dem Grund gelistet, zum Hinzufügen über die Suche.
- Ein **Hive** gruppiert Elemente, und ein Element kann in mehreren liegen. Ein Element übernimmt die Farbe seines ersten Hives, außer es hat eine eigene.
- Ein Hive fasst standardmäßig bis zu 200 Elemente (1 bis 2000, einstellbar im Tab Hives). Jedes Element wird einmal pro Bar gelesen, ein großer Hive bedeutet also viele Lesevorgänge.

### Signale

Ein Signal ist eine wiederverwendbare Bedingung, auf eine von vier Arten gebaut:

- **Signal**: Bedingungen auf Preisen und Indikatoren, dieselben, die Backtests und Chart-Alarme nutzen, Pine-Script-Plots aus deiner Bibliothek eingeschlossen. Ein Signal, das ein Skript liest, wird über die letzten 400 geschlossenen Bars bewertet.
- **Ereignis**: Bewegung seit der Eröffnung (der Sitzung oder des Tages in einer Zeitzone), Bewegung über eine Anzahl Bars, neues Hoch, neues Tief, Gap, Volumenspitze, Range-Ausweitung. Eine Schwelle feuert auf der Bar, die sie kreuzt, nicht auf jeder Bar danach. Ein Fenster, das mitten in der Sitzung beginnt, kennt die Eröffnung nicht und bleibt daher stumm.
- **Muster**: Engulfing, Pin Bar, Inside Bar, Outside Bar, Doji, Hammer, Shooting Star, Dreier-Umkehr, Ausbruch, Konsolidierung, höhere Hochs und Tiefs, tiefere Hochs und Tiefs. Die genaue Regel jedes Musters steht daneben.
- **Zeit**: Marktsitzungen, Wochentage, ein Von/Bis-Fenster oder eine exakte Uhrzeit, in einer Zeitzone. Allein ist es ein Zeitplan; mit anderen Signalen schränkt es sie ein. Eine Bar zählt zu der Zeit, zu der sie geschlossen hat.

**Testen** führt ein Signal auf den gespeicherten Bars eines Elements aus und sagt, auf wie vielen es zutraf.

### Alarme

Ein Alarm scannt ein Element oder einen Hive mit einem oder mehreren Signalen, und jedes Signal muss auf derselben geschlossenen Bar zutreffen. Für ein ODER lege zwei Alarme an.

- **Benachrichtigen**: eine Zusammenfassung pro Lauf oder eine Nachricht pro Treffer. Eine **Abkühlzeit** sperrt einen zweiten Treffer auf demselben Element für so viele Minuten.
- **Kanäle**: Keiner gewählt heißt jeder dem Scanner gewährte Kanal. Die In-App-Benachrichtigung kommt immer an.
- **Jetzt ausführen** scannt sofort die letzte geschlossene Bar jedes Elements. Neue Treffer werden aufgezeichnet und an die Kanäle des Alarms gesendet, auch wenn er deaktiviert ist. Die Abkühlzeit gilt, und der geplante Scan wiederholt sie nicht.
- Ein Treffer wird einmal pro Alarm, Element und Bar aufgezeichnet, 90 Tage behalten und unter **Treffer** mit seinen Werten und einem Link zum Chart gelistet.
- Ein Problem (gelöschter Hive, Hive über seiner Grenze, ein Element, das nicht gelesen werden kann) wird am Alarm angezeigt und einmal gemeldet, dann noch einmal, wenn es behoben ist.

Der Scan läuft jede Minute. Ein Element wird nur gelesen, wenn seit der zuletzt gesehenen eine neue Bar geschlossen hat: aus seinem gespeicherten Datensatz, wenn der aktuell ist, sonst mit einer kleinen Anfrage über seinen Konnektor.

### Board

Das **Board** enthält benannte Boards, als Tabs gezeigt, und nur das geöffnete lädt. Ein Board ist eine Menge von Ansichten, und eine Ansicht zeigt einen Hive als **Raster**, als **Wabe** oder als kleine **Linien**-Charts (die ersten 48 Elemente).

- **Färben nach**: Änderung der Bar, Änderung seit Eröffnung, Volumen gegenüber seinem Durchschnitt, wie frisch der letzte Treffer ist, oder ob ein Signal leuchtet.
- **Sortieren nach** ordnet die Elemente, und **Nur Treffer** blendet die aus, die nicht getroffen haben.
- **Live** folgt dem Live-Kurs, solange die Seite offen ist, bis zu 100 Elemente pro Board. Darüber hinaus, und für Elemente, deren Konnektor nicht streamen kann, bleiben die Werte auf der letzten geschlossenen Bar, und das Board sagt es.

Im [Demo-Modus](/de/guide/demo) sind Alarme und Einstellungen schreibgeschützt, Live ist aus und Elemente sind auf gespeicherte Datensätze beschränkt.

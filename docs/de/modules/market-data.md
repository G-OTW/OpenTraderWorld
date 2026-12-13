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

Eine benutzerdefinierte HTTP-Quelle geht per Polling live, wie die REST-Anbieter: siehe [Live-Feed per Polling](#polled-live). Ein Skript kann außerdem per Webhook Bars in eine pushen, wie bei einer Push-Quelle unten.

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

Im Chart wird eine Reihe über den Tab **Datenreihen** des Indikatorblatts gezeichnet (siehe [Datenreihen im Chart](#data-series)).

### Ansehen, bevor du herunterlädst

Du musst keinen Job einreihen, um herauszufinden, ob ein Symbol das Speichern lohnt. Der Chart holt ein Fenster über einen Konnektor und **speichert nichts**; sieht das Fenster richtig aus, **speichere** es, und der normale Download-Job wird für genau diesen Bereich eingereiht. Das Speichern über bereits gehaltene Bars konsolidiert statt zu duplizieren, das Auffüllen eines Datensatzes aus dem Chart ist also sicher.

## Charts {#histviz}

Der Chart ist nicht an einen Datensatz gebunden: Er öffnet ein **Instrument**. Suche ein Symbol, wähle einen Timeframe, und die Bars kommen, ob du sie heruntergeladen hast oder nicht: Der Server liefert, was bereits in deinem Katalog liegt, und holt nur die fehlenden Ränder über einen [Konnektor](/de/config/connectors). Es wird nichts geschrieben, solange du es nicht verlangst.

Die Seite ist ein **Arbeitsbereich**: ein Raster aus Charts, eine Instrumentenliste daneben und eine Quick-Backtest-Sitzung darunter. Alles Folgende beschreibt einen einzelnen Chart, sofern nichts anderes dasteht; das Raster selbst steht unter [Arbeitsbereiche](#workspaces).

### Ein Instrument finden

Nichts wird über die Candles geschrieben, das nicht zu ihnen gehört: Das **Symbol oben links in einem Chart ist eine Schaltfläche**, und sie öffnet die Instrumentenauswahl als Modal, ein Suchfeld über jeden Konnektor, den der Chart nutzen darf. Tippe `BTC`, und Binance, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo, EODHD, Alpha Vantage, Alpaca, Massive, Capital.com, OANDA, TradeStation, FOREX.com und Interactive Brokers antworten gemeinsam, jeder Treffer mit dem Konnektor beschriftet, der ihn lieferte. Filtere nach Anlageklasse; hake Quellen im selben Modal an oder ab (das Häkchen **ist** die Freigabe, und der Server lehnt einen Konnektor ab, der diesem Modul nie gewährt wurde).

Bei leerem Feld listet das Panel, was du **zuletzt** gechartet hast, dann was bereits **gespeichert** ist, beides mit einem Klick zu öffnen und kostenlos.

**Futures bei Interactive Brokers.** Eine Futures-Suche listet die **fortlaufende Reihe** jedes Produkts (`MNQ@CME`) vor seinen datierten Monaten. Ein datierter Kontrakt reicht über seinen Roll hinaus auf diese fortlaufende Reihe zurück: Die Bars aus der Zeit, bevor er Frontmonat wurde, stammen aus der fortlaufenden Reihe, um die Preislücke zwischen beiden auf den Kontrakt verschoben, und der Chart markiert, wo sie enden (*Fortlaufend*, mit Datum und Versatz). Das geschieht nur beim Lesen: Nichts Gespeichertes wird verändert.

Die Upload-Schaltfläche (*Datei im Chart öffnen*) chartet eine Datei mit Bars über das [Import](#import)-Formular. Sie wird nur für diese Sitzung gezeichnet, außer *In Historische Daten behalten* ist angehakt, was sie als importierten Datensatz speichert.

Eine Zeile, die du nicht chartern kannst, sagt das anstelle des Charts und nennt den Grund: Der Konnektor wurde nie gewährt, der Anbieter kennt das Symbol nicht, eine Zugangsangabe fehlt oder kein gewährter Konnektor bedient es überhaupt. Jede Meldung trägt die Schaltfläche, die es behebt; die für den Konnektor öffnet die Konnektor-Ansicht über dem Chart, der neu zeichnet, sobald der Konnektor in Ordnung ist.

### Arbeitsbereiche {#workspaces}

Ein Arbeitsbereich ist ein **Raster aus Charts**, von 1x1 bis 3x4. Zeilen und Spalten werden in der Werkzeugleiste gewählt, ein vertikaler Split, ein horizontaler und ein 2x2 sind also dasselbe Bedienelement statt einer Liste benannter Layouts; ziehe an den Teilern, um einem Chart mehr Platz zu geben, oder maximiere einen Chart und kehre zum Raster zurück. Führe so viele Arbeitsbereiche, wie du magst, benenne sie und wechsle über die Auswahl; der zuletzt geöffnete kommt beim Neuladen zurück.

Jeder Chart trägt sein eigenes Instrument, seinen Timeframe, Zeichenstil, seine Indikatoren und Zeichnungen. Ein Chart wird in seiner eigenen Kopfzeile geschlossen, und eine leere Zelle fragt nach einem Instrument. **Anordnen** ordnet das Raster neu: Ziehe einen Chart auf eine andere Zelle, um die beiden zu tauschen, oder klicke einen Chart an, dann einen anderen.

**Fadenkreuz-Sync** legt fest, was jeder Chart des Arbeitsbereichs mitverfolgt: *Aus* (jedes Fadenkreuz bleibt auf seinem eigenen Chart), *Vertikal* (die Zeit unter dem Cursor), *Horizontal* (der Preis) oder *Beide*.

**Uhren.** Die Uhr in der unteren Leiste des Charts fügt **zusätzliche Uhren** in anderen Zeitzonen hinzu (*Zeitzone hinzufügen*), angezeigt neben der eigenen Uhr des Charts. Sie werden mit dem Arbeitsbereich gespeichert.

Ein Workspace wird **auf Anfrage gespeichert**: *Speichern* (<kbd>Ctrl/⌘+S</kbd>), *Als neuen Workspace speichern* und *Auf letzte Speicherung zurücksetzen*, mit einer Rückfrage, bevor du ungespeicherte Änderungen verlässt.

**Link-Gruppen.** Klicke die Link-Schaltfläche eines Charts, um ihm eine Farbe zu geben. Charts mit derselben Farbe teilen **Symbol** und **Fadenkreuz**, und auch die sichtbare Spanne, wenn sie denselben Timeframe haben. Der Timeframe selbst wird bewusst nie geteilt: Drei Panes auf einem Symbol bei 1m, 1h und 1d sind überhaupt der Grund, sie zu verknüpfen.

**Eine Verbindung für alle.** Panes am selben Konto teilen einen einzigen Live-Stream, vier Charts auf einem Alpaca-Schlüssel verbrauchen also einen Verbindungsplatz, nicht vier.

### Die Instrumentenliste {#rail}

Eine Leiste am linken Seitenrand, aus zwei Quellen, die nie vermischt werden:

- **Chart-Listen** gehören der Leiste selbst, gebaut mit der Schaltfläche `+`, die dieselbe Instrumentenauswahl öffnet. Sie halten Chart-Koordinaten, ein Klick chartet sie also ohne Abfrage. **Zuletzt** ist dasselbe ohne Namen.
- **Die Listen des Watchlists-Moduls** halten Quote-Symbole, sie zu chartern ist also eine Abfrage. Kursiert die Liste oder die Zeile über einen Daten-Konnektor, wird nur dieser Konnektor gefragt: Ein über IBKR kursiertes Symbol chartet auf IBKR oder gar nicht.

Klicke eine Zeile an, um sie im aktiven Pane zu chartern, oder ziehe sie auf ein beliebiges Pane. **Eine Watchlist wird von hier aus nie beschrieben**: Das Bearbeiten kopiert sie zuerst in eine Chart-Liste und bearbeitet die Kopie, und eine Chart-Liste in eine echte Watchlist zu verwandeln ist die Schaltfläche *Diese Liste in Watchlists kopieren* und sonst nichts.

### Historie laden

Der Chart öffnet auf den neuesten **1500 Bars**, zeichnet die neuesten 300 zuerst, damit er sofort erscheint, füllt den Rest dahinter auf und setzt eine Schaltfläche an den linken Rand der geladenen Daten. Jeder Klick geht ein Stück weiter zurück. Keine Anbieteranfrage geschieht je ohne eine Geste von dir, und das hält einen kontingentierten Schlüssel berechenbar; der Gang endet, wenn die Historie des Anbieters ausgeht.

Das Dropdown **Timeframe** bietet jede Bargröße, die der Konnektor unterstützt, nicht nur die, die du zufällig heruntergeladen hast, und der Wechsel des Timeframes **behält die Daten, die du gerade ansahst**. Deine **Favoriten** stehen oben in der Auswahl (Rechtsklick auf eine Größe oder <kbd>F</kbd> darüber), und ihr Suchfeld nimmt einen Timeframe so, wie du ihn tippst (`7m`, `2h`, `3D`): Einer, den der Konnektor nicht liefert, wird als eigener Timeframe angeboten.

Am Wochenende, an einem Feiertag oder am Abend vor einer Eröffnung geöffnet, zeigt ein Intraday-Chart die **letzte Sitzung** statt eines leeren Fensters.

**Geladene Bars bleiben im Browser.** Die Rückkehr zu einem Symbol oder einem Timeframe oder das Neuladen der Seite zeichnet sofort neu und fragt nur die Bars ab, die danach kamen. [Einstellungen → Chart-Cache](/de/config/settings#chart-cache) legt fest, wie lange sie behalten werden und ob das Abmelden sie leert.

### Live-Streaming {#live}

Bei einem streamfähigen Konnektor **geht der Chart von selbst live**, sobald die neueste Bar die ist, die gerade entsteht: Die letzte Candle aktualisiert sich an Ort und Stelle, und das Bedienelement zeigt den Verbindungsstatus und die Verzögerung gegenüber der Börse. Dasselbe Bedienelement stoppt und startet den Feed von Hand.

Live wird nach **Instrument** adressiert, nicht nach Datensatz, und **speichert nichts**. Jedes Symbol, das ein Streaming-Anbieter bedient, kann live beobachtet werden, ohne es vorher herunterzuladen, und das ist der Punkt: Du kannst etwas ansehen, bevor du entscheidest, ob es das Behalten lohnt. Speichere das Instrument, während es live ist, und derselbe Feed beginnt, geschlossene Bars auch in den Datensatz aufzuzeichnen.

**Wer was streamt.** Binance (Spot und Futures), Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken und Coinbase streamen jeden Timeframe, den sie herunterladen, auch den täglichen, denn in einem 24/7-Markt ist die Tageskerze der Epochentag. Capital.com streamt ebenfalls jeden Timeframe, aus den Bid- und Ask-Candles, die es getrennt veröffentlicht, in ihrer Mitte gechartet. Alpaca, Massive und Interactive Brokers veröffentlichen **je eine Granularität** (Ein-Minuten-Bars, Ein-Minuten-Aggregate, jeder einzelne Trade), und der Chart faltet daraus deinen Timeframe, täglich und wöchentlich eingeschlossen: Diese Candles beginnen dort, wo die Sitzungsbars des Anbieters beginnen, und werden nach dem Schluss beim Anbieter neu gelesen. Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com und benutzerdefinierte HTTP-Quellen haben keinen Live-Socket und werden stattdessen [gepollt](#polled-live). Bei einem Timeframe, der nicht streamen kann, sagt das Bedienelement, welche es können, statt zu verschwinden. Die Details je Anbieter stehen unter [Live-Streaming](/de/config/connectors#live-streaming).

Ein Chart streamt ein Symbol, egal wie viele Panes: Mehrere Panes auf einem Instrument und mehrere Panes an einem Konto teilen die Verbindung, statt je einen Platz zu nehmen.

Auch auf deiner Seite teilen sich alle Live-Streams eines Browser-Tabs **eine Verbindung** zur App, sodass mehrere Chart-Fenster das Speichern und die Broker-Syncs nicht mehr bremsen. Ein Tab im Hintergrund bleibt live.

**Welches Konto.** Hält ein Anbieter mehr als einen Konnektor, bekommt das Live-Bedienelement eine Kontoauswahl. Zwei Schlüssel sind zwei Berechtigungen und zwei Verbindungsplätze, welcher verbraucht wird, ist also deine Wahl, kein Fallback. Das Umschalten startet den Feed auf dem anderen neu.

#### Live-Feed per Polling {#polled-live}

Ein Anbieter, der nur Downloads liefert, geht trotzdem live: Alle *Poll-Intervall*-Sekunden fragt der Feed des Charts ihn nach seinen letzten Bars und sendet, was sich geändert hat, die entstehende Candle, wenn sie sich bewegt hat, und jede Bar, die seit dem letzten Poll geschlossen hat. Jeder Timeframe, den er herunterlädt, streamt so, täglich und wöchentlich auf demselben sitzungsverankerten Pfad wie die Socket-Anbieter. Das Live-Bedienelement sagt *polled every 15s* statt einer Verzögerung.

- **Poll-Intervall**: die Konnektor-Einstellung *Live poll interval (s)*, standardmäßig 15, mindestens 5, höchstens 3600. Jeder Poll ist eine Anfrage pro Instrument auf dem Bildschirm, wie ein Download getaktet und auf das Anfragelimit des Konnektors angerechnet. Ein verbrauchtes Limit pausiert den Poll, bis es zurückgesetzt wird.
- **Kostenlose Tarife**: Der kostenlose Schlüssel von Alpha Vantage erlaubt 25 Anfragen am Tag, ein paar Minuten Polling. Erhöhe das Intervall oder setze ein Anfragelimit am Konnektor.
- **Fehler**: Ein abgelehnter Schlüssel stoppt den Feed, ein unbekanntes Symbol stoppt diesen Chart, alles andere versucht es mit wachsender Wartezeit erneut.

#### Keine Lücke an der Naht

Das Laden des Fensters, das Öffnen des Sockets und das Warten auf die Veröffentlichung des Anbieters brauchen alle Zeit, und ein Minuten-Bar-Anbieter spricht nur einmal pro Minute. Bis der erste Live-Tick eintrifft, kann der Chart eine oder mehrere Candles zurückliegen, und diese Candles fehlten früher, bis du neu geladen hast.

Der Stream sagt dem Server daher, wo der Chart endet, und der Server sendet, was dazwischen geschlossen hat: aus dem Katalog, wenn das Instrument gespeichert ist, vom Anbieter nur für den Rest, den er nicht beantworten kann, gar nichts, wenn es keine Lücke gibt. Was du beim Livegehen siehst, ist das, was der Markt getan hat, ohne Loch an der Verbindung.

#### Wenn es nicht laufen kann

Ein abgelehnter Schlüssel, ein Tarif ohne Streaming, ein Instrument, für das dein Konto kein Abo hat: Das sind Antworten, keine Fehler. Der Chart nennt, welche es ist, zitiert die eigenen Worte des Anbieters und **stoppt**, statt sich ewig hinter einem Punkt, der nie grün wird, neu zu verbinden.

| Was du siehst | Was es bedeutet | Was zu tun ist |
|---|---|---|
| *Zugangsdaten* / *Tarif* | die Zugangsdaten sind falsch, oder der Tarif hat keinen Live-Feed (ein kostenloser Massive-Schlüssel lädt Historie und wird beim Live-Login abgelehnt) | den Konnektor korrigieren, dann *Erneut versuchen* drücken |
| *Abonnement* | das Konto ist verbunden, aber für den Feed dieses Instruments nicht berechtigt (Alpaca gratis streamt IEX, nicht SIP oder OPRA; IBKR liefert, was du abonnierst) | ein anderes Instrument wählen oder das Abo beim Anbieter hinzufügen |
| *Symbol* | der Anbieter kennt dieses Symbol auf seinem Live-Feed nicht | den Ticker prüfen oder ein anderes Instrument wählen |
| *Platz belegt* | die meisten Anbieter erlauben eine Live-Verbindung pro Konto, und ein anderes Programm hält den Platz | das andere Programm schließen; dieses versucht es von selbst weiter, da es sich von allein löst |
| *Nicht unterstützt* | der Anbieter streamt diesen Timeframe oder diese Asset-Klasse nicht | auf einen der vom Bedienelement gelisteten Timeframes wechseln oder bei heruntergeladenen Daten bleiben |
| *Connector not granted* | dem Chart wurde dieser Konnektor nie gegeben | ihn unter [Daten-Konnektoren](/de/config/connectors) gewähren, über den Link in der Meldung |
| *Market data lines* fast aufgebraucht | Interactive Brokers begrenzt, wie viele Symbole ein Konto gleichzeitig streamt, und der Arbeitsbereich ist nahe an dieser Grenze | ein Pane schließen oder den Live-Feed eines nicht beobachteten stoppen, bevor der nächste Chart ohne Grund verstummt |

Alles andere (ein abgebrochener Socket, ein Anbieter-Schluckauf) wird als *Verbindung* angezeigt und verbindet sich von selbst mit Backoff neu.

### Chart

- **Charttypen**: Candles, hohle Candles, Volumen-Candles, OHLC-Bars, High-Low, Säulen, Linie, Linie mit Markern, Stufenlinie, Fläche, HLC-Fläche, Baseline, **Heikin Ashi** sowie die preisgetriebenen **Renko**, **Range**, **Line Break**, **Kagi** und **Point & Figure**.
- **Timeframes**: jede Bar-Größe, die der Konnektor liefert, plus **eigene** (7m, 10m, 3h…), gebildet aus den Bars des Anbieters. Das Speichern eines eigenen Timeframes speichert die Bars, aus denen er gebildet wird.
- **Indikatoren**: SMA, RSI, MACD und mehr, als Overlays oder separate Panes, jeweils mit konfigurierbarer Quelle, Linien-/Füllfarben und Breite. Jede Serie bekommt **ihre eigene Zeile in der Chart-Kopfzeile**, mit Ausblenden, Einstellungen und Entfernen beim Darüberfahren, und jedes Pane ist über der Zeichnung betitelt, die es hält. Die Kopfzeile **liest am Fadenkreuz**: O H L C, die Veränderung und der Wert jedes Indikators an der Bar unter dem Cursor, mit Rückfall auf die neueste sichtbare Bar, wenn der Cursor weg ist.
- **Bid / Ask**: standardmäßig aus, eingeschaltet in den Chart-Einstellungen (Tab *Skalen*). Auf einem Live-Chart werden bester Bid und Ask des Markts als zwei Linien mit ihrem Preis auf der Achse gezeichnet, wo der Anbieter sie streamt (Krypto-Börsen, Capital.com, Alpaca, Massive, Interactive Brokers).
- **Einstellungen pro Chart** hinter dem Zahnrad jedes Charts, in fünf Tabs (*Symbol*, *Skalen*, *Zeichenfläche*, *Trading*, *Daten*), mit *Auf alle Charts anwenden*: lineare oder logarithmische Skala (die Schalter **A** (Auto-Skala) und **L** (Log) auf der Werteskala, neben einem Knopf zurück zur neuesten Bar), horizontale und vertikale Gitterlinien, **Tagestrenner**, der **vorherige Schluss** als Referenzlinie, Fadenkreuz und seine Wert-Tags pro Serie, Hover-Tooltip (standardmäßig aus), Auf-/Ab-Farben, Preisskala links oder rechts, ein **Last-Price-Tag** an der Preisachse, eingefärbt wie die Candle, die ihn erzeugte, eine **Linie des letzten Kurses**, ein **Countdown bis Kerzenschluss** und **Indikatorwerte auf der Skala**.
- **Tab Trading**: wie das [Broker-Buch](#broker-book) gezeichnet wird. Das *Ergebnis auf der Linie* einer Position (Prozent, Punkte, Ticks oder Betrag); für Positionen und Orders jeweils eine Linie in *Volle Breite* oder *Kurz* oder *Nur Marke auf der Preisskala*, *Richtung anzeigen* und *Menge anzeigen*; die Ein- und Ausstiegsmarkierungen, mit den Farben von *Kaufmarkierung* und *Verkaufsmarkierung*.
- **Die Navigation ist handgesteuert**: Ziehen schwenkt beide Achsen (Zeit seitwärts, Preis auf und ab), das Rad zoomt (pro Gerät kalibriert, ein Maus-Rastpunkt und ein Trackpad-Tick bewegen also gleich viel). Das Wechseln des Charttyps behält den aktuellen Zoom. Die **Zeitraumleiste** unter dem Chart rahmt einen Zeitraum mit einem Klick ein (`1D` bis `All`), auf dem Timeframe, der ihn am besten liest, und zeigt die aktuelle Uhrzeit mit ihrem UTC-Versatz in der Zeitzone des Charts.
- **Volumen** wird unten im Preis-Pane gezeichnet, wie Marktterminals es zeichnen, statt in einem eigenen Pane. Ziehe die Grenze zwischen Indikator-Panes, um ihre Größe zu ändern (Doppelklick setzt zurück), und ordne sie über ihre Kopfzeile um (*Pane nach oben*, *Pane nach unten*). Eine Werkzeugleiste und eine Zeichenleiste dienen allen Charts und wirken auf den Chart im Fokus; der Vollbildmodus blendet auch die obere Leiste der App aus.
- **Chart-Vorlagen** speichern die Studien und das Layout eines Charts unter einem Namen, um sie auf einen oder mehrere Charts anzuwenden.
- **Micro-Cap-Preise** werden `0.0₅4549` geschrieben, wobei der tiefgestellte Index die Nullen zählt, statt einer Skala identischer `0.0000`-Beschriftungen.

### Zwei Instrumente vergleichen

Füge demselben Chart ein weiteres Instrument hinzu, und es wird **rebasiert** gezeichnet, denn zwei Preise in zwei Währungen auf einer Achse sagen nichts. Zwei Lesarten, einen Klick auseinander:

- **prozentuale Veränderung**, beide Serien auf den Fensterbeginn rebasiert, was beantwortet, *welches stärker gestiegen ist*;
- **Verhältnis**, dieses Instrument geteilt durch das andere, auf 100 rebasiert, was die Pair-Trade-Ansicht ist: Die Linie steigt, wenn das gechartete Instrument besser abschneidet.

Vergleichsserien werden **Periode für Periode** am Chart ausgerichtet, sodass zwei Märkte, die denselben Tag unterschiedlich stempeln, trotzdem übereinanderliegen.

### Den Chart speichern

- **Als Bild**: ein PNG des Charts genau so, wie er auf dem Bildschirm steht, Zeichnungen und Overlays eingeschlossen.
- **Als Seite**: eine HTML-Datei, die offline in jedem Browser öffnet und das Bild enthält, wovon es ein Bild *ist* (Instrument, Fenster, Timeframe, Indikatoren, Vergleiche, wer die Bars lieferte) und **die Bars selbst**, eingebettet. Ein in ein Dokument eingefügter Screenshot ist eine Behauptung, die später niemand prüfen kann; diese hier lässt sich erneut lesen. Nichts wird hochgeladen: Die Datei wird in deinem Browser gebaut.

### Eigene Indikatoren im Chart {#custom-indicators-on-the-chart}

Der Indikator-Dialog hat vier Tabs: **Katalog**, **Eigene**, **Pine Script** und **Datenreihe**. **Eigene** enthält dieselbe Node-Graph-Bibliothek, aus der das Modul [Backtest](#strategies-and-custom-indicators) baut, ein Indikator existiert also **einmal**, und beide Module sehen dieselbe Definition. Wähle einen aus der Liste, um ihn zu zeichnen, oder baue hier mit demselben Builder einen neuen; das Speichern schreibt ihn in die gemeinsame Bibliothek zurück.

Anders als ein Katalog-Indikator **wählt ein eigener sein Pane selbst**: im Preis oder in einem eigenen Pane. Diese Wahl triffst du pro Instanz, derselbe Indikator kann also in einem Chart die Candles überlagern und in einem anderen darunter sitzen. Ein 0-100-Indikator als Overlay bekommt eine versteckte zweite Skala, damit er den Preis nicht plattdrücken kann.

Die Definition **reist mit der Instanz**, und das Neuladen aktualisiert sie aus der Bibliothek. Das Löschen eines Indikators oder Skripts aus der Bibliothek entfernt ihn aus jedem Chart, gespeicherten Arbeitsbereich und jeder Vorlage.

**Pine Script.** Füge einen Pine-Script-v5/v6-Indikator in das Indikatorblatt ein, und er wird mit seinen Eingaben, Warnungen und Einstellungen pro Instrument gezeichnet, gespeichert in derselben gemeinsamen Bibliothek. Die meisten öffentlichen Indikatoren laufen, mit ihren Labels, Linien, Boxen, Tabellen, Füllungen und Polylinien. Ein Skript braucht `//@version=5` oder `6` und eine `indicator()`-Deklaration: Ein `strategy()` oder ein `library()` wird abgelehnt. `request.*` (einschließlich `request.security`), `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*` und `strategy.*` werden nicht unterstützt: Ein Plot, der eines davon braucht, ist ein Fehler; alles andere, das eines braucht, wird mit einer Warnung übersprungen, und das Skript läuft trotzdem. `alertcondition()` und `alert()` werden ebenso übersprungen (ein Chart-[Alarm](#alerts) auf einem Plot übernimmt ihre Aufgabe), und `log.*` schreibt nichts. Ein Skript wärmt sich auf 5.000 gespeicherten Bars auf; ein Chart, der nicht live ist, führt es auf dem Server aus und öffnet sich ohne Neuberechnung wieder. In einem [Backtest](#backtest) ist jeder Plot eines Skripts ein Bedingungsoperand, dessen Eingaben der Optimierer variieren kann.

**Spezifikationen von Futures-Kontrakten.** Tick-Größe, Punktwert und Währung eines Futures werden aus der Open-Source-Datenbank für Symboleigenschaften von [QuantConnect Lean](https://github.com/QuantConnect/Lean) (Apache 2.0) übernommen, einmal pro Woche aktualisiert, wann immer die Instrumenteinstellungen sie leer lassen. Der Kontraktmonat wird ignoriert (`ESZ6`, `ES.202612@CME`, `@ES` und `ES=F` sind alle `ES`), eine an mehreren Börsen gelistete Wurzel braucht ihre Börse im Ticker, und ein von dir eingegebener Wert gewinnt immer. Margins werden nicht übernommen: Sie ändern sich täglich, und jeder Broker legt seine eigenen fest.

Die **Quelle** eines Indikators kann auch ein anderer Indikator sein oder eine **Formel** über Preis und Volumen, als Favorit zur Wiederverwendung gespeichert.

Ein eigener Indikator kann auch eine **Datenreihe** lesen: *Datenreihe* im Builder fügt einen Schritt hinzu, der eine Fundamentals-Reihe auf den Bars des Charts hält (jede Bar liest den letzten Wert, der an oder vor ihr platziert wurde), sodass `@close / @cpi` oder ein gleitender Durchschnitt eines Zinses wie jeder andere Schritt funktioniert. Setze **Zwischen Werten** auf *Nur neue Werte*, wenn ein gehaltener Wert das Ergebnis verzerren würde, eine Veränderung oder eine Volatilität: Eine Bar liest die Reihe dann nur dort, wo ein neuer Wert landet. Der Schritt läuft auch in Chart-Alarmen und Scanner-Signalen. Derselbe Schritt läuft in einem [Backtest](#backtest), gleich platziert.

### Datenreihen im Chart {#data-series}

Der Tab **Datenreihen** des Indikatorblatts listet jede in [Fundamentals](/de/modules/fundamentals#macro) gespeicherte Reihe (FRED, die EZB, eine [Wertquelle](#value-series), eine importierte Datei), durchsuchbar nach Titel oder Code. Die Reihe wird als **Stufenlinie** auf eigener Skala gezeichnet: Jeder Wert gilt bis zur nächsten Periode und wird nie interpoliert, egal welchen Timeframe der Chart hat. Standardmäßig sitzt sie in einem eigenen Pane, oder über den Candles.

**Platziert bei** entscheidet, wo ein Wert beginnt: bei seiner **Veröffentlichung** (Standard), wenn die Quelle eine nennt, sonst am Ende seiner Periode, sodass der VPI des Januar erscheint, wenn er im Februar veröffentlicht wurde, oder am 1. Februar ohne Veröffentlichungsdatum, nie am 1. Januar; oder immer am **Periodenbeginn**. Eine `irregular`-Zeile ohne Veröffentlichungsdatum bleibt auf ihrem eigenen Datum. Eine Bar liest einen Wert von der ersten Bar, die an oder nach ihm gestempelt ist, nie früher. Eine neue oder revidierte Beobachtung (ein geplantes Aktualisieren, ein Push) erscheint als eine weitere Stufe, solange der Chart offen ist. Die Reihe wird wie jede andere Studie mit dem Arbeitsbereich gespeichert.

### Zeichenwerkzeuge

Eine Leiste am linken Rand des Charts: **Trendlinie**, **horizontale** und **vertikale** Linie, **horizontaler Strahl**, **paralleler Kanal**, **Rechteck**, **Fibonacci-Retracement** und **-Extension**, **Text**, **Sprechblase**, **Long-** und **Short-Positionsboxen** (Einstieg, Ziel und Stop, mit dem resultierenden R:R) und eine **Messung**, die Preisänderung, Prozent, Anzahl der Bars und verstrichene Zeit meldet.

- Jedes Objekt hat seinen eigenen **Stil** (Farbe, Breite, Strichelung) und wird durch Ziehen seiner Griffe bearbeitet.
- Ein **OHLC-Magnet** rastet einen Griff auf Open, High, Low oder Close der Bar darunter ein, und ein nahe einem bereits im Chart liegenden Objekt abgelegter Griff rastet darauf ein, mit einer Hilfslinie, die sagt, was er erfasst hat.
- **Stilvorlagen**: Gestalte ein Objekt, speichere es unter einem Namen und wende es auf die nächsten an. Eine Vorlage kann zum Standard für jede neue Zeichnung werden.
- **Zwischen Charts kopieren**: <kbd>Strg/⌘+C</kbd> dann <kbd>Strg/⌘+V</kbd> fügt das gewählte Objekt ein, auch in ein anderes Instrument; <kbd>Strg/⌘+D</kbd> dupliziert es an Ort und Stelle, um eine Bar versetzt.
- Zeichnungen sind in **Zeit und Preis** verankert, nicht in Pixeln, sie bleiben also bei jedem Zoom, Schwenk oder Timeframe-Wechsel auf ihren Bars.
- Sie werden **pro Instrument** aufbewahrt, nicht pro Timeframe und nicht pro Pane: Eine auf dem 1h gezeichnete Trendlinie ist dieselbe Linie auf dem 15m, und zwei Panes auf einem Symbol zeigen ein Board.
- **Rückgängig** (die Schaltfläche der Leiste oder <kbd>Strg/⌘+Z</kbd>) nimmt die letzte Zeichnung oder die letzte Quick-Backtest-Order zurück.

#### Die Objektliste

Ab fünf Zeichnungen braucht ein Chart eine Liste, also gibt es eine: jedes Objekt auf diesem Instrument mit dem, was es ist, und dem Preis, an dem es sitzt, und den vier Dingen, die es dann braucht: **ausblenden**, **sperren**, **löschen** und **umordnen**. Die Reihenfolge ist die Malreihenfolge, die entscheidet, was oben liegt. Das Wählen einer Zeile wählt sie im Chart, und die Liste ist dasselbe Array, das der Chart zeichnet, eine Änderung zeigt sich also, bevor der Dialog schließt.

### Alarme {#alerts}

Eine Reihe, die eine andere kreuzt, oder ein festes Level, **vom Server überwacht**. Der Browser kann geschlossen sein, die Maschine etwas anderes tun: Der Alarm feuert trotzdem, in deine Benachrichtigungen und in die [Kanäle](/de/config/settings#notifications), die dem Chart gewährt sind: standardmäßig *Alle*, oder die, die du anhakst (keiner angehakt = nur die Benachrichtigung in der App).

Jede Seite der Bedingung ist das, was eine Backtest-Bedingung liest: ein Preisfeld (open, high, low, close, volume), ein eingebauter Indikator, ein Indikator aus deiner Bibliothek (ein Plot eines Pine-Script-Indikators, mit seinen Eingaben), eine Kennzahl oder ein fester Wert. *SMA 9 kreuzt SMA 21 nach oben*, *close kreuzt EMA 200 nach unten*, *Veränderung über 5 Bars über 3 %* und *relatives Volumen (20) über 2* (das Volumen der Bar gegenüber dem Durchschnitt der 20 Bars davor) sind also alle ein Alarm.

Setze einen über den Alarm-Dialog, über eine bereits gezeichnete horizontale Linie, die ihren Preis übergibt, oder über das `+` auf der Preisskala (*Alarm bei {price}*).

Was der Alarm braucht und du noch nicht eingerichtet hast (ein Benachrichtigungskanal, ein Broker-Konto für einen Trade, eine Handelssitzung), wird direkt eingerichtet, in einem Fenster über dem Dialog, und der Alarm behält, was du schon ausgefüllt hattest.

Die Bedingung ist *kreuzt nach oben*, *kreuzt nach unten*, *kreuzt* (in beide Richtungen), *schließt über* oder *schließt unter*; die letzten beiden feuern bei jeder Bar, die jenseits des Levels schließt, statt nur beim Kreuzen. Ein *Zur Uhrzeit*-Alarm vergleicht nichts: Er feuert einmal, wenn die Uhr die gesetzte Zeit erreicht (sekundengenau), und pausiert sich dann selbst. Setze ihn über das `+` auf der Zeitskala (*Alarm um {time}*).

Vier Regeln sind wissenswert, weil sie Entscheidungen sind und keine Details:

- **Geschlossene Bars im Hintergrund.** Das High einer entstehenden Candle ist noch keine Tatsache, der nächste Tick kann es revidieren. Ein Alarm, der darauf feuerte, würde etwas melden, das nie passiert ist. Wenn der Anbieter das Instrument streamt, kann ein Alarm stattdessen dem Live-Feed folgen, solange die App offen ist (*Live, App offen*) oder vom Server gehalten (*Hintergrund live*); der Server, der geschlossene Bars liest, ist *Hintergrund*. Ein neuer Alarm startet auf dem Live-Feed (*Live, App offen*), wenn der Anbieter das Instrument streamt: Er beobachtet ab dem Moment seiner Erstellung, und so lange irgendein Tab der App offen ist, auch nach einer erneuten Anmeldung. Bei Binance Spot, Binance USDⓈ-M und Alpaca Aktien und Krypto liest ein Live-Preisalarm jeden Trade-Print statt jedes Candle-Updates, und bei Coinbase und Interactive Brokers sind die Candles bereits aus jedem Print gebildet; eine Bedingung auf geschlossene Bars oder ein Skript wartet weiter auf die Candle der Börse.
- **Ein Kreuzen, kein Zustand.** *Kreuzt nach oben* wartet, bis die Reihe die andere beim Steigen **durchquert**, ein Alarm unter dem aktuellen Preis feuert also nicht in dem Moment, in dem du ihn anlegst.
- **Ein Skript wird beim Schluss der Bar ausgewertet**, auch in den Live-Modi, und ein Plot, der über seine Bar hinaus liest, wird abgelehnt: Er würde nachträglich neu zeichnen, und der Alarm meldete ein Kreuzen, das später verschwindet.
- **Die Reihen werden auf dem Timeframe dieses Charts gelesen**, und ein Tagesalarm wird weit seltener neu gelesen als ein Ein-Minuten-Alarm: Ein nicht gespeichertes Instrument kostet pro Prüfung eine kleine Anfrage, und eine Bar, die sich einmal am Tag bewegt, verdient nicht eine pro Minute.

Jeder Alarm feuert **einmal**, jedes Mal, einmal pro Bar-Schluss, einmal pro Cooldown oder einmal pro Marktsitzung, und kann zu einem Datum **ablaufen** (standardmäßig nie). Ein abgelaufener Alarm wird nicht mehr überwacht.

Der Dialog listet die Alarme dieses Charts, und **Alle Alarme** listet jeden nach Instrument, gefiltert nach aktiv, pausiert, ausgelöst, abgelaufen oder fehlerhaft. Jeder lässt sich bearbeiten (Speichern schaltet ihn wieder scharf), pausieren, wieder scharf schalten, löschen oder im Chart öffnen, und *Alle pausieren* stoppt sie auf einmal. Die Liste sagt, wann jeder zuletzt feuerte, was er zuletzt las und, wenn ein Konnektor oder ein Kontingent im Weg steht, warum er überhaupt nicht laufen konnte. Eine Benachrichtigung öffnet den Chart auf ihrem Instrument.

**Scharf geschaltete Alarme sitzen auf den Skalen.** Ein Preislevel wird auf der Preisskala des Instruments in jedem Timeframe markiert, ein *Zur Uhrzeit*-Alarm auf der Zeitskala jedes Charts und ein Indikatorlevel nur im eigenen Timeframe des Alarms (im Pane seiner Studie, wenn es nicht in Preiseinheiten ist). Klicke auf eine Markierung, um ihren Alarm zu öffnen.

#### Handel bei Alarm

Hake *Beim Auslösen dieses Alarms eine Order an ein Broker-Konto senden* an, und der Alarm trägt eine Order, aufgebaut wie das [Order-Ticket](/de/config/trading):

- **Konto**: ein Broker-Konto mit eingeschaltetem Trading, dem Chart gewährt (Papier oder live).
- **Beim Auslösen**: *Einstieg*, mit Seite, Ordertyp und Gültigkeit, oder *Ausstieg*, der die aktiven Orders auf diesem Instrument storniert und seine Position zum Marktpreis schließt.
- **Größe** in *Einheiten*, als *Betrag* in Geld (beim Auslösen durch den Einstiegspreis geteilt) oder als das am Stop-Loss eingesetzte *Risiko* in Geld (braucht einen Stop). Beide werden auf den Größenschritt des Handelsplatzes abgerundet.
- **Preise** sind Abstände, keine Level: ein Limit- oder Stop-Einstieg vom Preis, der den Alarm auslöst, Stop-Loss und Take-Profit vom Einstieg, jeweils als *Betrag*, *% des Preises*, *Ticks* oder *ATR 14*.
- **Bei Ablehnung**: nichts weiter tun, die Orders auf diesem Instrument stornieren, es zusätzlich schließen oder alles stornieren und jede Position schließen.

**Vorschau** zeigt die Order zum Preis des Charts und führt einen Probelauf beim Broker aus, zusammen mit dem, was auf diesem Instrument und Konto bereits scharf geschaltet ist. Erst dann kann sie **scharf geschaltet** werden: mit einem Authenticator-Code, wenn die [Trading-Sperre](/de/config/trading#trading-lock) aktiv ist, und auf einem Konto mit unterzeichnetem Hintergrundhandel (*Hintergrundhandel unterzeichnen*, wenn er es nicht ist). Ein Alarm mit Trade feuert **einmal** und wartet dann darauf, erneut scharf geschaltet zu werden (*Erneut scharf schalten*).

Beim Auslösen geht die Order zuerst raus: Das Feuern wird protokolliert, die Order an den Broker übergeben, dann wird die Benachrichtigung geschrieben und an alle Kanäle gleichzeitig gesendet. Ein hängender Broker hält die Kanäle höchstens 10 Sekunden zurück.

### Broker-Buch {#broker-book}

Synchronisiere ein [Broker-Konto](/de/config/brokers), und der Chart zeichnet, was du tatsächlich hältst: eine Preislinie pro offener Position zu ihrem Durchschnittskurs, eine pro Order im Markt bei ihrem Limit oder Stop. Level landen auf dem Chart, dessen Ticker passt, Satzzeichen ausgenommen, sodass ein Arbeitsbereich mit mehreren Instrumenten sich selbst beschriftet. Nur lesend und nur beim Drücken von *Sync* neu gelesen, außer der Handel ist für das Konto eingeschaltet: Dann werden Orders über ihre Linien verschoben und storniert und Positionen über ihre geschlossen (siehe [Handel aus dem Chart](/de/config/trading)). Eine Position ohne Durchschnittskurs bekommt keine Linie und wird als solche gezählt, statt irgendwo plausibel platziert zu werden.

Unter den Orders im Markt listet der Tab **Orders** des Order-Panels die **heute ausgeführten** Orders (seit deiner lokalen Mitternacht) und für jede offene Position die Order, die sie **eröffnet** hat, gelesen aus den Fills des Brokers. Das datiert auch eine Position, die der Broker ohne Eröffnungszeit meldet, im Tab **Positionen** mit ihren Gebühren. Eine Eröffnung, die älter ist als die Historie, die der Broker liefert, wird als solche benannt, nie geraten.

Bei einem Broker, der mehrere Bücher auf einem Konto handelt (zum Beispiel Spot und Perpetuals), bietet das Order-Ticket an, was das Instrument des Panes nimmt. Die Werkzeugleiste des Charts trägt **Einfrieren** und den **Notschalter** nebeneinander, und beide funktionieren gleich: Ein Klick macht scharf, ein zweiter löst aus. Siehe [Risikolimits und Notschalter](/de/config/trading#risk-limits). Ihre Schaltfläche **Wächter** öffnet die Regeln, die die aus den Charts gesendeten Trades überwachen und handeln, wenn eine erreicht ist, siehe [Wächter für den Chart-Handel](/de/config/trading#guards).

**Einstiegs- und Ausstiegsmarker** (Chart-Einstellungen, Tab *Trading*, standardmäßig aus) zeichnen die Fills des Kontos auf dem Instrument des Charts an ihrem Preis und ihrer Bar, ein Kauf nach oben zeigend und ein Verkauf nach unten, über die letzten 30 Tage (7 bei Interactive Brokers).

### Quick-Backtest

Ein Schmierblatt, um einen Chart von Hand zu handeln: **klicke in den Chart, um eine Position zu eröffnen, klicke erneut, um sie zu schließen**. Drücke stattdessen lange, um Seite und Größe zu wählen, und klicke den Pfeil einer Markierung, um sie umzudrehen. Pyramidisieren, Teilschließungen und Umkehrungen ergeben sich alle aus den Fills, die du platzierst. Die Blitz-Schaltfläche in der Werkzeugleiste des Charts (*Schnell-Backtest*) schaltet ihn ein und aus.

Die Sitzung erstreckt sich über **den ganzen Arbeitsbereich, nicht einen Chart**: Jeder sichtbare Chart postet seine Fills hinein, und die Zahlen sind ihre Summe, so wie ein Buch aus mehreren Instrumenten sich tatsächlich liest. Die Auswahl im Panel benennt den **Ziel-Chart**, auf dem ein Klick einen Trade platziert und den das Größenfeld bearbeitet; er ist das aktive Pane, die Wahl hier und das Klicken dort sind also derselbe Akt.

Der Streifen unter dem Arbeitsbereich ist eingeklappt eine Zeile mit Sitzungszahlen; diese Zeile trägt auch **Rückgängig** (der letzte Fill auf dem Zielchart), **Zurücksetzen** (jeder Trade der Sitzung) und eine Schaltfläche zum Schließen. Aufgeklappt ist er an seiner Oberkante größenveränderbar und hat drei Tabs:

- **Trades**: die Trade-Liste der Sitzung mit Einstieg, Ausstieg, P&L und R (gemessen am schlechtesten offenen Verlust des Trades, da es keinen Stop zum Zitieren gibt).
- **Statistiken**: Trefferquote, Expectancy, Profit Factor, Ergebnisse pro Seite, Serien und eine Verteilung der Renditen.
- **Performance**: die P&L-Kurve der Sitzung, wobei jeder Trade sein Run-up und seinen schlechtesten offenen Verlust trägt, sodass ein Gewinner, der den Tag unter Wasser verbrachte, als solcher gelesen wird.

Die Größe wird in **Einheiten**, **Kontrakten** (mit einem Punktwert multipliziert) oder **Notional** eingegeben und zum Fill-Preis umgerechnet. Diese Fills werden **pro Instrument** mit deinen Kontoeinstellungen gespeichert und folgen dir daher in einen anderen Browser: Es ist ein Schmierblatt zum Lesen eines Charts, nie Journal-Daten, und nichts wird an das [Trading Journal](/de/modules/journal) gepostet.

Die Schaltfläche **Backtest** übergibt dasselbe Instrument an das Modul [Backtest](#backtest) und speichert es vorher, falls es nicht gespeichert war.

### Der Chart merkt sich, wo du aufgehört hast

Charttyp, Indikatoren und Zeichnungen gehören zum **Instrument**, nicht zu einem Datensatz und nicht zu einem Pane: Sie werden kurz nach jeder Änderung serverseitig unter den eigenen Koordinaten des Symbols gespeichert und kommen in jedem Pane, in jedem Arbeitsbereich, aus jedem Browser genauso zurück. Das gilt auch für ein Symbol, das du nur einmal angesehen und nie heruntergeladen hast, und das ist der Punkt: Etwas zu chartern, das du nicht behalten wolltest, heißt nicht mehr, zu verlieren, was du darauf gezeichnet hast.

Die Quick-Backtest-Fills kommen auf dieselbe Weise zurück, pro Instrument, aus jedem Browser.

Der Schalter **Daten automatisch speichern** in den Chart-Einstellungen ist eine eigene Entscheidung, über die Bars statt das Layout: Er speichert ein Instrument beim ersten Chartern, was einen Download einreiht. Er ist standardmäßig aus.

### Wenn Daten fehlen

Ein Fenster, das zu kurz zurückkommt, sagt immer **warum**, in einem Hinweis über dem Chart, und behält die Bars, die ankamen:

| Grund | Was passiert ist |
|---|---|
| **auth** | Die Zugangsdaten des Konnektors fehlen oder wurden abgelehnt. |
| **quota** | Der Konnektor hat sein eigenes [Anfragelimit](/de/config/connectors#request-limits) erreicht. |
| **rate_limit** | Der Anbieter hat die Anfrage gedrosselt. |
| **symbol** | Der Anbieter kennt diesen Ticker nicht. |
| **depth** | Der Anbieter liefert bei diesem Timeframe keine Historie so weit zurück. |
| **empty** | Keine Bars in diesem Fenster. |
| **history_start** | Keine älteren Bars: Die Historie des Anbieters beginnt hier. |
| **provider** | Alles andere, was der Anbieter zurückgab. |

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
- **Eigene Indikatoren**: baue deine eigenen aus benannten Schritten, ohne Code. Jeder Schritt wendet entweder einen eingebauten Indikator auf eine **Quelle** an (ein Preisfeld oder die Ausgabe eines früheren Schritts) oder berechnet eine **Formel**, die frühere Schritte beim Namen nennt (`@volume / @vol_avg`, mit `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). So kannst du Indikatoren verketten: eine Hull MA eines RSI, ein MACD eines RSI, ein geglättetes Volumenverhältnis und so weiter. Indikatoren, die ganze Candles lesen (ATR, Stochastic, ADX, VWAP…), gelten nur für den Preis, nicht für einen abgeleiteten Schritt. Die hervorgehobenen Schritte sind die Ausgabe. Eigene Indikatoren werden im Regel-Editor neben den eingebauten zu Operanden, und die Bibliothek wird **mit dem Chart geteilt**, der dieselbe Definition zeichnet ([Eigene Indikatoren im Chart](#custom-indicators-on-the-chart)).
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
- **Jetzt ausführen** prüft den Alarm auf der letzten geschlossenen Bar jedes Elements. Es zeichnet nichts auf und sendet nichts.
- Ein Treffer wird einmal pro Alarm, Element und Bar aufgezeichnet, 90 Tage behalten und unter **Treffer** mit seinen Werten und einem Link zum Chart gelistet.
- Ein Problem (gelöschter Hive, Hive über seiner Grenze, ein Element, das nicht gelesen werden kann) wird am Alarm angezeigt und einmal gemeldet, dann noch einmal, wenn es behoben ist.

Der Scan läuft jede Minute. Ein Element wird nur gelesen, wenn seit der zuletzt gesehenen eine neue Bar geschlossen hat: aus seinem gespeicherten Datensatz, wenn der aktuell ist, sonst mit einer kleinen Anfrage über seinen Konnektor.

### Board

Das **Board** enthält benannte Boards, als Tabs gezeigt, und nur das geöffnete lädt. Ein Board ist eine Menge von Ansichten, und eine Ansicht zeigt einen Hive als **Raster**, als **Wabe** oder als kleine **Linien**-Charts (die ersten 48 Elemente).

- **Färben nach**: Änderung der Bar, Änderung seit Eröffnung, Volumen gegenüber seinem Durchschnitt, wie frisch der letzte Treffer ist, oder ob ein Signal leuchtet.
- **Sortieren nach** ordnet die Elemente, und **Nur Treffer** blendet die aus, die nicht getroffen haben.
- **Live** folgt dem Live-Kurs, solange die Seite offen ist, bis zu 100 Elemente pro Board. Darüber hinaus, und für Elemente, deren Konnektor nicht streamen kann, bleiben die Werte auf der letzten geschlossenen Bar, und das Board sagt es.

Im [Demo-Modus](/de/guide/demo) sind Alarme und Einstellungen schreibgeschützt, Live ist aus und Elemente sind auf gespeicherte Datensätze beschränkt.

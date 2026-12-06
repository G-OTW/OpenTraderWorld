# Broker-Konten

Ein **Broker-Konto** ist ein schreibgeschützter Schlüssel zu dem Ort, an dem du tatsächlich handelst. Es beantwortet drei Fragen, die niemand von Hand neu eintippen sollte: Was wurde ausgeführt, was halte ich, was liegt im Markt.

Verwalte sie unter **Einstellungen → Broker** oder über die Schaltfläche *Broker*, die jedes Modul, das dein Buch liest, neben seine Kontoauswahl setzt. Beide zeigen dieselbe Ansicht.

::: warning Nur lesend, außer Sie schalten Trading ein
Broker-Konten lesen, und nur das, bis Sie für eines **Trading** einschalten. Die hier verlangten Zugangsdaten sind die nur lesende Art, geben Sie also genau diese an: Wo ein Broker einen reinen Leseschlüssel ausstellen kann, sagt das Formular es. **Interactive Brokers (Gateway)**, jede unten aufgeführte Krypto-Börse und das eigene **Paper trading**-Konto der App nehmen Orders an, jeweils hinter einem eigenen Schalter und, außer bei Paper, einer eigenen Passwortabfrage; die Berechtigungen in der Tabelle gelten für das Lesen, und Trading braucht einen Schlüssel, der Orders aufgeben darf. Alpaca, OANDA, TradeStation, FOREX.com, Capital.com, NinjaTrader und Interactive Brokers (Flex) lesen nur. Siehe [Handel aus dem Chart](/de/config/trading) für die Liste und den Schlüssel jedes Brokers, und [Papierhandel](/de/config/paper-trading).
:::

Nicht zu verwechseln mit [Daten-Konnektoren](/de/config/connectors): Diese lesen **Kurse**, jene lesen **dein Konto**. Zwei verschiedene Zugangsdaten, zwei verschiedene Listen, zwei verschiedene Freigaben, mit Absicht.

## Was du zum Verbinden brauchst

| Broker | Zugangsdaten | Zu erteilende Berechtigung | Liest |
|---|---|---|---|
| **Alpaca** | `api_key`, `api_secret` | Trading-API-Schlüssel der gewählten Umgebung (live *oder* paper, es sind getrennte Schlüssel) | Fills, Positionen, Orders, Bestände |
| **Binance** | `api_key`, `api_secret` | *Enable Reading*, plus *Enable Spot & Margin Trading* nur bei eingeschaltetem Trading. Keine Auszahlungen | Fills, Orders, Bestände |
| **Binance USDⓈ-M Futures** | `api_key`, `api_secret` | *Enable Reading*, plus *Enable Futures* nur bei eingeschaltetem Trading. Keine Auszahlungen | Fills, Positionen, Orders, Margin-Salden |
| **Bitfinex** | `api_key`, `api_secret` | *Read* auf Account, Wallets, Orders, Positions und History. Kein Schreiben, kein Withdrawal | Fills, Positionen, Orders, Bestände |
| **Bitget** | `api_key`, `api_secret`, `api_passphrase` | *Read-only*. Kein Trade, keine Auszahlung | Fills, Positionen, Orders, Bestände |
| **Bybit** | `api_key`, `api_secret` | *Read-only*-Schlüssel eines Unified-Trading-Kontos, HMAC oder RSA. Kein Trade, keine Auszahlung | Fills, Positionen, Orders, Bestände |
| **Bybit EU** | `api_key`, `api_secret` | *Read-only*-Schlüssel, auf bybit.eu erstellt, HMAC oder RSA. Kein Trade, keine Auszahlung | Fills, Orders, Bestände |
| **Deribit** | `api_key` (Client Id), `api_secret` (Client Secret) | Nur die Scopes `account:read` und `trade:read`. Kein Handel, kein Withdrawal | Fills, Positionen, Orders, Bestände |
| **Gate.io** | `api_key`, `api_secret` | API-v4-Schlüssel, *nur lesend* für Spot und Perpetual Futures. Kein Lesen-Schreiben, kein Withdraw | Fills, Positionen, Orders, Bestände |
| **KuCoin** | `api_key`, `api_secret`, `api_passphrase` | Nur die Berechtigung *General*. Kein Spot, Margin, Futures oder Withdrawal | Fills, Orders, Bestände |
| **KuCoin Futures** | `api_key`, `api_secret`, `api_passphrase` | Nur die Berechtigung *General*. Kein Futures, kein Withdrawal | Fills, Positionen, Orders |
| **MEXC** | `api_key`, `api_secret` | Spot *Account* und *Order* lesen, Futures *Order* und *Position* lesen. Kein Handel, kein Withdrawal | Fills, Positionen, Orders, Bestände |
| **OKX** | `api_key`, `api_secret`, `api_passphrase` | nur *Read*. Kein Trade, keine Auszahlung | Fills, Positionen, Orders, Bestände |
| **OANDA** | `api_token` + die Konto-ID | Ein persönliches Zugriffstoken. **OANDA hat kein schreibgeschütztes Token**: Dasselbe kann handeln | Fills, Positionen, Orders, Bestände |
| **Coinbase Advanced Trade** | `api_private_key` + der vollständige Schlüsselname | CDP-Schlüssel, nur **View**, als **Ed25519** erstellt. Kein Trade, kein Transfer | Fills, Orders, Bestände |
| **TradeStation** | `client_id`, `client_secret`, `refresh_token` + die Konto-ID | OAuth-Anmeldung mit `ReadAccount`, `MarketData`, `openid`, `offline_access`. **Nicht `Trade`** | Fills, Positionen, Orders, Bestände |
| **FOREX.com (StoneX)** | `username`, `password`, `app_key` | Dein Login plus der AppKey, den StoneX ausstellt. **Es gibt keine schreibgeschützten Zugangsdaten** | Fills, Positionen, Orders, Bestände |
| **Capital.com** | `api_key`, `identifier`, `api_password` | Ein API-Schlüssel (Zwei-Faktor muss an sein) und sein benutzerdefiniertes Passwort. **Keine schreibgeschützte Stufe** | Fills, Positionen, Orders, Bestände |
| **NinjaTrader** | `username`, `password`, `cid`, `sec` | Plattform-Login plus das Entwickler-API-Schlüsselpaar. **Kein schreibgeschützter Schlüssel** | Fills, Positionen, Orders, Bestände |
| **Kraken** | `api_key`, `api_secret` | *Query Ledger & Trade History* und *Query Open Orders* | Fills, Orders, Bestände |
| **Kraken Futures** | `api_key`, `api_secret` | Ein Schlüssel von der Futures-Seite, *General API: Read Only*, *Withdrawal API: No Access* | Fills, Positionen, Orders, Bestände |
| **Interactive Brokers (Flex)** | `flex_token` + eine Flex-Query-ID | Token des Flex Web Service: Er liest Kontoauszüge, er kann nicht handeln | Fills, Positionen, Bestände |
| **Interactive Brokers (Gateway)** | keine (Host und Port des Gateways) | IB Gateway oder TWS angemeldet, *Enable ActiveX and Socket Clients* angekreuzt. Lass *Read-Only API* angekreuzt, außer Trading ist eingeschaltet | Positionen, Orders, die Fills der letzten 7 Tage |
| **Paper trading** | keine | Keine: Es läuft in der App, siehe [Papierhandel](/de/config/paper-trading) | Fills, Positionen, Orders |

Geheimnisse sind nur schreibbar: Die App kennt immer nur, *welche* Namen gesetzt sind. Sie können eingetippt oder aus dem [Tresor](/de/config/settings#vault) eingesteckt werden, sodass ein Schlüssel mehrere Konten bedient.

### Hinweise pro Broker

- **Alpaca**: Die Einstellung *Umgebung* ist `live` oder `paper` und muss angegeben statt geraten werden, da beide auf verschiedenen Hosts mit verschiedenen Schlüsseln liegen. Alpaca meldet bei einem Fill keine Kommission, importierte Trades tragen also keine Gebühren: korrekt für kommissionsfreie Aktien, zu wenig für Krypto und Optionen, deren Gebühren als separate Kontoaktivitäten eintreffen.
- **Binance**, Spot wie Futures, beantwortet seinen Handelsverlauf **ein Instrument nach dem anderen**, ein Abruf muss die Instrumente also nennen (`BTCUSDT`, `ETHEUR`). KuCoin Spot macht es genauso (`BTC-USDT`), ebenso MEXC in beiden Büchern. Jeder andere Broker hier beantwortet das ganze Konto.
- **Drei Krypto-Handelsplätze enden bei 90 Tagen.** Bitget, OKX und Binance Futures liefern über die API drei Monate an Fills und nicht mehr; alles Ältere ist ein Download von ihrer Website. Das Import-Modal zeigt das Limit und lehnt einen Zeitraum ab, der davor beginnt, statt eine stille Halbantwort zu liefern.
- **Bybit liefert zwei Jahre an Fills**, eine Woche pro Aufruf. Seine Einstellung *Zu lesende Bücher* (`spot`, `linear`, `inverse`, `option`, standardmäßig alle) funktioniert wie die von Bitget: Ein Buch, das du nicht handelst, schaltest du besser ab. Seine Einstellung *Site* nennt die Seite, die den Schlüssel ausgegeben hat (`global` oder eine regionale: `tr`, `kz`, `ae`, `jp`, `hk`…, oder `testnet`), denn ein Schlüssel gilt nur dort. Ein selbst erzeugter (RSA-)Schlüssel funktioniert auch: Füge seinen privaten Schlüssel im PEM-Format als Secret ein. *Verbindung testen* sagt, ob der Schlüssel handeln könnte, und lehnt ein klassisches Konto ab, das Bybit nicht mehr bedient.
- **Inverse Fills von Bybit werden nicht importiert.** Ein inverser Kontrakt (`BTCUSD`) wird in USD gezählt und zahlt seinen Gewinn in der Münze aus, Menge × (1/Einstieg − 1/Ausstieg), was das Journal nicht berechnet. Seine Positionen und Orders werden gelesen, in Münzen umgerechnet. Options-Fills werden importiert, als Optionen.
- **Bybit EU ist ein eigener Broker.** bybit.eu ist eine von bybit.com getrennte Plattform, mit eigenem Spot-Buch und eigenen Schlüsseln.
- **Gate.io** liest zwei Bücher mit einem Schlüssel, gewählt über *Zu lesende Bücher* (`spot`, `futures`, standardmäßig beide): Spot und die in USDT abgerechneten Perpetuals, deren Fills in Kontrakten kommen, bewertet mit der Kontraktgröße, die Gate.io veröffentlicht. Die Salden eines Unified-Kontos werden aus dem Unified-Konto gelesen. Gate.io bietet keinen Aufruf, der die Berechtigungen eines Schlüssels nennt, daher kann *Verbindung testen* einen nur lesenden Schlüssel nicht von einem handelsfähigen unterscheiden. In BTC abgerechnete und datierte Futures, Margin und Stop-Orders werden nicht gelesen.
- **KuCoin sind zwei Broker.** Spot und Futures sind getrennte Plattformen, gelesen mit demselben Schlüssel: *KuCoin* für Spot, *KuCoin Futures* für die USDT- und USDC-margined Kontrakte (coin-margined werden nicht gelesen). Spot-Fills kommen ein Paar nach dem anderen, ein Abruf nennt also die Paare (`BTC-USDT`); Futures-Fills kommen für das ganze Konto, in Kontrakten gezählt und mit der von KuCoin veröffentlichten Kontraktgröße bewertet. *Verbindung testen* sagt, ob der Schlüssel handeln könnte. Ein Margin-Konto wird nicht gelesen.
- **MEXC** liest zwei Bücher mit einem Schlüssel, gewählt über *Zu lesende Bücher* (`spot`, `futures`, standardmäßig beide): Spot und die in USDT, USDC oder USD1 abgerechneten Perpetuals, deren Fills in Kontrakten kommen, bewertet mit der Kontraktgröße, die MEXC veröffentlicht. Beide beantworten den Handelsverlauf ein Instrument nach dem anderen: Spot-Paare als `BTCUSDT` und Kontrakte als `BTC_USDT` nennen, jedes Buch liest die so geschriebenen Namen. MEXC liefert **30 Tage** Spot-Fills über die API; Älteres ist ein Export von der Website. Ein Schlüssel ohne gebundene IP-Adresse läuft nach 90 Tagen ab. In der Kryptowährung abgerechnete Futures und Stop-Orders werden nicht gelesen.
- **Bitfinex** liest das ganze Konto mit einem Schlüssel: die Exchange-, Margin- und Funding-Wallets, Spot-Paare wie Perpetuals, und alle Fills in einer Liste, ohne zu nennende Instrumente und ohne Verlaufsgrenze. Gib OpenTraderWorld einen eigenen Schlüssel: Bitfinex lehnt einen Schlüssel ab, den ein anderes Programm mit einer größeren Nonce benutzt hat. Instrumente behalten Bitfinex' Schreibweise (`tBTCUSD`, `tBTCF0:USTF0`) und Währungen ihre Codes (`UST` ist USDt).
- **Deribit** liest jede Art mit einem Schlüssel und behält Fills dauerhaft: Optionen, in USDC abgerechnete Futures und Spot werden importiert, nach Währung statt nach Instrument, daher muss nichts genannt werden. **Inverse Fills werden nicht importiert** (`BTC-PERPETUAL`, `BTC-27DEC26`), aus demselben Grund wie bei Bybit; ihre Positionen und Orders werden gelesen, in Coins umgerechnet.
- **Kraken Futures ist ein eigener Broker.** Es ist eine von Kraken Spot getrennte Plattform mit eigenen Schlüsseln, erstellt auf der Futures-Seite. Die Einstellung *Umgebung* ist `live` oder `demo`: Die Demo (`demo-futures.kraken.com`) ist ein anderer Host mit eigener Registrierung und eigenen Schlüsseln, und ein Demo-Konto liest nie live. Multi-Collateral-Kontrakte (`PF_XBTUSD`, `FF_XBTUSD_261225`) werden in Coins gelesen. Inverse Kontrakte (`PI_`, `FI_`) erscheinen als Positionen und Orders, zu ihrem Preis in Coins umgerechnet; **ihre Fills werden nicht importiert**, aus demselben Grund wie bei Bybit. Die Gebühr eines Fills wird ohne ihre Währung gelesen, die die API nicht angibt. Fills kommen für das ganze Konto, 1000 pro Seite; nach 100 Seiten lässt die Historien-API etwa 6 Sekunden pro Seite warten.
- **Ein Derivatekonto ist kein Spot-Konto.** Bitfinex, Bitget, Bybit, Deribit, Gate.io, Kraken Futures, KuCoin Futures, MEXC, OKX und Binance Futures können short sein, daher ist *Dieses Konto darf short gehen* dort standardmäßig angekreuzt. Entferne bei einem Bitget-Konto, das nur auf das Spot-Buch eingestellt ist, den Haken: Ein Spot-Verkauf ohne offene Position ist der Verkauf einer früher gekauften Münze, kein Short.
- **Ein Kontrakt wird in Kontrakten gezählt.** OKX meldet Derivate-Fills in Kontrakten und veröffentlicht, was einer wert ist (`ctVal × ctMult`), was aus seiner Instrumentenliste gelesen und als Punktwert des Trades übernommen wird. Bitget-USDT-M-, Bybit-Linear- und Binance-USDⓈ-M-Kontrakte sind in der Basismünze dimensioniert, bei ihnen ist er also eins. Coin-M-Kontrakte (inverse) werden nirgends als Fills importiert: Sie sind in der Kurswährung dimensioniert, und ihr PnL ist nicht Menge mal Preis. Die inversen Positionen und Orders von Bybit werden gelesen, in Münzen umgerechnet.
- **TradeStation ist der einzige mit OAuth.** Es gibt keinen statischen Schlüssel: Eine einmalige Browser-Anmeldung erzeugt ein Refresh-Token, das die App laufend gegen ein 20-Minuten-Zugriffstoken tauscht. Erteile bei dieser Anmeldung `ReadAccount`, `MarketData`, `openid` und `offline_access` und lass `Trade` weg; ein Token, das handeln könnte, wäre ein Dauerrisiko für nichts. TradeStation liefert **90 Tage** geschlossener Orders; alles Ältere ist ein Kontoauszug von seiner eigenen Website. Ein Fill ist hier ein *Order-Leg*, da TradeStation geschlossene Orders statt Ausführungen veröffentlicht, und die Identität, auf der ein erneuter Sync dedupliziert, ist die Order-ID plus die Stellung des Legs darin.
- **FOREX.com meldet sich an, es nutzt keinen Schlüssel.** Die Zugangsdaten sind Benutzername und Passwort des Kontos selbst plus der AppKey, den StoneX nach Unterzeichnung seiner API-Bedingungen ausstellt, derselbe Login kann also handeln: Behandle es als Geheimnis mit Vollzugriff und ändere das Passwort, wenn du das Konto entfernst. Ein von dort importierter Trade trägt **keine Kommission**, weil StoneX den Spread abrechnet; wird dein Konto stattdessen mit Kommission belastet, liegen die Zahlen hier unter der Wahrheit. Der Endpunkt für den Handelsverlauf nimmt kein Enddatum und keinen Cursor, ein weiter Zeitraum wird daher vorwärts in Seiten zu 200 durchlaufen.
- **Capital.com antwortet einen Tag nach dem anderen.** Sein Aktivitätslog begrenzt den Bereich zwischen zwei Daten auf 24 Stunden, ein Handelsjahr kostet also einen Aufruf pro Tag; Zeiträume über 400 Tage werden ausdrücklich abgelehnt, statt sie in das Rate-Limit laufen zu lassen. Jedes Instrument der Plattform ist ein **CFD**, ein Aktien-CFD wird also als Derivat abgelegt und nicht als Aktie, was ein Steuerformular verlangt. Eine Deal-ID benennt eine Position statt eines Fills, daher ist die Identität, auf der ein erneuter Sync dedupliziert, Deal, Zeitstempel und Richtung zusammen.
- **NinjaTrader erlaubt zwei Sitzungen pro Login**, und eine dritte schließt die älteste: Dieser Konnektor hält eine, eine daneben angemeldete Trading-Anwendung die andere. Seine Trading-API ist die Tradovate-Plattform, die es übernommen hat, weshalb die Fehler `tradovateapi` sagen. Er beantwortet die Fills, die seine Sitzung sehen kann, und veröffentlicht kein Tiefenlimit, prüfe also die älteste Zeile, die der erste Abruf liefert, bevor du dich für ein Steuerjahr darauf verlässt. Ein Futures-Punktwert wird aus dem Produkt des Kontrakts gelesen, nie aus der Wurzel angenommen.
- **OANDA gibt kein schreibgeschütztes Token aus.** Das persönliche Zugriffstoken, das dieses Konto liest, kann es auch handeln, was das Formular sagt: Behandle es als Zugangsdaten mit Vollzugriff und widerrufe es, wenn du das Konto entfernst. Nichts in der App nutzt es je zum Schreiben.
- **Interactive Brokers** sind zwei Broker, keiner mit API-Schlüssel. *Interactive Brokers (Flex)* liest einen gespeicherten Bericht über den Flex Web Service: Einrichtung, Zeitraumregel und Zeitzoneneinstellung stehen in [einem eigenen Abschnitt weiter unten](#interactive-brokers-the-flex-web-service). *Interactive Brokers (Gateway)* verbindet sich mit dem IB Gateway oder der TWS, die du betreibst, liest Positionen, Orders im Markt und die Fills der letzten 7 Tage live und kann [aus dem Chart handeln](/de/config/trading). Journal-Importe kommen weiterhin aus Flex.
- Rate-Limits sind die des Brokers, und jede Zeile zeigt das jeweils geltende. IBKR ist der strenge: Es baut den Kontoauszug auf Anforderung und lehnt eine zweite Anfrage ab, solange einer noch erzeugt wird.

## Eines verbinden

1. **Konto hinzufügen**, wähle den Broker und benenne es: Der Name ist, was die Modulauswahlen zeigen, *Kraken main* ist also besser als *Kraken 2*.
2. Fülle die Zugangsdaten aus oder wähle sie aus dem Tresor. Ein Konto, dem eines fehlt, wird als *unvollständig* angezeigt und von jedem Modul übersprungen, bis du es setzt.
3. Fülle die nicht geheimen Einstellungen, die der Broker braucht: eine Umgebung (Alpaca, Binance, Binance Futures, OKX, OANDA, TradeStation, Capital.com, NinjaTrader, Kraken Futures, Deribit `live` oder `test`), eine Konto-ID (OANDA, TradeStation, Capital.com, FOREX.com, NinjaTrader), die OKX-Region (`global`, `eea` oder `us`), *Demo-Trading* bei Bitget, den Coinbase-Schlüsselnamen, die IBKR-Flex-Query-ID und die Zeitzone, Host und Port des IB Gateways, die Bybit-, Bybit-EU- oder Gate.io-Site (Gate.io: `live` oder `testnet`) oder die zu lesenden Bücher (Bitget, Bybit, Gate.io, MEXC).
4. Wähle die **Module**, die es bedient, oder *alle Module*.
5. **Verbindung testen** erreicht den Broker und meldet, was geantwortet hat: Kontonummer und Status, wie viele Assets einen Saldo tragen oder welchen Kontoauszug das Flex-Token geliefert hat. Stimmt etwas nicht, nennt der Fehler die zu ändernde Einstellung.

Freigaben werden serverseitig durchgesetzt: Ein Modul, das nach einem Konto fragt, das ihm nie gegeben wurde, wird abgelehnt.

## Hintergrundhandel {#background-trading}

Eine Order, die abgeht, ohne dass jemand zusieht, aus einem [Handel bei Alarm](/de/config/trading#trade-on-alert) oder von einem [Trading-Bot](/de/modules/robots), braucht eine eigene Berechtigung auf dem Konto: **Hintergrundhandel**, unter **Einstellungen → Broker** auf einem Konto mit eingeschaltetem Trading.

- **Hintergrundhandel unterzeichnen** öffnet die Bedingungen und eine Liste von Erklärungen. Hake jede ab, tippe den Kontonamen ein, dann **Unterzeichnen**. Ist die [Trading-Sperre](/de/config/trading#trading-lock) aktiv und das Konto kein Papierkonto, wird auch der Authenticator-Code verlangt.
- Was du unterzeichnet hast, wird mit Datum, Umgebung (Papier, Sandbox oder live), Sprache und der Angabe, ob ein Code geprüft wurde, unter **Unterschriften** aufbewahrt.
- Er wird einmal pro Konto unterzeichnet, von dir: Ein KI-Agent oder ein Automator-Workflow kann ihn nicht unterzeichnen.
- **Hintergrundhandel ausschalten** fragt nichts und entschärft alles, was auf dem Konto scharf geschaltet ist. Erneutes Einschalten verlangt eine neue Unterschrift.

## Was es dir ermöglicht

Mehrere Ziele, eine Form. Was immer du importierst und wo es landet, ein Broker-Import läuft auf denselben zwei Schienen wie ein Datei-Import:

1. **Abrufen, dann ansehen.** Die App fragt den Broker, faltet die Antwort in das, was das Modul speichert (Positionen für das Journal, eine Bilanz für das Portfolio, geschlossene Veräußerungen für das Steuerformular), und zeigt es dir. In diesem Schritt wird nichts geschrieben, ein Abruf, der dir nicht gefällt, kostet also nichts.
2. **Festschreiben und den Faden behalten.** Alles Geschriebene trägt die ID dieses Imports und bleibt danach ein Objekt: *Rückgängig machen* löscht genau das, was es erstellt hat, und sonst nichts, *Behalten, nicht mehr verfolgen* trennt die Verknüpfung und lässt die Zeilen an Ort und Stelle. Beide liegen im Importverlauf des Moduls.

Duplikate sind Aufgabe der Schiene, nicht deine. Jede importierte Zeile erhält einen Fingerabdruck, sodass ein erneuter Abruf eines überlappenden Zeitraums erkennt, was schon abgelegt ist, es in der Vorschau markiert und nur einmal schreibt.

### Trades ins Journal importieren {#import-trades-into-the-journal}

**Journal → Import → Vom Broker abrufen**. Wähle das Konto, den Zeitraum und das Buch zum Ablegen, und die Fills kommen zu Positionen gefaltet zurück, in der Vorschau, bevor etwas geschrieben wird.

1. **Das Konto.** Nur die dem Journal gewährten werden aufgelistet, und ein unvollständiges sagt das. Das zuletzt genutzte Konto und der Zeitraum eines Buchs werden gemerkt, der nächste Abruf sind also zwei Klicks.
2. **Der Zeitraum**, per Datum oder mit den Chips *7 / 30 / 90 / 365 Tage*. Lies ihn als das Fenster, in das die *Fills* fallen, nicht das Fenster, in dem die Trades geschlossen wurden: Eine Position wird aus den Fills innerhalb des Zeitraums gefaltet, beginne also früh genug, um den Einstieg zu erfassen.
3. **Die Instrumente.** Binance, KuCoin Spot und MEXC beantworten ihren Verlauf ein Instrument nach dem anderen, die Symbole sind dort also Pflicht, und *Vorschlagen* bietet an, was das Konto hält. Überall sonst ist das Feld ein Filter: Lass es leer für das ganze Konto.
4. **Shorts.** Ein Spot-Konto kann nicht short sein, daher wird ein Verkauf ohne offene Position als Zeilenfehler gemeldet, der die Lösung nennt (Zeitraum erweitern), statt in einen Phantom-Short verwandelt zu werden. Setze bei einem Margin-Konto den Haken bei *Dieses Konto darf short gehen*.
5. **Vorschau**, dann importieren. Die Zähler sind Fills, Trades, davon geschlossen und offen, plus was schon im Buch ist und was nicht gebaut werden konnte. Jede Zeile sagt vor dem Festschreiben, was sie ist.

- Dasselbe Ziel und dieselbe Faltung wie bei einem Datei-Import, minus der Zuordnung: Eine API antwortet mit typisierten Feldern, die Fragen, die eine CSV aufwirft (welche Spalte ist das Datum, ist das Dezimaltrennzeichen ein Komma), gibt es hier nicht.
- **Wiederholen ist sicher.** Die Identität einer Position ist ihr *eröffnender* Fill, das Erweitern des Fensters und erneutes Abrufen aktualisiert also, was seither geschlossen wurde, und lässt den Rest in Ruhe, statt denselben Trade zweimal abzulegen.
- **Eine Aktualisierung ist rein mechanisch.** Preise, Mengen, Gebühren und Daten kommen erneut vom Broker; deine Notizen, Tags, Strategie und Vorlagenfelder gehören dir und überstehen sie.

### Ein Portfolio an das angleichen, was das Konto hält

**Portfolio → Vom Broker**. Es liest eine **Bilanz**, keinen Handelsverlauf: Der Unterschied zu deinem Ledger wird Zeile für Zeile gezeigt, und du wählst, welche Zeilen angeglichen werden. Jede, die du annimmst, schreibt die eine Operation, die das Portfolio in Einklang bringt.

- Ein Symbol, das das Portfolio bereits hält, löst sich selbst auf; alles andere wird erfragt, denn „BTC“ an einer Börse ist ein String, und ein Asset ist hier eine Preisquelle.
- **Die Einstandsbasis wird nie erfunden.** Interactive Brokers veröffentlicht eine, und sie wird genutzt. Die Krypto-Börsen veröffentlichen eine Menge und sonst nichts, diese Zeilen sagen das also und setzen standardmäßig den heutigen Preis, den einen Preis, den niemand für eine Aussage über die Vergangenheit halten kann.
- **Den Preis von der Börse nehmen.** Bei einer Zeile ohne Einstandsbasis fragt ein Klick den Handelsplatz, zu welchem Preis das Asset gerade handelt, und trägt den Preis ein. Die Zeile nennt dann den Markt, der geantwortet hat (`BTCUSDT`, `XBT/USD`), und sagt es, wenn dieser Markt in etwas anderem als der eigenen Währung des Assets bepreist: Ein Binance-Preis ist in USDT, nicht in Dollar. Ein Asset, das der Handelsplatz nicht bepreist, wird in Ruhe gelassen, statt von anderswo bewertet zu werden, und du tippst den Preis selbst.

Alpaca, Binance (Spot und Futures), Bitfinex, Bitget, Bybit, Bybit EU, Coinbase, Deribit, Gate.io, Kraken, KuCoin, MEXC, OKX, OANDA und TradeStation beantworten diese Frage. Interactive Brokers Flex nicht: Ein Kontoauszug ist kein Kurs-Feed, FOREX.com bepreist einen Markt über seine numerische ID statt über den Namen, den eine Portfoliozeile trägt, und NinjaTrader liefert Preise über eine separate Marktdaten-Berechtigung. Interactive Brokers (Gateway), KuCoin Futures, Kraken Futures und Paper-Konten beantworten sie ebenfalls nicht. Capital.com antwortet mit der Mitte der beiden Seiten, auf denen es handelt.

### Dein Buch im Chart zeichnen

**Chart → Broker-Buch**. Synchronisiere ein Konto, und seine Positionen und Orders im Markt werden als Preislevel im Chart des passenden Instruments gezeichnet, Durchschnittskurs für eine Position, Limit und Stop für eine Order. Der Abgleich läuft über den Ticker, Satzzeichen ausgenommen. Eine Position ohne Durchschnittskurs bekommt keine Linie und wird als solche gezählt.

Mit **Entry and exit markers** (Chart-Einstellungen → Trading) werden die Fills des Kontos auf dem Instrument als Markierungen auf ihrem Preis und Balken gezeichnet, über höchstens die letzten 30 Tage und so weit zurück, wie der Broker Fills liefert.

Eine Derivate-Position zeigt auch die Risikokennzahlen, die die Plattform dazu angibt, nie berechnet:

- **OKX**: Liquidationspreis, Margin-Ratio, Funding, Hebel, Margin-Modus.
- **Binance USDⓈ-M Futures**: Liquidationspreis; Hebel und Margin-Modus aus den Symbol-Einstellungen.
- **Bybit**: Liquidationspreis, Hebel.
- **Bitget**: Liquidationspreis, Hebel, Margin-Modus.
- **KuCoin Futures**: Liquidationspreis, Hebel, Margin-Modus.
- **Gate.io**: Liquidationspreis, Funding, Margin-Modus; Hebel einer isolierten Position.
- **MEXC**: Liquidationspreis, Funding, Hebel, Margin-Modus.
- **Bitfinex**: Liquidationspreis, Hebel.
- **Kraken Futures**: Margin-Modus.
- **Capital.com**: Hebel.

Andere Broker: keine.

### Ein Konto in dein Nettovermögen einrechnen

**MyWealth → Portfolio oder Brokerkonto verknüpfen → Brokerkonto**. Ein MyWealth freigegebenes Konto wird zu einem Vermögenswert, bewertet mit seinem Eigenkapital, wie der Broker es angibt, höchstens einmal pro Stunde gelesen. Siehe [MyWealth](/de/modules/portfolio#wealth).

### Ein Steuerjahr lesen

**Steuern → Vom Broker**. Ruft die Fills ab, faltet sie zu geschlossenen Positionen und summiert, was innerhalb des Steuerjahrs realisiert wurde, aufgeteilt auf die Kapital-, Derivate- und Krypto-Zeilen des Formulars. Es **schreibt nichts**: Du übernimmst die Zahlen ins Formular und speicherst das Szenario selbst.

- **Das Fenster ist nicht das Steuerjahr.** Was du im März verkauft hast, wurde früher gekauft, und ohne diesen Kauf gibt es keine Einstandsbasis: Verschiebe das Startdatum weit genug zurück, um ihn abzudecken. Eine Veräußerung, deren Kauf fehlt, wird gemeldet, nie gegen nichts bewertet.
- Jede geschlossene Position wird zum Kurs **ihres eigenen Ausstiegsdatums** umgerechnet. Eine ohne Kurs wird aufgelistet und aus den Summen ausgelassen, statt in der falschen Währung addiert zu werden.

## Interactive Brokers: der Flex Web Service {#interactive-brokers-the-flex-web-service}

Der Broker *Interactive Brokers (Flex)* wird über **Flex** gelesen, den Berichtsdienst der Kontoverwaltung: Du speicherst eine Query, die beschreibt, was in einem Kontoauszug stehen soll, und die App holt diesen Kontoauszug per HTTPS mit einem Token.

### Warum Flex und nicht TWS

Der [Marktdaten-Konnektor](/de/config/connectors#interactive-brokers) und der Broker *Interactive Brokers (Gateway)* sprechen den TWS-Socket zu einem Gateway, das du selbst betreibst. Dieser Socket ist das richtige Werkzeug für die Gegenwart und das falsche für die Historie: Er beantwortet offene Positionen, Orders im Markt und die Fills der **letzten 7 Tage**, *importiere meine Trades vom März* hat also gar keine Socket-Form. Flex liefert einen Zeitraum, und genau das fragt ein Import.

Der praktische Unterschied:

| | Flex Web Service | TWS- / IB-Gateway-Socket |
|---|---|---|
| **Was du betreibst** | nichts, es ist ein HTTPS-Aufruf | Gateway oder TWS, angemeldet, auf der Maschine |
| **Verlauf** | der Zeitraum der Query, bis zu einem Jahr zurück | die Fills der letzten 7 Tage |
| **Zugangsdaten** | ein Token, das Berichte liest | deine Live-Sitzung, die handeln kann |
| **Hier genutzt für** | Journal-Import, Portfoliobestände, Steuerjahr, Chart-Positionen | Kurse, Charts, Live-Bars, Positionen, Orders im Markt, Fill-Markierungen, Orders aus dem Chart |

### Warum es der sichere Weg hinein ist

- **Das Token kann nicht handeln.** Es wird für den Flex Web Service ausgestellt, und dieser Dienst liefert Kontoauszüge. Dahinter steht kein Order-Endpunkt, den man zu deaktivieren vergessen könnte, kein Berechtigungs-Häkchen, das man falsch setzen kann. Vergleiche das mit einem Börsen-API-Schlüssel, bei dem Read-only ein Kästchen ist, an dessen Ankreuzen man denken muss.
- **Nichts bleibt lauschend zurück.** Kein laufendes Gateway, kein offener API-Port, keine Trusted IP zu deklarieren, nichts, was auf deiner Maschine wartet, während die App ruht.
- **Es läuft von selbst ab.** IBKR gibt einem Token eine Lebensdauer und schickt vor dem Ablauf eine Erinnerung per Mail. Ein vergessenes Token hört auf zu funktionieren, statt ewig gültig zu bleiben.
- **Die Query ist der Zaun.** Ein Token kann nur zurückgeben, was die gespeicherten Queries beschreiben. Beschränke die Query auf Trades und offene Positionen, und das ist alles, was die App je sehen kann, was immer sie anfragt.
- Wie alle Zugangsdaten hier ist das Token **in der App nur schreibbar**: Es kann eingetippt oder aus dem [Tresor](/de/config/settings#vault) eingesteckt werden und wird nie wieder angezeigt.

### Wie ein Abruf tatsächlich abläuft

1. Die App ruft `SendRequest` mit deinem Token und der Query-ID auf. IBKR antwortet mit einem Referenzcode und beginnt, den Kontoauszug zu **bauen**.
2. Sie fragt dann `GetStatement` mit diesem Code ab, bis das XML eintrifft, was normalerweise ein paar Sekunden dauert und bei einer weiten Query länger sein kann. Ein noch in Erzeugung befindlicher Kontoauszug ist die erwartete Antwort auf die ersten Versuche, kein Fehler.
3. Der Kontoauszug wird zu Fills (`Trade`-Zeilen auf Ausführungsebene) und Beständen (`Open Positions`) geparst, und die App filtert diese auf den gewählten Zeitraum.

Erzeugt IBKR nach einer Minute noch, sagt die App das, statt zu hängen: Verenge den Datumsbereich der Query oder versuche es gleich noch einmal.

### Einrichten

1. **Das Token**: Account Management → Settings → **Flex Web Service**. Erzeuge eines, kopiere es einmal, notiere das Ablaufdatum.
2. **Die Query**: Account Management → Performance & Reports → **Flex Queries** → neue *Activity*-Query. Schließe ein:
   - **Trades**, Detailgrad **Execution**, für das Journal und das Steuerformular;
   - **Open Positions**, für den Portfolio-Abgleich und das Chart-Overlay.

   Speichere sie und notiere die **Query-ID**, die Zahl neben ihrem Namen.
3. In OpenTraderWorld: Konto hinzufügen, Token einfügen, **Flex-Query-ID** und **Zeitzone des Kontoauszugs** ausfüllen, dann **Verbindung testen**. Es meldet die Kontonummer, den Zeitraum, den der Kontoauszug abdeckt, und wie viele Trade-Zeilen er trägt, was der schnellste Weg ist zu sehen, dass der Query ein Abschnitt fehlt.

::: tip Zwei Einstellungen, die entscheiden, ob der Import stimmt
**Der Zeitraum ist der der Query, nicht deiner.** Eine Flex-Query trägt ihren eigenen Datumsbereich (*Last 365 Calendar Days*, *Year to Date*, ein eigenes Fenster), und der Webdienst nimmt überhaupt keine Daten. Die Daten, die du in der App wählst, **filtern**, was der Kontoauszug zurückgab, eine Query auf *Last 30 days* liefert also nie den März, egal wie weit zurück du fragst, und IBKR liefert nicht mehr als ein Jahr. Stelle die Query weit ein, filtere in der App.

**Ein Flex-Kontoauszug nennt nie seine Zeitzone.** Er stempelt die eigene Zone der Query und sagt nichts darüber, welche, setze also die *Zeitzone des Kontoauszugs* auf diese Zone per Namen (`America/New_York`, `Europe/Paris`), sonst landet jeder Fill in der falschen Stunde und Intraday-Trades am falschen Tag. Eine benannte Zone folgt der Sommerzeit; der *Zeitversatz des Kontoauszugs* (fixe Minuten gegenüber UTC, `-300` New York im Winter) wird weiter gelesen, wenn keine Zone gesetzt ist.
:::

### Was Flex nicht tut

- **Keine Orders im Markt**, das Chart-Overlay zeichnet bei einem Flex-Konto Positionen also zu ihrem Durchschnittskurs und keine Order-Level. Ein Konto *Interactive Brokers (Gateway)* zeichnet auch seine Orders.
- **Keine Kurse.** Ein Kontoauszug ist kein Preis-Feed: Die Schaltfläche *Preis von der Börse nehmen* des Portfolios bieten die API-Broker, nicht dieser. Was IBKR veröffentlicht, ist eine **Einstandsbasis**, die Zahl, auf die es bei einem Ledger ankommt.
- **Ein Kontoauszug auf einmal.** IBKR baut ihn auf Anforderung und lehnt eine zweite Anfrage ab, solange einer erzeugt wird, direkt aufeinanderfolgende Abrufe derselben Query warten also aufeinander.

## Modulfreigaben

| Modul | Was es liest |
|---|---|
| **Trading Journal** | die Fills des Zeitraums, für den Import |
| **Portfolio Tracker** | was das Konto hält |
| **Charts** | Positionen, Orders im Markt und Fills, für das Chart-Overlay |
| **Trading-Bots** | das Konto, an das ein [Bot](/de/modules/robots) seine Orders sendet, mit eingeschaltetem Trading |
| **MyWealth** | das Eigenkapital des Kontos, als Vermögenswert im Nettovermögen |
| **Tax Calculator** | die Fills eines Steuerjahrs |

Werden alle Module angekreuzt, fällt es zurück auf den Platzhalter *alle Module*, der auch in künftigen Versionen hinzukommende Module abdeckt.

## Grenzen

- **Ein Ticker wird nie geraten.** Ein Symbol, das die App nicht auflösen kann, ist ein Fehler, der die Lösung nennt, kein Best-Effort-Treffer.
- Was ein Broker nicht veröffentlicht, bleibt leer statt plausibel: keine erfundene Einstandsbasis, keine erfundene Gebühr, keine erfundene Seite.
- Das Löschen eines Kontos entfernt seine Zugangsdaten. Was es bereits importiert hat, bleibt.
- Broker-Konten sind im [Demo-Modus](/de/guide/demo) deaktiviert.

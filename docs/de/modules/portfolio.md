# Portfolios & Vermögen

Unabhängige Module, um zu verfolgen, was du beobachtest, was du besitzt, was es dich kostet und wie hoch die Steuerrechnung ausfallen könnte.

## Watchlists {#watchlists}

Benannte Listen von Symbolen, die du im Auge behalten willst: keine Positionen, kein Ledger, nur Kurse.

- **Symbole hinzufügen** per Suche (Krypto über CoinGecko, Aktien/ETFs über Yahoo), mit einer **kuratierten Vorlage** starten (Crypto Top 10, Magnificent 7, US-Index-ETFs, Halbleiter) oder **ein Portfolio aus dem Portfolio Tracker importieren**, wobei ein erneuter Import abgleicht statt zu duplizieren.
- **Von anderen Seiten**: [FinanceDatabase](/de/modules/news-research#findb), eine Unternehmensseite in [Fundamentals](/de/modules/fundamentals#company) und die Kette in [Optionen](/de/modules/market-data#options) bieten **Zur Watchlist hinzufügen** für das gezeigte Instrument an. Der Ticker wird nur bei exakter Übereinstimmung aufgelöst.
- Jede Zeile zeigt den Live-Kurs in USD, die **Änderungen über 24h / 3d / 7d / 30d**, eine **30-Tage-Sparkline**, die Börse und eine freie **Notiz** pro Symbol. Sortiere nach jeder Spalte, filtere nach Name.
- **Autoaktualisierung** pro Liste, von jeder Minute bis täglich (Standard 15 Min.). Die Seite schätzt die Anfragerate und **warnt, bevor ein Intervall die Drosselung kostenloser APIs riskiert**. Kurse werden serverseitig gecacht, das erneute Öffnen der Seite ist also sofort und erreicht die Anbieter nie.

### Eigene Kursquellen

Die öffentlichen Quellen (CoinGecko / Yahoo) funktionieren ohne Einrichtung. Hast du ein eigenes Marktdaten-Konto, stecke einen **[Daten-Konnektor](/de/config/connectors)** ein, dasselbe gemeinsame Anbieterkonto, das [Historical Data](/de/modules/market-data#histdata) und der Chart nutzen, einmal angelegt und den Watchlists gewährt. Jeder Konnektor trägt seine eigenen Zugangsdaten (eingetippt oder aus dem [Tresor](/de/config/settings#vault) gewählt) und sein eigenes Anfragelimit.

- Eine Liste kann **einen Konnektor als Standardquelle festlegen**, und jedes Symbol kann ihn überschreiben: *Liste folgen*, *auto* oder ein bestimmter Konnektor.
- **Anbieter-Ticker** pro Symbol (`BTCUSDT`, `AAPL.US`, …) werden automatisch abgeleitet und bleiben bearbeitbar, wenn ein Anbieter ein Symbol anders benennt.
- Ein fehlgeschlagener Kurs erscheint **in seiner eigenen Zeile**, sodass ein schlechtes Symbol den Rest der Liste nicht verbirgt.

::: warning Kenne die Limits deines Tarifs
Eine Liste mit eigener Quelle schaltet **Aktualisierungsintervalle von 5 s bis 30 s** frei. Die sind schnell genug, um einen API-Tarif rasch aufzubrauchen: Überzählige Aufrufe schlagen fehl und können deinen Schlüssel sperren lassen. Beobachte die Zähler unter **Einstellungen → API-Rate**.
:::

### Preisalarme

Jedes Symbol kann Alarme tragen, gesetzt über die Glocke in seiner Zeile. Jeder liest sich als ein Satz, den du von links nach rechts zusammenstellst, *benachrichtige mich, wenn BTC sich ±5 % von jetzt bewegt*:

- **Ein Level** (Preis über oder unter einem Wert) oder **eine Bewegung**, gemessen in **%** oder in **$**, nach oben, unten oder in beide Richtungen.
- Eine Bewegung wird **von jetzt an** gemessen oder über ein **gleitendes Fenster** (1h, 4h, 12h, 1d, 3d, 7d, 30d).
- **Einmalig oder wiederholend**, mit einer Wiederscharfschaltungs-Verzögerung (5m bis 1d), damit ein einzelner Ausschlag nicht bei jeder Aktualisierung feuert.
- **Ziele**: der In-App-Eingang plus jeder [Benachrichtigungskanal](/de/config/settings#notifications), den du pro Alarm wählst. Watchlists können nur Kanäle ansteuern, die ihnen gewährt wurden.

Alarme werden **serverseitig in der Aktualisierungsschleife** ausgewertet, sie feuern also bei geschlossener Seite und beendetem Browser.

### Listenbeschreibung

Eine Watchlist trägt unter ihrem Namen eine bearbeitbare Beschreibung dafür, wofür die Liste eigentlich gedacht ist.

### Spalten und Ansichten

- **Spaltenauswahl**: Das Zahnrad am Ende der Tabellenkopfzeile wählt die Spalten je Liste: Marktkapitalisierung, Volumen, KGV, Dividendenrendite, RSI(14), 52-Wochen-Spanne, Abstand zum 52-Wochen-Hoch, Kursziele. Ein Feld, das die Kursquelle nicht liefert, zeigt **k. A.**, nie 0 (Yahoo liefert 52-Wochen-Spanne und Volumen, aber keine Marktkapitalisierung, kein KGV und keine Rendite; CoinGecko liefert Marktkapitalisierung und Volumen).
- **52-Wochen-Positionsbalken**: wo der Kurs in seiner Jahresspanne steht, standardmäßig sichtbar. Krypto auf der Standardquelle hat keine 52-Wochen-Spanne; ein Jahr gespeicherter Tageskerzen füllt sie, wenn vorhanden.
- **Heatmap**: eine Kachel je Symbol, nach Marktkapitalisierung bemessen (gleich groß, wenn unbekannt), eingefärbt nach der Veränderung über 24 h, 7 T oder 30 T.
- **Vergleich**: alle Symbole auf 100 normiert über 1M, 3M oder 1J. 1M stammt aus den zwischengespeicherten Kursen; 3M und 1J brauchen in [Historical Data](/de/modules/market-data#histdata) gespeicherte Tageskerzen, ein Symbol ohne sie wird mit der Lösung als nicht abgedeckt gelistet.
- **Korrelation**: die paarweise Korrelation der Tagesrenditen im Zeitfenster, an den Tagen, an denen beide Symbole gehandelt wurden. Ein Paar mit weniger als 10 gemeinsamen Tagen zeigt einen Strich.

### Zeilenwerkzeuge

- **Abschnitte**: Zeilen gruppieren (Kern, Kandidaten, Ausstiege), eine Gruppe einklappen, eine Zeile in einen anderen Abschnitt ziehen, einen Abschnitt im Kopf umbenennen.
- **Farbmarkierungen**: ein farbiger Punkt vor dem Symbol und ein Filter je verwendeter Markierung.
- **Kursziele**: ein Kauf- und ein Verkaufsziel je Symbol mit dem Abstand zu jedem; die Glocke neben einem Ziel öffnet einen auf diesen Kurs vorausgefüllten Kursalarm.
- **Virtuelle Position**: „hätte ich N zu P am D gekauft“, mit G/V und % unter dem Kurs. Nichts wird irgendwo gebucht.
- **Ereignisse**: nächste Termine für Zahlen, Ex-Dividende und Split je Zeile und in einer Leiste Anstehend, gelesen aus dem, was [Fundamentals](/de/modules/fundamentals) gespeichert hat. Ohne gespeicherte Daten sagt die Leiste das.
- **News-Zähler**: wie viele Meldungen aus News & Research das Symbol seit dem letzten „gelesen“ der Liste nennen; ein Klick öffnet die News gefiltert darauf.
- **Im Chart öffnen**: öffnet das Symbol im Chart mit dem Ticker seines Anbieters. Krypto auf der Standardquelle CoinGecko braucht zuerst eine festgelegte Kursquelle.
- **Zum Portfolio hinzufügen**: fügt das Symbol einem gewählten Portfolio im Portfolio Tracker hinzu, mit einem ersten Kauf zum aktuellen Kurs vorausgefüllt.

### Ticker einfügen und tägliche Übersicht

- **Einfügen**: Der Dialog Symbole hinzufügen nimmt eine eingefügte Liste an (Kommas, Leerzeichen oder Zeilenumbrüche). Jeder Ticker wird nur bei exakter Übereinstimmung aufgelöst, nichts wird vor Ihrer Bestätigung hinzugefügt, ein mehrdeutiger Ticker listet seine Treffer zur Auswahl und ein unbekannter sagt, wie man ihn findet.
- **Tägliche Übersicht der Bewegungen**: in den Listeneinstellungen (Zahnrad neben dem Titel), einmal täglich zur gewählten UTC-Stunde gehen die drei größten Gewinner und Verlierer über 24 h an die gewählten Benachrichtigungskanäle.

## Portfolio Tracker {#portfolios}

Live-Wert deiner tatsächlichen Bestände, ein Portfolio pro Konto oder Thema.

- **Assets hinzufügen** per Suche (Krypto-Coins oder Aktien/ETFs) und **Kauf-/Verkaufsoperationen** erfassen (Datum, Menge, Preis, Gebühr, Notiz). Realisierter und unrealisierter G/V, Durchschnittskurs und Gewichte werden aus dem Ledger berechnet.
- **Handelswährung pro Asset**: Jedes Asset gibt die Währung an, in der seine Operationen erfasst werden, damit eine in EUR gekaufte Aktie nicht so geführt wird, als wäre sie USD. Formularbeschriftungen folgen dieser Währung. Spot-Kurse bleiben in USD: Einstandsbasis und realisierter G/V werden zum **Datum jeder einzelnen Operation** mit den FX-Kursen des [Trading Journal](/de/modules/journal) umgerechnet, ein Kauf von vor drei Jahren behält also seinen historischen Kurs. Ein Popover im Formular erklärt, woher jeder Preis stammt.
- **Autoaktualisierung**: Ein einmaliger Abgleichsschritt prüft jeden Bestand gegen seine Preisquelle; behebe alle, die *ungelöst* auftauchen (oder markiere sie als manuell), und aktiviere die **tägliche Autoaktualisierung**, danach werden die Preise täglich im Hintergrund aktualisiert.
- **Preisquelle pro Asset**: CoinGecko für Krypto und Yahoo Finance für Aktien und ETFs. Im Abgleichsschritt kann ein Krypto-Asset seinen Preis stattdessen von einer bestimmten Börse beziehen (Binance, Kraken, Coinbase), zum letzten Handelspreis dieser Börse.
- **Währung**: Das Dropdown in der Portfolio-Kopfzeile wählt die Anzeigewährung dieses Portfolios. Eine Änderung bewertet das ganze Portfolio in der neuen Währung neu.
- Pro Portfolio: Wert, Einstandsbasis, unrealisierter/realisierter/gesamter G/V, bestes & schlechtestes Asset, **Allokation** nach Asset oder Klasse und ein **Wertverlauf-Chart** (Tag/Woche/Monat/Jahr), der sich füllt, während Aktualisierungen sich ansammeln.
- Die **Beschreibung** bleibt nach der Erstellung bearbeitbar, neben einer einklappbaren Notiz zur **Anlagethese**, die beim Portfolio bleibt, dafür, warum du hältst, was du hältst.

### Cash, Erträge und Kosten

Das Ledger besteht nicht nur aus Käufen und Verkäufen. **Cash & Erträge** im Tab Operationen bucht eine
**Einzahlung**, eine **Auszahlung**, eine **Dividende**, **Zinsen**, einen **Kupon**, eine **Gebühr** oder eine
**Steuer**, jeweils in eigener Währung und mit optionaler einbehaltener Gebühr. Ein Ertrag kann den
Bestand nennen, der ihn gezahlt hat, oder gar keinen, wenn er vom Konto selbst kam.

Aus diesen Zeilen erhält das Portfolio einen Cash-Saldo pro Währung, einen Gesamtertrag und ein echtes
Nettovermögen (Positionen plus Cash). Negatives Cash wird angezeigt, nie gekappt: Es bedeutet Margin oder ein
Ledger, dem seine Einzahlungen fehlen, und beides ist sehenswert.

### Analyse

Der Tab **Analyse** beantwortet Performance, Risiko und Engagement an einem Ort. Zehn unabhängige
Ansichten, jede fragt nur nach den Daten, die sie braucht, sodass *Buch* auf einer frischen Installation sofort rendert,
während *Stress* für Candles zahlt.

Eine Ansicht, die nicht antworten kann, **sagt warum und was zu tun ist**. Sie zeigt nie eine Null, die sie nicht
gemessen hat. Noch keine Historie, ein zu kurzes Buch zum Annualisieren, kein Benchmark gewählt, keine Candles
dafür, keine Zielwerte gesetzt: Jedes davon ist ein Satz und eine Schaltfläche, kein leerer Chart.

| Ansicht | Braucht | Beantwortet |
|---|---|---|
| **Buch** | das Ledger, sonst nichts | Nettovermögen, investiert gegenüber Cash, unrealisiert, realisiert, Erträge, Allokation nach Klasse |
| **Performance** | tägliche Historie | Rendite, IRR, annualisiert, Netto-Einzahlungen, pro Fenster |
| **Risiko** | tägliche Historie | Volatilität, Drawdown, Sharpe, Sortino, Calmar, beste und schlechteste Perioden |
| **Benchmark** | tägliche Historie und die Candles des Benchmarks | was der Index bei deiner Volatilität zurückgebracht hätte, Alpha, Beta, Capture |
| **Erträge & Kosten** | die Cash-Zeilen des Ledgers | vereinnahmte Erträge, gezahlte Kosten, jährlicher Drag, die Kurve ohne Gebühren |
| **Allokation** | eine Zielallokation | aktuell gegenüber Ziel, Drift, die Trades, die sie schließen |
| **Stress** | tägliche Candles pro Bestand | historische Wiedergabe und Faktorschocks, mit dem abgedeckten Anteil |
| **Harvest** | das Ledger und die aktuellen Preise | Lose im Minus, die schlechtesten zuerst, mit der Wash-Sale-Frist |
| **Vergleich** | tägliche Historie beider Portfolios | dieses Portfolio gegenüber einem anderen, auf 100 normiert |
| **Projektion** | tägliche Historie und ein Ziel | Fortschritt zu einem Zielwert und -datum, mit einem Ergebniskegel |

Die zeitbezogenen Ansichten (Performance, Risiko, Benchmark, Erträge & Kosten und Vergleich) teilen sich eine
Fensterauswahl: 1M, 3M, 6M, YTD, 1J, 3J, 5J, Alles. Ein Fenster, das länger ist als deine Historie, wird als
**nicht abgedeckt** gemeldet, mit den Tagen, die tatsächlich vorliegen, statt als volle drei Jahre ausgegeben zu werden.

### Performance und Risiko

**Performance** meldet eine zeitgewichtete Rendite neben einem IRR, und sie beantworten unterschiedliche
Fragen. Zeitgewichtet ist, was die Investments getan haben, einzahlungsbereinigt, denn eine Einzahlung
ist keine Rally. IRR ist, was **du** bekommen hast, kapitalgewichtet, ein gutes Timing deiner Käufe zeigt sich also
dort und nirgendwo sonst. Netto-Einzahlungen stehen daneben, und eine Rendite über weniger als ein Fünftel
eines Jahres (etwa 73 Tage) wird nicht annualisiert: Sechs Wochen mit acht zu multiplizieren ist eine Prognose, keine Messung.

**Risiko** liest dieselbe Kurve: Volatilität, maximaler Drawdown, Sharpe, Sortino, Calmar, der Anteil der
Tage, die im Plus endeten, bester und schlechtester Tag, Monat, Quartal und Jahr, und jeder Drawdown, der tiefer
als 2 % ist, mit **wie lange es dauerte, ihn zu füllen**. Einer, der noch offen ist, ist als laufend markiert, mit dem Abstand
zum letzten Hoch und der Zahl der Tage seither.

Der Annualisierungsfaktor wird **an deiner eigenen Kurve gemessen**, nicht angenommen. Ein Aktienbuch handelt
etwa 252 Tage im Jahr und ein Krypto-Buch 365, und ein gemischtes ist keins von beiden. Sharpe und
Sortino nutzen den risikofreien Zins aus den Messeinstellungen.

### Benchmark

Wähle ein Instrument, dessen Tageskerzen du hast (SPY, QQQ, BTCUSDT), und die Seite beantwortet die
einzige Frage, die einen Streit entscheidet: **was dieser Index bei deiner Volatilität zurückgebracht hätte**, neben
dem, was du tatsächlich verdient hast. Den Index zu schlagen, indem man das Dreifache seines Risikos eingeht,
ist kein Schlagen.

Darunter: Gesamt- und annualisierte Rendite für beide, Volatilität, maximaler Drawdown und Sharpe nebeneinander,
dann Alpha, Beta, Tracking Error, Information Ratio sowie Up- und Down-Capture.

Dein Buch wird über die **eigenen Sitzungen des Benchmarks** gemessen. Vergleichst du ein 24/7-Portfolio mit einem
Index Tag für Tag, frisst jeder Montag des Index ein Wochenende von dir, was deine Rendite
stillschweigend zu niedrig ausweist.

### Erträge und Kosten

Was du vereinnahmt hast, was du gezahlt hast und was das Zahlen dich gekostet hat. Dividenden, Zinsen und
Kupons auf der einen Seite; Handelsgebühren und Kontogebühren auf der anderen, mit dem jährlichen Drag als
Anteil deines durchschnittlichen Nettovermögens.

Die Kurve wird zweimal gezeichnet: wie es geschah, und dasselbe Buch mit entfernten Gebührenbeinen. Gebühren
stecken bereits in deiner Einstandsbasis und deinem Cash, das ist also ein Vergleich, keine Subtraktion,
die du selbst machen könntest.

### Zielallokation

Lege unter **Ziele setzen** fest, welchen Anteil des Nettovermögens jeder Bucket halten soll und wie weit er driften darf, bevor er
als abweichend gilt. Eine Allokation muss sich auf 100 % addieren, und einem Bucket kann per Klick der Rest
zugewiesen werden. Das Speichern einer leeren Liste schaltet die Ansicht aus.

Die Ansicht zeigt dann aktuell gegenüber Ziel pro Bucket, die Abweichung, ob jeder in seinem Band liegt, und die **Trades, die die Lücke schließen würden**: kaufe so viel von dem, verkaufe so viel von jenem. Alles, was du ohne Ziel hältst, wird aufgelistet statt ignoriert.

Nur Anzeige. Nichts hier gibt eine Order auf, und nichts rebalanciert von selbst.

### Stresstests

Zwei Engines, und beide sagen dir, wie viel deines Buchs die Zahl abdeckt.

**Historische Wiedergabe** wendet den realisierten Tagesverlauf von 2008, 2020, 2022, 2018 Q4 oder des Krypto-Hochs von 2021
auf das an, was du heute hältst, mit den eigenen Candles der Instrumente über diese Daten. Kein
Modell, kein Proxy. Ein Instrument, das es damals nicht gab, hat keinen Verlauf: Es wird **benannt und
ausgeschlossen**, nie durch einen Index ersetzt.

**Faktorschock** bewegt ein reales Instrument (S&P 500, Nasdaq, Zinsen, EUR/USD, Öl, Credit-
Spreads) und erreicht jeden Bestand über eine **gemessene** Sensitivität, an seinen eigenen Candles gefittet. Ein Bestand ohne Candles, mit zu kurzer Historie oder einem Fit ohne Erklärungskraft
bekommt **kein Beta**: Er landet mit seinem Gewicht in *unerklärt*, und die Schlagzeile lautet
„−11,8 % über die 74 % des Buchs, die gemessen werden konnten“. Cash hat ein Beta von null, was
meist die einzige bereits vorhandene Diversifikation ist.

Ein Zinsschock in Basispunkten erreicht eine Anleihe über eine im Szenario festgehaltene Duration, damit sich über
die Zahl streiten lässt. Rezession, Inflationsspitze und Credit-Ausweitung werden als bearbeitbare
Kombinationen dieser Beine ausgeliefert.

**Neues Szenario** fügt eigene hinzu: eine historische Wiedergabe zwischen zwei Daten oder einen Faktorschock aus
einem oder mehreren Schocks. Der Stift an einem Szenario bearbeitet es, und deine eigenen Szenarien lassen sich
löschen. Die mitgelieferten lassen sich bearbeiten, aber nicht löschen.

Ein Bereitschaftspanel listet, was gestresst werden kann und was nicht, bevor du etwas ausführst, damit
ein dünnes Ergebnis vorher erklärt wird statt hinterher.

### Tägliche Historie

Jedes Maß oben außer *Buch* braucht eine Kurve, und Snapshots beginnen erst an dem Tag, an dem du den
täglichen Job einschaltest. Ein Portfolio, das du seit sechs Jahren führst, würde sonst ab
letztem Dienstag gemessen. Die Kurve wird daher Tag für Tag **aus dem Ledger und den gespeicherten Candles neu aufgebaut**.

Das Zahnrad im Tab Analyse öffnet die **Mess-Einrichtung**:

1. **Benenne den Candle-Ticker jedes Assets** und die Währung, in der diese Candles notiert sind. Ein Ticker
   in deinem Ledger ist nicht immer das Symbol, das dein Anbieter bedient, und eine in EUR gekaufte Aktie,
   bepreist gegen USD-Candles, liegt um den Wechselkurs daneben.
2. **Fehlende Candles herunterladen**. Sie werden als gewöhnliche [Historical Data](/de/modules/market-data#histdata)-Jobs
   über die Konnektoren eingereiht, die Portfolios gewährt sind. Trägt keiner von ihnen eines deiner
   Instrumente, wird es genannt, mit dem, was zu gewähren ist.
3. **Die Kurve neu aufbauen**. Es meldet die neu aufgebauten Tage und die Tage, die übersprungen wurden, weil ein Bestand
   an diesem Tag keine Candle hatte. Ein Tag, der nicht bewertet werden kann, wird nicht gespeichert, statt falsch gespeichert zu werden.

Das Bearbeiten einer in der Vergangenheit datierten Operation markiert die Kurve **ab diesem Datum als veraltet** und sagt das.
Das Neuaufbauen bleibt deine Entscheidung. Das Aktualisieren eines Portfolios lädt auch Fehlendes herunter und verlängert
die Kurve dahinter und sagt dir, wenn ein Broker eines deiner Instrumente nicht bedienen kann.

### Ein Operations-Ledger importieren

**Importieren** im Reiter **Assets** liest einen Broker-Export, eine Tabelle oder einen anderen Tracker (CSV, TSV, JSON, Parquet) und macht aus jeder Zeile eine Ledger-Operation (Kauf, Verkauf, Einzahlung, Auszahlung, Dividende, Zinsen, Kupon, Gebühr oder Steuer). Dieselbe Erkennungs-Engine wie beim [Journal-Import](/de/modules/journal#import-a-trade-book): Header in sechs Sprachen plus Wert-Sniffing, Trennzeichen-, Dezimal- und Datumskonventionen pro Spalte entschieden, nicht erkannte Spalten bleiben unzugeordnet.

Drei Dinge, die es nicht rät:

- **Was ein Symbol ist.** Jedes Symbol in der Datei muss auf ein Asset zeigen: eines, das du in diesem Portfolio bereits hältst (automatisch zugeordnet), ein neu anzulegendes Asset oder *überspringen*. Ein ungelöstes Symbol blockiert den Import, und Assets werden erst nach deiner Bestätigung angelegt.
- **Eine Zeile, die weder Kauf noch Verkauf noch eine erkannte Art ist**, wird als Zeilenfehler aufgelistet, statt zu einer Operation erfunden zu werden. Dividenden, Zinsen, Kupons, Einzahlungen, Auszahlungen, Gebühren und Steuern **werden** in sechs Sprachen erkannt und als solche gebucht. Nennt die Datei gar keine Art, setze den Standard einmal für den ganzen Import unter **Zeilen ohne Richtung**: ein Fehler, Käufe oder Verkäufe.
- **Ein fehlender Preis** wird aus Betrag ÷ Menge abgeleitet und markiert, nie stillschweigend aufgefüllt.

Nichts wird geschrieben, bevor du die Vorschau bestätigst. Jeder Import ist ein **Batch**, als Ganzes rückgängig zu machen (angelegte Assets bleiben), und wird **pro Portfolio** dedupliziert, ein erneuter Import derselben Datei ändert also nichts.

### Bestände von einem Broker importieren

**Von einem Broker** im Reiter **Assets** liest die Bilanz eines [Broker-Kontos](/de/config/brokers) statt einer Datei: Der Unterschied zu deinem Ledger wird Zeile für Zeile gezeigt, und jede Zeile, die du annimmst, schreibt die eine Operation, die das Portfolio in Einklang bringt. Die Einstandsbasis wird genutzt, wo der Broker eine veröffentlicht (Interactive Brokers), und erfragt, wo nicht (die Krypto-Börsen veröffentlichen eine Menge und sonst nichts): Die Zeile eines Assets, das du schon hältst, startet mit dem heutigen Kurs, zu ersetzen durch das, was du bezahlt hast. **Preis von der Börse übernehmen** füllt bei einer Zeile den Preis mit dem aktuellen Kurs der Börse und nennt den Markt, der geantwortet hat. Die Zahl bleibt von dir überschreibbar.

- **Automatisch abgleichen** wiederholt den Abgleich selbstständig im gewählten Intervall. Jeder Durchlauf schreibt die Zeilen, die keine Frage brauchen; die anderen warten im Dialog unter **Warten auf eine Antwort**, bis du das Konto liest und sie beantwortest oder weglässt. Pausiert, neu getaktet oder gelöscht wird der Zeitplan unter **Automator → Jobs**.
- **Lange Abrufe**: Braucht der Broker länger für die Antwort, kannst du **Im Hintergrund ausführen** und weiterarbeiten. Du wirst benachrichtigt, wenn es fertig ist, und das erneute Öffnen des Dialogs zeigt das Ergebnis. Dasselbe gilt für **Vom Broker** im [Tax Calculator](#taxcalc).

### Kapitalmaßnahmen, Lose und Überträge

**Kapitalmaßnahmen.** Die Gruppe **Kapitalmaßnahme** im Bargeld-Formular bucht einen Split, einen Reverse Split oder eine Abspaltung auf eine Position. Ein Split multipliziert die Stücke und teilt die Kosten je Stück durch dasselbe Verhältnis; nichts wird realisiert. Eine Abspaltung überträgt den angegebenen Anteil des Einstands mit den Kaufdaten der Mutter auf die neue Position, die Mutter behält ihre Stücke.

**Steuerlose.** Ein Klick auf ein Symbol öffnet die Position. **Lose** zeigt jeden offenen Kauf mit Kosten, Wert, Haltetagen und kurz- oder langfristig. Zuordnungsmethode, Haltefrist und Wash-Fenster stammen aus Ihrem ersten [Tax Calculator](#taxcalc)-Profil; ohne Profil gilt FIFO ohne Frist und ohne Wash-Regel, und der Bildschirm sagt es.

**Übertrag zwischen Portfolios.** **Übertrag** in der Position verschiebt Stücke mit ihren Losen, ihrem Einstand und ihren Kaufdaten in ein anderes Portfolio. Auf keiner Seite wird etwas realisiert; das Ziel-Asset wird bei Bedarf angelegt.

### Erträge, These und Einordnung

**Dividendenkalender.** Der Reiter **Erträge** schätzt das Jahreseinkommen je Position (Stücke × Betrag je Zahlung × Zahlungen pro Jahr), zeigt die Rendite auf Einstand, die nächsten Ex- und Zahltage und die in zwölf Monaten gebuchten Erträge neben der Schätzung. Die Kursquellen liefern keine Dividendendaten: Sie tragen Betrag, Häufigkeit und Termine in der Position ein, und eine Position ohne diese Angaben erscheint *ohne Schätzung*. Das Dashboard hat eine Karte **Upcoming income**.

**These und Prüftermin.** Jede Position trägt ihre eigene These und einen Prüftermin. Innerhalb einer Woche fällige Thesen erscheinen als Leiste auf der Portfolio-Seite.

**Sektor und Land.** In der Position eingetragen oder für eine bekannte Aktie aus [Fundamentals](/de/modules/fundamentals) gelesen. Ein ETF bleibt nicht zugeordnet, bis Sie es eintragen. Die Allokation bietet zusätzlich die Ansichten **Sektor** und **Land**, jeweils als segmentierter Balken, der nicht zugeordnete Anteil ist ein eigenes Segment.

### Über Portfolios hinweg

**Alle Portfolios.** Ab zwei Portfolios summiert ein Block über der Liste alles in einer Währung: Wert, Kosten, P/L, Barmittel, in mehreren Portfolios gehaltene Symbole mit ihrem Gesamtgewicht, Handelswährungen und größte Positionen.

**Vergleich.** Analysis → **Vergleich** zeigt dieses Portfolio und ein anderes auf einer Kurve, zeitgewichtet und am ersten gemeinsamen Tag auf 100 gesetzt.

### Renditezerlegung und Ziele

**Beitrag.** Unter der Performance-Tabelle zeigen Balken, was jede Position zur Rendite des Fensters und zum tiefsten Drawdown beigetragen hat, aus Tagesschlusskursen. Die Beiträge ergeben die Rendite des rekonstruierten Portfolios. Eine Position ohne Tagesschlusskurse im Fenster wird genannt, die Balken werden dann nicht gezeichnet.

**Verluste realisieren.** Analysis → **Verluste** listet die Lose im Minus, schlechteste zuerst, mit dem Wash-Fenster des Regimes und einer Markierung für jedes darin gekaufte Los. **An Tax Calculator senden** öffnet ihn mit dem vorausgefüllten Verlust.

**Ziele.** Analysis → **Projektion** nimmt Zielwert, Datum und monatliche Einzahlung und zeigt den Fortschritt, die bei der gemessenen Rendite nötige Einzahlung und einen Kegel aus 1000 Pfaden aus gemessener Rendite und Volatilität. Eine Kurve unter einem Fünftel Jahr wird abgelehnt statt hochgerechnet.

### Pläne und Benachrichtigungen

**Geplante Trades.** **Plan** in der Position hält einen geplanten Kauf oder Verkauf zu einem Preis fest. Der eigene Kurs des Assets wird stündlich geprüft; der Plan wird einmal als erreicht markiert und kann benachrichtigen. **Buchen** öffnet das vorausgefüllte Formular.

**Alarme und Zusammenfassung.** **Alarme** im Portfolio-Kopf legt den größten Anteil einer Position fest (eine Position darüber wird markiert), eine Benachrichtigung beim Überschreiten, eine Benachrichtigung, wenn eine Zielklasse ihr Band verlässt (auch im Zieldialog), und eine tägliche oder wöchentliche Zusammenfassung mit Wert, Veränderung, den drei größten Bewegungen und Erträgen seit der letzten. Jeder Alarm meldet sich einmal je Überschreitung und wird scharf geschaltet, sobald das Portfolio wieder im Rahmen ist. Nachrichten gehen an die für Portfolio Tracker freigegebenen [Benachrichtigungskanäle](/de/config/settings#notifications).

## MyWealth {#wealth}

Nettovermögen über **alles**: Brokerkonten, Immobilien, Krypto, Cash, Wertgegenstände. Wo der Portfolio Tracker live bepreiste Bestände verfolgt, verfolgt MyWealth jedes Asset, das du selbst bewertest.

- Füge Assets mit Name, Typ, Währung und Kategorie hinzu, dann **erfasse Wertaktualisierungen** über die Zeit (Preis × Menge oder ein direkter Wert, mit einer Notiz). Die Historie ist bearbeitbar.
- **Nettovermögen-Chart** nach Monat oder Jahr, plus eine Aufschlüsselung pro Kategorie. Mehrwährung mit derselben FX-Behandlung wie im Journal (Assets ohne Kurs werden ausgeschlossen und markiert).
- **Vorlagen**, wie im Journal: reservierte Preis-/Mengenfelder speisen den Wert, eigene Felder halten Notizen pro Revision.
- **Besessen oder geschuldet**: Ein Asset kann eine **Verbindlichkeit** sein (eine Hypothek, ein Kredit), sodass die Schlagzeile ein echtes Nettovermögen ist. Die Seite zeigt, was du besitzt und was du schuldest, bevor sie beides saldiert.
- **Ein Portfolio verknüpfen**, statt es zu kopieren: Ein verknüpftes Portfolio wird jedes Mal live aus dem Tracker gelesen, sein Wert in deinem Nettovermögen ist also nie eine veraltete Kopie.
- **Alter der Bewertung**: Sage einem Asset, wie oft es neu bewertet werden soll, und die Seite nennt die, die darüber hinaus gealtert sind, die ältesten zuerst. Ein vor drei Jahren bewertetes Haus ist stillschweigend falsch, und das hier bricht das Schweigen. Ein verknüpftes Portfolio veraltet nie: Es wird gelesen, nicht gemerkt.
- **Tilgungsplan**: Geben Sie einem Darlehen Betrag, Jahreszins, Laufzeit und Beginn (und die Rate, wenn die des Kreditgebers abweicht). Die Restschuld folgt der Annuitätenformel, pro Fälligkeit wird ein Wert für Sie geschrieben, und Aktualisieren listet die verbleibenden Raten mit Zins und Tilgung.
- **Vermögenswert mit seiner Schuld verbinden**: Ein Vermögenswert kann die Verbindlichkeit nennen, die auf ihm lastet (ein Haus und seine Hypothek); seine Details zeigen Eigenkapital und Beleihungsquote.
- **Jährliche Drift**: Eine angenommene Rate (+3 % für Immobilien, -15 % für ein Auto) schätzt den Wert nach der letzten echten Bewertung. Das Diagramm zeichnet sie gepunktet, sie wird nie als Bewertung gespeichert, und die Kopfzeile zeigt den geschätzten Anteil.
- **Brokerkonto und Wallet-Adresse**: Der Tab Brokerkonto im Verknüpfungsdialog fügt das Eigenkapital eines Brokerkontos als Vermögenswert hinzu, gelesen mit dessen eigenen Zugangsdaten (das Konto muss unter Einstellungen, Broker für MyWealth freigegeben sein). Ein Vermögenswert Wallet-Adresse liest eine öffentliche BTC- oder ETH-Adresse on-chain, bewertet in USD. Beide werden höchstens einmal pro Stunde gelesen und als Wert des Tages gespeichert; eine fehlgeschlagene Abfrage zeigt ihren Fehler in der Zeile, nie eine Null.
- **Ziele**: Ziel-Nettovermögen und Datum, monatliche Ausgaben. Der Tab zeigt das an Ihrer Kurve gemessene Wachstum (12 Monate Historie nötig), das prognostizierte Datum, die Ersparnis über 12 Monate ohne Markt und Drift, die Sparquote und die FIRE-Zahl (25 × Jahresausgaben).
- **Unter dem Diagramm**: Bewegungen teilt die Veränderung eines Zeitraums je Kategorie in Neubewertung, Zugänge und Abgänge; Damals und heute stellt die Kategorietabelle von vor 1 Monat, 1 Jahr oder 5 Jahren neben heute; Liquidität teilt die als liquide markierten Kategorien durch Monatsausgaben plus Abonnement-Prognose; Zielgewichte setzt Anteil und Band je Kategorie und zeigt die Abweichung, mit der Rechnung der Portfolio-Ziele.
- **Reales Nettovermögen**: Der Schalter Real deflationiert die Kurve mit einem in Fundamentals geladenen Preisindex (standardmäßig US-VPI, ein anderer unter Einstellungen). Ohne Index sagt das Diagramm es und bietet an, den US-VPI von FRED zu laden.
- **Inhaber**: Ordnen Sie jedem Vermögenswert ein Haushaltsmitglied zu, filtern Sie nach Inhaber und sehen Sie die Aufteilung in der Diagrammansicht Inhaber.
- **Dokumente**: Hängen Sie eine Urkunde, einen Vertrag oder einen Auszug (je 10 MB) an einen Vermögenswert oder eine seiner Bewertungen.
- **Hinweis auf veraltete Bewertungen**: Unter Einstellungen listet ein wöchentlicher Hinweis die Vermögenswerte, deren Bewertung ihr Prüfintervall überschritten hat, und sendet ihn über die für MyWealth freigegebenen Kanäle.
- **Export und Steuerrechner**: Das Menü in der Kopfzeile exportiert Vermögenswerte und Bewertungen als CSV; Steuerrechner summiert die gewählten Kategorien und öffnet den Rechner mit der Bemessungsgrundlage der Vermögensteuer. Die Demo verweigert Exporte und Dokument-Downloads.

## Managers' Portfolios {#mportfolios}

Durchstöbere die **13F-Portfolios von Superinvestoren**: was bekannte Fondsmanager halten, Positionsgrößen, jüngste Aktivität, gemeldeter gegenüber aktuellem Wert, 52-Wochen-Spannen. Filtere nach Manager oder nach Ticker (*wer hält AAPL?*).

Da sich 13F-Daten vierteljährlich ändern, kannst du **Snapshots** jedes Portfolios speichern und über die Zeit vergleichen.

Die Daten stammen von Dataroma und werden etwa zweimal pro Woche von selbst aktualisiert; **Aktualisieren** im Seitenkopf lädt sie sofort neu.

- Tab **Portfolios**: Suche nach Manager oder Fonds, filtere nach Ticker, sortiere nach Name und öffne ein Portfolio für seine Bestände (% des Portfolios, Aktivität, Stücke, gemeldeter Preis, Wert, aktueller Preis, Veränderung, 52-Wochen-Tief und -Hoch).
- Tab **Snapshots**: gespeicherte Snapshots, pro Portfolio gruppiert. Jeder ist so eingefroren, wie er am Tag des Speicherns war. Lösche einen einzelnen Snapshot oder alle Snapshots eines Portfolios auf einmal.

## Tax Calculator {#taxcalc}

Grobe Schätzung von Trading- und Anlagesteuern. **Keine Steuerberatung.**

- **Profile** starten aus einem **Steuerregime** pro Land und Steuerjahr: Frankreich (Pauschalsteuer oder professionell), Deutschland, Großbritannien, die USA, Australien, die Schweiz, Spanien und Italien. Ein Regime legt den Kalender des Steuerjahres fest, die Methode der Anschaffungskosten (gewichteter Durchschnitt, FIFO oder der britische Pool, pro Profil überschreibbar), die Wash-Regel, wo das Land eine hat, Freibeträge und Sätze, und zeigt seine Quellen und das Datum, an dem seine Regeln geprüft wurden. **Eigene Sätze** decken jedes andere Land ab: Pauschal- oder Grenzsteuersatz, Sozialabgaben, Freibeträge für Kursgewinne und Dividenden, optionale Entlastung nach Haltedauer. Jedes Profil kann **Vermögensteuer-Stufen** hinzufügen (z. B. CH, ES, NO).
- **Verlustvortrag**: Erfasse das Nettoergebnis jedes Steuerjahres pro Pool (Wertpapiere, Krypto...). Was noch in das Jahr vorgetragen wird, ergibt sich aus diesen Zeilen, der älteste Verlust zuerst, und verfällt nach der Vortragsdauer des Regimes.
- Gib Zahlen im Modus **Zusammenfassung** (Start-/Endwert, Einzahlungen, Auszahlungen, realisierter Anteil) oder im Modus **Einzelposten** (Kapitalgewinne, Derivategewinne, Kryptogewinne, Dividenden, Zinsen, vorgetragene Verluste) ein.
- **Trading Journal laden**: Ist das Journal installiert, lädt ein Klick den realisierten PnL eines Steuerjahrs, aufgeteilt in Kapital-/Derivate-/Kryptogewinne, zum FX-Kurs am Jahresende umgerechnet.
- **Vom Broker**: Ist dem Tax Calculator ein [Broker-Konto](/de/config/brokers) gewährt, wird ein Steuerjahr direkt aus dem Konto gelesen, zu geschlossenen Positionen gefaltet und pro Formularzeile summiert. Jedes Leg wird zum Kurs seines eigenen Datums umgerechnet: ein Kauf zu seinem Kaufdatum, ein Verkauf zu seinem Verkaufsdatum, sodass die Währungsbewegung Teil des Gewinns ist. Unter einem französischen Profil wird Spot-Krypto nicht Los für Los zugeordnet: Es folgt der Formel für das Gesamtportfolio (CGI 150 VH bis), bei der nur Verkäufe gegen gesetzliches Zahlungsmittel besteuert werden, jeder den Wert all deiner digitalen Assets unmittelbar davor braucht und die Schwelle von 305 EUR gilt.
- Ergebnisse zeigen die geschätzte Steuer mit einer Aufschlüsselung pro Posten (steuerpflichtig, Freibetrag, Basis, Satz) und den effektiven Satz. Speichere Szenarien im Verlauf, um zu vergleichen.

## Subscriptions {#subscriptions}

Jede wiederkehrende Ausgabe in einer Liste (Trading-Werkzeuge, Datenfeeds, Streaming) mit Preis, Währung, Abrechnungsfrequenz (wöchentlich/monatlich/vierteljährlich/jährlich) und Kategorie.

Du erhältst monatliche/jährliche **Ausgaben-Charts** (gruppiert oder pro Abo), das **Monatsäquivalent** jedes Abos, nächste Abrechnungsdaten und Summen für den nächsten Monat. Pausiere ein Abo, um es gelistet zu lassen, ohne es mitzuzählen.

### Lebenszyklus, Erinnerungen und Budgets

- **Preisverlauf**: Eine Preis- oder Währungsänderung wird protokolliert. Die Details der Zeile zeigen den Preis als Stufenlinie, und das Monatsdiagramm zeichnet eine gestrichelte Linie „Kostenanstieg“: was alles Laufende jeden Monat zum damaligen Preis kostete.
- **Verlängerungserinnerungen**: Aktiviere „Vor der Abrechnung erinnern“, stelle die Tage ein und wähle Kanäle (keine = alle für Subscriptions freigegebenen Kanäle). Jeder Abrechnungstermin wird einmal erinnert. Eine Erinnerung braucht ein Startdatum oder ein Ende der Testphase.
- **Kostenlose Testphasen**: Aktiviere „Kostenlose Testphase“ und setze ihr Enddatum. Die Abrechnung beginnt an diesem Tag, die Zeile trägt ein Badge, und bald umschlagende Testphasen stehen oben.
- **Kündigen**: Der Stopp-Knopf setzt ein Enddatum. Das Abo verlässt ab diesem Tag alle Summen, behält seinen Verlauf, und die Seitenleiste zählt, was es seitdem gespart hat. Filter laufend / gekündigt / alle. Löschen bleibt für Fehler.
- **Wechsel auf jährlich**: Gib für einen häufiger abgerechneten Plan den Jahrespreis ein. Die Spalte „Ersparnis jährlich“ zeigt 12 Monate im aktuellen Rhythmus minus Jahrespreis.
- **Nutzungsbewertung**: Ein Banner bittet, jeden laufenden Dienst jedes Quartal mit 1 bis 5 zu bewerten. Die Ansicht „Lohnt es sich?“ ordnet bewertete Dienste nach Monatskosten pro Punkt, die für ihre Nutzung teuersten zuerst.
- **Budgets**: Setze eine monatliche Obergrenze pro Kategorie in der Anzeigewährung. Eine Kategorie darüber erscheint in der Seitenleiste und benachrichtigt einmal pro Monat.
- **Kalender**: Die Kalenderansicht zeigt die Abrechnungstermine und Beträge des Monats. „.ics exportieren“ lädt die nächsten 12 Monate als Kalendertermine herunter (in der Demo gesperrt).
- **Zahlungsmittel und Kartenablauf**: Erfasse, welche Karte zahlt, filtere danach und sieh ein Badge, wenn die Karte innerhalb von 60 Tagen abläuft oder abgelaufen ist.
- **Geteilte Pläne**: Gib deinen Anteil in % eines Familienplans an. Preise, Monatsäquivalent und alle Summen nutzen deinen Anteil.
- **Prognose**: Der Tab Prognose zeigt die Abrechnungen der nächsten 12 Kalendermonate pro Monat mit dem Monatsdurchschnitt. MyWealth liest dieselben Zahlen.

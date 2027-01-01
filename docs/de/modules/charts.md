# Charts {#histviz}

Zeige jedes Instrument im Chart, das deine [Konnektoren](/de/config/connectors) liefern, heruntergeladen oder nicht. Bereits gespeicherte Bars kommen aus deiner Datenbank, nur die fehlenden werden abgerufen. Ohne deinen Auftrag wird nichts gespeichert.

Charts setzt voraus, dass das Modul [Historical Data](/de/modules/market-data#histdata) installiert ist.

## Ein Instrument finden

Klicke auf das **Symbol oben links im Chart**. Eine Suche deckt alle für Charts freigegebenen Konnektoren ab, und jeder Treffer nennt seinen. Im selben Fenster kannst du nach Anlageklasse filtern und Konnektoren an- oder abwählen. Ohne Suchbegriff erscheinen deine zuletzt geöffneten und gespeicherten Instrumente.

- **Datei im Chart öffnen** (die Upload-Schaltfläche) zeigt eine Datei mit Bars über das [Import](/de/modules/market-data#import)-Formular. Sie bleibt nur für diese Sitzung, außer du kreuzt *In Historische Daten behalten* an.
- **Futures bei Interactive Brokers**: Die **fortlaufende Reihe** (`MNQ@CME`) steht vor den datierten Monaten. Bei einem datierten Kontrakt stammen die Bars aus der Zeit, bevor er Frontmonat wurde, aus der fortlaufenden Reihe, verschoben um den Preisabstand zwischen beiden. Der Chart markiert, wo sie enden (*Fortlaufend*).

## Arbeitsbereiche {#workspaces}

Ein Arbeitsbereich ist ein Raster aus Charts, von 1x1 bis 3x4. Wähle Zeilen und Spalten in der Werkzeugleiste, ziehe die Trenner, um die Größe zu ändern, maximiere einen Chart oder tausche zwei mit **Anordnen**. Jeder Chart hat sein eigenes Instrument, seinen Timeframe, Typ und seine Indikatoren.

- **Gespeichert** wird manuell: *Speichern* (<kbd>Strg/⌘+S</kbd>), *Als neuen Workspace speichern* und *Auf letzte Speicherung zurücksetzen*. Vor dem Verlassen ungespeicherter Änderungen wirst du gewarnt.
- **Fadenkreuz-Sync**: *Aus*, *Vertikal* (Zeit), *Horizontal* (Preis) oder *Beide*.
- **Verknüpfte Gruppen**: Gib Charts über ihre Verknüpfen-Schaltfläche dieselbe Farbe, dann teilen sie Symbol und Fadenkreuz, und bei gleichem Timeframe auch den sichtbaren Zeitraum.
- **Uhren**: *Zeitzone hinzufügen*, über die Uhr in der unteren Leiste.

## Die Instrumentenliste {#rail}

Die Liste links enthält zwei Arten von Listen. Klicke auf eine Zeile, um sie im aktiven Chart zu öffnen, oder ziehe sie auf einen anderen.

- **Chart-Listen**, angelegt mit `+`, und deine Instrumente unter **Zuletzt**.
- **Die Listen des Watchlists-Moduls**, hier nur lesbar. Beim Bearbeiten entsteht eine Kopie als Chart-Liste. *Diese Liste in Watchlists kopieren* macht das Gegenteil. Eine Zeile mit Kursen aus einem Konnektor wird nur über denselben Konnektor angezeigt.

## Historie laden

Ein Chart öffnet mit den **letzten 1500 Bars**. Die Schaltfläche am linken Rand lädt ältere, und nichts Älteres wird angefragt, bevor du klickst.

- **Timeframes**: Das Menü listet alle Größen des Konnektors. Tippe eine andere (`7m`, `3D`), um einen eigenen Timeframe zu bilden. Rechtsklick auf eine Größe, oder <kbd>F</kbd> darüber, fügt sie deinen **Favoriten** hinzu.
- **Markt geschlossen**: Ein Intraday-Chart zeigt die letzte Sitzung.
- **Cache**: Geladene Bars bleiben in deinem Browser, siehe [Chart-Cache](/de/config/settings#chart-cache).

## Live-Streaming {#live}

Der Chart geht von selbst live, wenn der Konnektor es unterstützt. Das Live-Steuerelement zeigt Verbindungsstatus und Verzögerung und startet oder stoppt den Feed. Live-Bars werden nicht gespeichert, außer das Instrument ist gespeichert: Dann kommen geschlossene Bars in seinen Datensatz.

- Charts auf demselben Konto teilen sich eine Verbindung zum Anbieter.
- Hat ein Anbieter mehrere Konnektoren, wähle im Live-Steuerelement, welcher verwendet wird.
- Was jeder Anbieter streamt, steht unter [Live-Streaming](/de/config/connectors#live-streaming).

### Live-Feed per Polling {#polled-live}

Anbieter ohne Live-Feed (Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com, eigene HTTP-Quellen) werden in festem Abstand nach ihren letzten Bars gefragt. Das Live-Steuerelement zeigt dann *alle 15 s abgefragt*.

Der Abstand ist die Konnektor-Einstellung *Live poll interval (s)*: standardmäßig 15, von 5 bis 3600. Jede Abfrage ist eine Anfrage pro angezeigtem Instrument und zählt zum Anfragelimit des Konnektors; ist das Limit erreicht, pausiert die Abfrage, bis es zurückgesetzt wird. Der kostenlose Schlüssel von Alpha Vantage erlaubt 25 Anfragen pro Tag und reicht damit nur wenige Minuten.

### Wenn Live nicht startet

| Meldung | Ursache | Was tun |
|---|---|---|
| *Zugangsdaten* / *Tarif* | Falsche Zugangsdaten oder ein Tarif ohne Live-Daten (ein kostenloser Massive-Schlüssel lädt nur Historie) | Konnektor korrigieren, dann *Erneut versuchen* |
| *Abonnement* | Dein Konto hat für dieses Instrument keine Live-Daten (Alpaca kostenlos deckt IEX ab, nicht SIP oder OPRA) | Abonnement beim Anbieter hinzufügen oder ein anderes Instrument wählen |
| *Symbol* | Der Live-Feed kennt dieses Symbol nicht | Ticker prüfen |
| *Platz belegt* | Ein anderes Programm nutzt die einzige Live-Verbindung des Kontos | Schließe es; der Chart versucht es von selbst erneut |
| *Nicht unterstützt* | Dieser Timeframe oder diese Anlageklasse wird nicht gestreamt | Einen Timeframe wählen, den das Steuerelement nennt |
| *Konnektor für den Chart nicht freigegeben* | Charts darf diesen Konnektor nicht verwenden | Über den Link in der Meldung freigeben |
| *Marktdatenleitungen* fast alle belegt | Interactive Brokers begrenzt, wie viele Symbole gleichzeitig streamen | Einen Chart schließen oder einen Live-Feed stoppen |
| *Verbindung* | Die Verbindung ist abgebrochen | Nichts, sie wird von selbst wiederhergestellt |

## Charttypen und Einstellungen

- **Typen**: Kerzen, hohle Kerzen, Volumenkerzen, OHLC-Bars, Hoch-Tief, Säulen, Linie, Linie mit Markern, Stufenlinie, Fläche, HLC-Fläche, Basislinie, Heikin Ashi, Renko, Range, Line Break, Kagi, Point & Figure.
- **Indikatoren**: auf dem Preis oder in einem eigenen Bereich. Blende sie über ihre Zeile im Chart-Kopf aus, stelle sie ein oder entferne sie; dort steht auch ihr Wert unter dem Cursor.
- **Bewegen**: ziehen zum Verschieben, Mausrad zum Zoomen. Die Zeitraumleiste unter dem Chart reicht von `1D` bis `All`.
- **Bereiche**: Ziehe eine Grenze, um die Größe zu ändern, ein Doppelklick setzt sie zurück, umordnen mit *Bereich nach oben* und *Bereich nach unten*.
- **Chartvorlagen** speichern Indikatoren und Layout unter einem Namen, um sie auf andere Charts anzuwenden.
- **Sehr kleine Preise** werden als `0.0₅4549` geschrieben: Die kleine Ziffer ist die Anzahl der Nullen.

Das Zahnrad an jedem Chart öffnet seine Einstellungen, mit *Auf alle Charts anwenden*:

| Tab | Was du einstellst |
|---|---|
| *Symbol*, *Skalen*, *Zeichenfläche* | Farben, lineare oder logarithmische Skala, Seite der Skala, Raster, Tagestrenner, vorheriger Schlusskurs, Fadenkreuz, Tooltip, Linie und Etikett des letzten Preises, Countdown bis zum Bar-Schluss, Bid- und Ask-Linien (Live-Charts, sofern der Anbieter sie streamt) |
| *Trading* | Wie Positionen, Orders und Ausführungen gezeichnet werden, siehe [Im Chart](/de/config/trading#im-chart) |
| *Daten* | **Daten automatisch speichern**: speichert jedes Instrument, wenn du es zum ersten Mal öffnest. Standardmäßig aus |

## Zwei Instrumente vergleichen

Füge einem Chart ein zweites Instrument hinzu und wähle, wie du beide liest:

- **Prozentuale Veränderung**: Beide starten links im Fenster bei null.
- **Verhältnis**: das erste geteilt durch das zweite, beginnend bei 100. Es steigt, wenn das erste besser läuft.

## Den Chart speichern

- **Als Bild**: ein PNG des Charts, wie er angezeigt wird.
- **Als Seite**: eine HTML-Datei mit Bild, Bars, Instrument, Zeitraum und Indikatoren. Sie öffnet offline. Nichts wird hochgeladen.

Typ, Indikatoren und Zeichnungen werden kurz nach jeder Änderung pro Instrument auf dem Server gespeichert. Sie erscheinen in jedem Chart, Arbeitsbereich und Browser wieder.

## Eigene Indikatoren im Chart {#custom-indicators-on-the-chart}

Das Indikatorfenster hat vier Tabs: **Katalog**, **Eigene**, **Pine Script** und **Datenreihe**.

Indikatoren unter **Eigene** teilen sich eine Bibliothek mit [Backtest](/de/modules/market-data#strategies-and-custom-indicators). Baue hier einen oder wähle einen vorhandenen, und entscheide dann, ob er auf dem Preis oder in einem eigenen Bereich liegt. Seine Quelle kann ein Preis, ein anderer Indikator, eine Formel oder eine [Datenreihe](#data-series) sein (zum Beispiel `@close / @cpi`). Für eine Veränderung oder Volatilität, die auf einer Datenreihe berechnet wird, setze **Zwischen Werten** auf *Nur neue Werte*. Einen Indikator aus der Bibliothek zu löschen entfernt ihn aus allen Charts und Vorlagen.

**Pine Script**: Füge einen Indikator in v5 oder v6 ein.

- Er braucht `//@version=5` oder `6` und `indicator()`. `strategy()` und `library()` werden abgelehnt.
- Nicht unterstützt: `request.*`, `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*`, `strategy.*`. Ein Plot, der eines davon braucht, ist ein Fehler; anderswo wird es mit einer Warnung übersprungen.
- `alert()` und `alertcondition()` werden übersprungen: Lege stattdessen einen [Alarm](#alerts) auf den Plot.
- Jeder Plot kann als Bedingung in einem [Backtest](/de/modules/market-data#backtest) dienen.

**Futures**: Tick-Größe, Punktwert und Währung werden aus der Datenbank von [QuantConnect Lean](https://github.com/QuantConnect/Lean) (Apache 2.0) ergänzt, wenn du sie leer lässt. Wird ein Kontrakt an mehreren Börsen gehandelt, schreibe die Börse in den Ticker (`ES@CME`). Margins werden nicht ergänzt.

## Datenreihen im Chart {#data-series}

Der Tab **Datenreihe** listet die in [Fundamentaldaten](/de/modules/fundamentals#macro) gespeicherten Reihen: FRED, die EZB, eine [Wertequelle](/de/modules/market-data#value-series) oder eine importierte Datei. Eine Reihe wird als Stufen gezeichnet, in einem eigenen Bereich oder über den Kerzen: Jeder Wert gilt bis zum nächsten.

**Platziert bei** legt fest, wo ein Wert beginnt:

- **Veröffentlichung** (Standard): der Tag, an dem er veröffentlicht wurde, oder das Ende seiner Periode, wenn die Quelle kein Veröffentlichungsdatum nennt. Der CPI für Januar erscheint im Februar.
- **Periodenbeginn**: der erste Tag seiner Periode, also bevor er bekannt war.

## Zeichenwerkzeuge

Die Leiste links im Chart enthält: Trendlinie, horizontale und vertikale Linie, horizontaler Strahl, paralleler Kanal, Rechteck, Fibonacci-Retracement und -Extension, Text, Sprechblase, Long- und Short-Position (Einstieg, Ziel, Stop und R:R) und eine Messung (Preis, Prozent, Bars, Zeit).

- Ziehe die Griffe zum Bearbeiten. Der **Magnet** rastet sie auf Open, High, Low oder Close einer Bar ein.
- **Stilvorlagen** speichern einen Stil zur Wiederverwendung. Eine davon kann Standard für neue Zeichnungen sein.
- <kbd>Strg/⌘+C</kbd> und <kbd>Strg/⌘+V</kbd> kopieren eine Zeichnung, auch in ein anderes Instrument. <kbd>Strg/⌘+D</kbd> dupliziert sie. <kbd>Strg/⌘+Z</kbd> macht die letzte Zeichnung oder Schnell-Backtest-Order rückgängig.
- Eine Zeichnung gehört zum Instrument: Sie erscheint in jedem Timeframe und jedem Chart dieses Symbols.

### Die Objektliste

Sie listet alle Zeichnungen des Instruments mit ihrem Preis. Dort kannst du sie ausblenden, sperren, löschen oder umordnen; die Reihenfolge bestimmt, welche oben liegt.

## KI-Shortcuts {#ai-shortcuts}

Ein Shortcut ist ein Prompt, den du einmal speicherst und auf jedem Chart ausführst. Die Antwort des Modells wird in den Chart gezeichnet statt als Text ausgegeben. Du brauchst einen im [Agent-Modul](/de/modules/agent#einen-anbieter-hinzufugen) eingerichteten Anbieter.

Klicke auf die Funkeln-Schaltfläche neben **Indikatoren** in der Leiste des Charts, dann **Verwalten…** → **Neuer Shortcut**.

| Feld | Bedeutung |
|---|---|
| **Prompt** | Wonach gesucht wird, z. B. *die wichtigsten Unterstützungen und Widerstände der letzten 200 Bars*. |
| **Ausgabe** | **Levels**: Preise als horizontale Linien oder Strahlen. **Punkte**: Punkte an einer Zeit und einem Preis. **Prognose**: Kerzen nach der letzten Bar, eine Vermutung des Modells. **Zeichnungen**: nur die Werkzeuge, die du ankreuzt (Trendlinie, Kanal, Rechteck, Fibonacci, Text…). |
| **Gesendete Bars** | 10 bis 5000, standardmäßig 200. Hat der Chart weniger, ergänzt der gespeicherte Datensatz sie. Mehr Bars kosten mehr Tokens, und der Anbieter meldet einen Fehler, wenn sie das Limit des Modells überschreiten. |
| **Indikatoren senden** | Sendet auch die Werte der im Chart sichtbaren Indikatoren. Standardmäßig aus. |
| **Anbieter**, **Modell** | Unverändert gelten der Anbieter des Agenten und dessen Standardmodell. |
| **Fähigkeit** | Eine der Fähigkeiten des Agenten oder eigener Text, den Anweisungen hinzugefügt. |
| **Denkaufwand**, **Max. Tokens** | Wie lange das Modell nachdenkt und wie viel es höchstens schreibt. Das Nachdenken zählt zu den Ausgabe-Tokens. |

Zum Ausführen öffnest du das Menü und klickst auf den Shortcut. Das Menü zeigt die verstrichene Zeit und eine Schaltfläche **Abbrechen**; nach 10 Minuten stoppt ein Lauf von selbst. Danach stehen dort die Dauer, die Tokens und, falls der Anbieter sie meldet, die Kosten.

- Das Ergebnis besteht aus normalen Zeichnungen: Blende sie in der [Objektliste](#die-objektliste) einzeln aus, sperre oder lösche sie. **KI-Zeichnungen entfernen** löscht die auf diesem Instrument und lässt deine stehen.
- Ein zweiter Lauf kommt zum ersten hinzu, er ersetzt ihn nicht.
- Eine Antwort zeichnet höchstens 50 Objekte, oder 500 Kerzen bei einer Prognose.
- Das Modell erhält deinen Prompt, die Fähigkeit, das Instrument, die Bars und die Indikatoren, falls du sie sendest. Es hat keine Werkzeuge und kann daher weder deine anderen Module lesen noch eine Order aufgeben.
- *Answer cut at max tokens*: Erhöhe **Max. Tokens** oder senke den **Denkaufwand**. Bereits verbrauchte Tokens werden trotzdem berechnet.
- Die Aufrufe zählen unter **Einstellungen → API-Rate**, nicht im **Verbrauch** des Agenten.

## Alarme {#alerts}

Ein Alarm beobachtet das Instrument und benachrichtigt dich, wenn seine Bedingung erfüllt ist, in der App und über die [Kanäle](/de/config/settings#notifications) deiner Wahl (standardmäßig alle).

Lege einen über das Alarmfenster, über eine horizontale Linie oder über das `+` an der Preisskala an. Das `+` an der Zeitskala legt einen Alarm *zur Uhrzeit* an, der einmal zu dieser Zeit auslöst.

**Bedingung**: zwei Werte und wie sie sich treffen. Ein Wert ist ein Preis, Volumen, ein Indikator, ein Pine-Script-Plot, eine Kennzahl oder eine feste Zahl.

| Bedingung | Löst aus, wenn |
|---|---|
| *Kreuzt nach oben*, *kreuzt nach unten*, *kreuzt* | der erste Wert den zweiten durchquert. Liegt er bereits darüber hinaus, löst der Alarm nicht aus |
| *Schließt über*, *schließt unter* | eine Bar jenseits des Niveaus schließt, und erneut bei jeder weiteren, die es tut |

Beispiele: *SMA 9 kreuzt SMA 21 nach oben*, *Veränderung über 5 Bars über 3 %*, *relatives Volumen (20) über 2*.

**Wo er überwacht wird**:

| Modus | Läuft bei geschlossener App | Liest |
|---|---|---|
| *Live, App offen* (Standard, wenn der Anbieter das Instrument streamt) | Nein | den Live-Feed |
| *Hintergrund live* | Ja | den Live-Feed. Belegt einen der Streams des Anbieters |
| *Hintergrund* | Ja | geschlossene Bars, löst also bis zu eine Bar später aus |

- Ein Pine Script wird immer beim Schluss der Bar gelesen. Ein Plot, der über seine Bar hinausliest, wird abgelehnt.
- Indikatoren werden im Timeframe des Charts gelesen.
- **Wie oft**: einmal, jedes Mal, einmal pro Bar-Schluss, pro Wartezeit oder pro Handelssitzung. Ein Ablaufdatum ist optional.

**Alle Alarme** listet sie für alle Instrumente, mit dem letzten Auslösen und dem Grund, wenn einer nicht laufen kann. Dort kannst du sie bearbeiten, pausieren, neu scharfschalten oder löschen. Aktive Alarme sind auch an den Skalen markiert; ein Klick auf die Marke öffnet sie.

### Handel bei Alarm {#trade-on-alert}

Kreuze *Send an order to a broker account when this alert fires* an, um eine Position zu eröffnen oder die gehaltene zu schließen. Die Größe wird in *Units*, *Amount* oder *Risk* angegeben. Einstieg, Stop Loss und Take Profit sind Abstände: *Amount*, *% of price*, *Ticks* oder *ATR 14*.

Prüfe die Order mit **Preview** und schalte sie dann mit **Arm** scharf. Sie wird einmal gesendet und wartet dann auf erneutes Scharfschalten. Anforderungen an das Konto und Ablehnungen stehen unter [Handel bei Alarm](/de/config/trading#trade-on-alert).

## Broker-Buch {#broker-book}

Synchronisiere ein [Broker-Konto](/de/config/brokers), und der Chart zeigt eine Linie für jede offene Position, zu ihrem Durchschnittspreis, und für jede wartende Order. Eine Position ohne Durchschnittspreis bekommt keine Linie.

Es ist nur lesbar und wird aktualisiert, wenn du *Synchronisieren* drückst. Ist Trading für das Konto aktiviert, kannst du im Chart auch verschieben, stornieren und schließen: siehe [Aus dem Chart handeln](/de/config/trading) mit dem Order-Panel, dem [Notschalter](/de/config/trading#risk-limits) und den [Wächtern](/de/config/trading#guards).

**Ein- und Ausstiegsmarkierungen** (Chart-Einstellungen, Tab *Trading*, standardmäßig aus) zeigen deine Ausführungen der letzten 30 Tage, bei Interactive Brokers 7.

## Schnell-Backtest

Handle einen Chart von Hand, ohne dass eine Order gesendet wird. Schalte ihn mit der Blitz-Schaltfläche ein, dann **klicke in den Chart, um eine Position zu eröffnen, und erneut, um sie zu schließen**. Langes Drücken wählt Seite und Größe, ein Klick auf den Pfeil einer Markierung dreht sie um.

- Die Sitzung umfasst alle Charts des Arbeitsbereichs, ihre Zahlen sind deren Summe.
- Die Größe wird in Einheiten, Kontrakten (mal Punktwert) oder als Nominalwert angegeben.
- Die Leiste unter dem Arbeitsbereich zeigt das Ergebnis, **Rückgängig** und **Zurücksetzen**. Aufgeklappt enthält sie die Tabs **Trades**, **Statistik** und **Performance**.
- R wird am größten offenen Verlust jedes Trades gemessen, da es keinen Stop gibt.
- Die Sitzung hält, bis du sie schließt oder die Seite verlässt. Sie kommt nie ins [Trading-Journal](/de/modules/journal).

Die Schaltfläche **Backtest** öffnet das Instrument in [Backtest](/de/modules/market-data#backtest) und speichert es bei Bedarf vorher.

## Wenn Daten fehlen

Ein Hinweis über dem Chart nennt den Grund. Die angekommenen Bars bleiben sichtbar.

| Grund | Was passiert ist |
|---|---|
| **auth** | Die Zugangsdaten des Konnektors fehlen oder werden abgelehnt. |
| **quota** | Der Konnektor hat sein eigenes [Anfragelimit](/de/config/connectors#request-limits) erreicht. |
| **rate_limit** | Der Anbieter hat die Anfrage gedrosselt. |
| **symbol** | Der Anbieter kennt diesen Ticker nicht. |
| **depth** | Der Anbieter liefert in diesem Timeframe keine so alte Historie. |
| **empty** | Keine Bars in diesem Fenster. |
| **history_start** | Keine älteren Bars: Die Historie des Anbieters beginnt hier. |
| **provider** | Alles andere, was der Anbieter gemeldet hat. |

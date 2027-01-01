# Dati di mercato e backtest

Questi moduli formano una catena: **Historical Data** scarica lo storico dei prezzi in dataset locali; **Backtest** e **Quant Tools** lavorano su quei dataset, **Charts** disegna il grafico di qualsiasi strumento servito da un connector, salvato o no, e **Scanner** scansiona gli strumenti sugli stessi connector. Tutti e quattro richiedono che Historical Data sia installato, dato che possiede il catalogo dataset che leggono. **Options** legge le sue catene direttamente da un connector e non ha bisogno di alcun dataset.

## Historical Data {#histdata}

Scarica candele OHLCV da provider esterni in dataset salvati nel tuo database, oppure [importa un file](#import) che hai già. Una volta salvati, i dati sono tuoi: disegnali, fai il backtest, esportali, senza riscaricarli.

### Provider e credenziali

I provider si configurano una volta, in modo centrale, come **[data connector](/it/config/connectors)**: un account provider con nome, con le sue credenziali, un limite di richieste opzionale e i moduli autorizzati a usarlo. Historical Data non ha **impostazioni di provider proprie**: il pulsante **Connettori** nell'intestazione della pagina, accanto alle schede *Download* e *Datasets*, apre in una finestra pop-up la stessa schermata condivisa che trovi nelle Impostazioni. Quando al connector scelto mancano le credenziali, il modulo le nomina e offre *Apri le impostazioni*, che apre quella finestra.

Alcuni provider sono **senza chiave** (Binance e Binance futures, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo Finance) e funzionano subito; altri richiedono una chiave API, e la maggior parte ha piani gratuiti. Un connector a cui mancano le credenziali mostra *needs credentials* ed è saltato finché non le imposti.

Le chiamate in uscita sono contate in **Impostazioni → Frequenza API** così puoi osservare l'uso del piano gratuito.

### Scaricare

Scegli provider, tipo di asset, timeframe, ticker e intervallo di date, poi **Scarica**. Note:

- **I ticker vengono controllati prima.** La casella del ticker suggerisce i simboli del provider mentre digiti. Su **Scarica**, ogni ticker deve essere risolto presso il provider prima che qualcosa venga messo in coda: uno che non elenca viene rifiutato con le corrispondenze più vicine che elenca, e nulla viene messo in coda. Un provider senza ricerca di simboli controlla invece il ticker con il suo primo download.
- I **Future** usano codici contratto: base + lettera del mese + cifra dell'anno (`F G H J K M N Q U V X Z` = gen…dic), ad es. `GCJ5` per l'oro di aprile 2025.
- Le **Opzioni** sono costruite da sottostante, scadenza, call/put e strike.
- **Limiti intraday**: Yahoo Finance serve le barre intraday solo per un lookback limitato: 30 giorni a 1m, 60 giorni a 5m e 15m, 730 giorni a 1h. Lo storico più vecchio è disponibile a **1d / 1w** senza limite. Su un connector Yahoo, il modulo ti avvisa prima di mettere in coda un intervallo impossibile.

::: warning Dataset scaricati prima della v0.0.15
Prima della v0.0.15, un download o un aggiornamento che arrivava all'ora corrente poteva salvare la candela ancora in formazione, e gli aggiornamenti successivi partivano dopo di essa. Un dataset così può contenere **candele incomplete** (high, low, close e volume troncati). Scaricalo di nuovo per sostituirle. Dalla v0.0.15, una candela viene salvata solo quando il suo periodo è terminato.

| Provider | Dataset che possono contenere candele incomplete |
|---|---|
| Coinbase, Kraken, Yahoo Finance, Alpaca, Massive, EODHD, Alpha Vantage, Capital.com, Interactive Brokers | scaricati o aggiornati prima della v0.0.15 |
| Binance (spot) | scaricati o aggiornati prima della v0.0.12 |
| Binance USDⓈ-M, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, OANDA, TradeStation, FOREX.com | nessuno |
:::

### Più di uno alla volta

Un solo modulo mette in coda un intero batch: spunta **quanti timeframe** ti servono e digita **più ticker separati da virgole** (`BTCUSDT, ETHUSDT, SOLUSDT`). Viene messo in coda un download per ogni coppia simbolo × timeframe (3 simboli × 2 timeframe = 6 download), tutti sullo stesso connector e sullo stesso intervallo di date.

Prima di premere Scarica, il modulo **prezza il batch**: quanti download sono, circa quante richieste al provider costa, e il tempo minimo che richiederà (girano uno dopo l'altro per rispettare i rate limit del provider). Quando il connector porta un [limite di richieste](/it/config/connectors#request-limits), un piccolo indicatore mostra quanto della finestra corrente è già speso, e la riga ti avvisa quando il batch lo supera. Non è bloccato: il resto aspetta che la quota si azzeri e riprende da solo.

### Osservare i job

I download girano come **job** in background, a blocchi, con avanzamento live. Filtra i job per stato, provider, timeframe o ticker; un batch è raggruppato sotto un'unica intestazione che mostra quanti dei suoi download sono completati.

- **Un job che ha raggiunto un limite è `waiting`, non fallito.** La riga dice perché (*quota reached* o *provider rate limit*) e fa il conto alla rovescia fino al momento in cui riprende da solo.
- **Annulla** ferma qualsiasi job non finito, e un clic annulla **il resto di un batch**. Un annullamento ha effetto entro un secondo, anche a metà richiesta: il blocco in corso viene scartato e le barre già scritte vengono mantenute.
- **Riavvia** su un job fallito, annullato o parziale lo rimette in coda da dove si era fermato; le barre già salvate vengono mantenute.
- Un parcheggio lungo e la fine di un batch generano una notifica, inviata ai [canali](/it/config/settings#notifications) concessi a Historical Data.

### Dataset

La scheda **Datasets** elenca tutto ciò che è salvato: numero di barre, intervallo di date, dimensione. Filtra l'elenco per provider, timeframe, ticker, tag o dimensione minima (*MB min.*), e ordinalo per dimensione del file. Ogni riga porta tre pulsanti verso dove va poi la serie: **Grafico**, **Backtest** e **Quant**, ciascuno apre il modulo su quel dataset. Tutto ciò che mantiene la serie sta nel menu **Altre azioni** della riga:

- **Fetch newer**: prelevare le barre più recenti dell'ultima salvata (aggiornare un dataset).
- **Aggiorna**: un [aggiornamento programmato](#refresh) delle sue ultime barre.
- **Cerca buchi**: trova le candele mancanti, distinte da festivi e minuti senza scambi, e recupera quelle che scegli dopo aver mostrato la stima delle richieste.
- **Esportare** come **CSV** o **Parquet**. Il CSV si apre in qualsiasi foglio di calcolo; il Parquet è lo stesso insieme di barre tipizzato e compresso, circa un decimo della dimensione, letto da `pd.read_parquet` senza parsing di date né indovinare i dtype. Il file Parquet porta anche strumento, timeframe e fonte nei propri metadati, quindi importarlo di nuovo ovunque nell'app compila il modulo da solo.
- **Eliminare** un dataset (cancella tutte le sue barre).

I download di Capital.com, OANDA e FOREX.com salvano anche **bid e ask** di ogni candela; per gli altri provider un backtest li recupera quando [servono](#bid-ask-providers).

I dataset importati stanno nello stesso elenco, con il nome del luogo da cui viene il loro file e non di un provider. Il loro menu **Altre azioni** non ha *Fetch newer*: dietro non c'è alcun provider, e il modo per estenderne uno è un altro file.

#### Aggiornamento programmato {#refresh}

**Refresh** su un dataset imposta ogni quanto le sue ultime barre vengono riprese: off, ogni minuto, 5 minuti, 15 minuti, ora o giorno, su una finestra delle ultime *N* barre (200 per impostazione predefinita). Ogni passaggio passa dal connector del dataset stesso, una fonte custom HTTP compresa, rispetta il suo ritardo tra le richieste e si ferma alla quota dichiarata; vengono scritte solo le barre il cui periodo è finito, sopra ciò che è salvato. La riga mostra quando è girato l'ultima volta, o perché è fallito.

Un dataset importato si aggiorna quando sa dove si trova il suo file: un **URL** (letto con la stessa protezione sugli indirizzi privati di una fonte custom HTTP), o un percorso nella **cartella di import** del server (`OTW_IMPORT_DIR`, `/data/import` per impostazione predefinita; decommenta il volume in `deploy/docker-compose.yml`). Il file viene riletto con la mappatura usata dall'ultimo import, e le sue ultime *N* barre vengono scritte. Un percorso che esce dalla cartella, con `..` o tramite un link, è rifiutato. Una fonte push non ha nulla da prelevare, e un import senza fonte non ha nulla da leggere: entrambi rifiutano un aggiornamento e lo dicono.

### Importare un tuo file {#import}

**Import** nella scheda Datasets legge storici di prezzo che hai già: un dump di un exchange, un export di un broker, un foglio di calcolo, un archivio di un vendor. CSV, TSV, TXT, JSON o **Parquet**, fino a 20 MB, una riga per barra.

Il file non lascia mai il tuo browser tra un passo e l'altro e non viene mai salvato sul server: ogni passo lo rispedisce, quindi non c'è un upload a metà da riprendere o ripulire.

**Le colonne sono proposte, tu le confermi.** Le intestazioni sono confrontate con un dizionario multilingue (sei lingue) *e* con l'aspetto effettivo dei valori, quindi `Date;Ouverture;Plus haut;…` e `open_time,open,high,low,close,volume` finiscono entrambi mappati. Un puntino accanto a ogni colonna dice quanto è sicuro il rilevatore; ciò di cui non è sicuro lo lascia a te. Correggere una colonna lo addestra: il file successivo con quell'intestazione si mappa da solo. Le colonne open, high, low e close **rettificate** (l'`Adj Close` di un vendor) sono mappate su campi propri e non vengono mai lette come prezzo.

Un file che impila più tabelle (un estratto conto di un broker, con ogni riga etichettata con la sua sezione) ottiene un selettore **Tabella**: scegli la tabella che contiene le barre, oppure *Intero file, piatto* per leggerlo come una sola griglia.

Un file Parquet è letto nella stessa griglia di un CSV, quindi rilevamento delle colonne, passo di mappatura e anteprima funzionano in modo identico. I suoi tipi sono rispettati: un timestamp INT96 legacy (quello che scrivono Spark e i pandas più vecchi) e un `DATE` diventano date, un `DECIMAL` mantiene la sua scala, un null resta una cella vuota. Lo stesso lettore serve gli import di Journal e Portfolio, quindi anche quelli accettano Parquet.

I **timestamp** sono letti come date o come interi Unix in secondi, millisecondi, microsecondi o nanosecondi, rilevati per colonna e sovrascrivibili. Un timestamp testuale che non porta fuso orario è letto con l'offset che scegli, il che decide a *quale periodo* appartiene ogni riga, non solo come viene mostrata.

**Ciò che manca è riempito, mai inventato.** Un file con una sola colonna di prezzo è una serie di close (un NAV, un livello di indice): open, high e low sono riempiti dal close, creando una barra piatta, e il modulo lo dice. Una colonna che *hai* mappato e che è vuota su una riga è un errore che nomina la sua riga, non uno zero.

Prima che venga scritto qualcosa, l'anteprima riporta su tutto il file: barre, righe, colonne, prima e ultima data, la spaziatura che i tuoi timestamp hanno davvero (proposta come timeframe), periodi mancanti a quella spaziatura, righe che condividono un periodo, barre i cui high/low non contengono open/close, e ogni riga che non si è potuta leggere.

**Ciò che il file non può dire, lo dici tu.** Un file dice "Close"; non dice che le barre sono AAPL giornaliere. Quindi l'import chiede:

- **Ticker**, **tipo di asset** e **timeframe** (il timeframe è precompilato dalla spaziatura del file).
- **Fonte**: il broker, la venue o il vendor da cui viene il file, testo libero. È *parte dell'identità della serie*, così lo stesso strumento esportato da due broker resta due dataset invece di due nastri mediati in uno.
- **Nome** e **tag**: le tue etichette, usate per ritrovare la serie nel catalogo e filtrarla.

**Importare due volte è sicuro.** Un reimport atterra sullo stesso dataset e sovrascrive periodo per periodo: stesso file, stesso risultato. I periodi sovrapposti sono contati nell'anteprima prima che tu confermi.

Un file Parquet esportato da qui salta la maggior parte di quel modulo: conosce già ticker, tipo di asset, timeframe e fonte, e compila solo le caselle che hai lasciato vuote, quindi ciò che hai digitato vince comunque. Esporta, modifica in pandas, reimporta.

Una volta importata, la serie è un dataset ordinario: backtest, Quant Tools, arricchimento del journal e i proxy fattoriali del portafoglio la leggono come una scaricata.

### Una fonte custom HTTP {#custom-http}

Un endpoint REST che risponde con candele in JSON può diventare un connector senza alcun codice: **Add connector**, scegli **Custom HTTP source**, descrivi l'endpoint, poi **Test connection**. Ogni connector di questo tipo è una fonte a sé, con un proprio id di provider, quindi due di essi non condividono mai un dataset.

| Campo | Cosa dice |
|---|---|
| URL template | L'endpoint delle barre. `{symbol}` è obbligatorio; `{tf}`, `{from}`, `{to}`, `{limit}` e `{asset_type}` vengono compilati quando presenti. `{from}`/`{to}` seguono l'unità del timestamp; `{from_s}`, `{from_ms}`, `{from_iso}` (e lo stesso per `to`) ne forzano una. |
| Method, POST body | `GET` o `POST`. Un body POST è JSON con gli stessi segnaposto. |
| Timeframes | JSON dal timeframe del grafico al token della fonte, es. `{"1m": "1", "1h": "60", "1d": "D"}`. Vengono offerti solo questi timeframe. |
| Rows path | Percorso a punti verso le righe (`data.candles`, `result.0`). Vuoto quando la risposta sono le righe. |
| Columns | JSON che indica dove si trovano `ts`, `open`, `high`, `low`, `close` e `volume`. Un numero è una posizione (ogni riga è una lista), un testo è una chiave (ogni riga è un oggetto, oppure la risposta è un oggetto di liste parallele). `ts` e `close` sono obbligatori; un open, high o low mancante produce una barra piatta sul close. |
| Timestamp unit | `s`, `ms` o `iso`. Un orario ISO senza offset è letto come UTC. |
| Bar stamp | `open` (predefinito) o `close`. Un timestamp di chiusura viene spostato indietro di una barra. |
| Daily time zone | Nome IANA del luogo in cui inizia il giorno della fonte (`America/New_York`). Le barre giornaliere e settimanali sono salvate a mezzanotte di quel giorno. |
| Asset types | Gruppi separati da virgola sotto cui le barre vengono archiviate. Vuoto significa `other`. |
| Bars per request, delay | Il massimo di barre che una richiesta restituisce (`{limit}`), e la pausa tenuta tra due richieste. |
| Auth header or query parameter | Dove va la credenziale `auth_value`. Il valore stesso è una credenziale sigillata, impostata dal vault. |
| Symbols, Symbols URL, path, key | Una lista fissa per la ricerca dei simboli, o un endpoint che ne risponde una. Senza nessuno dei due, digita il simbolo nel grafico. |
| Test symbol | Ciò che chiede **Test connection**. Il test mostra le ultime barre interpretate, esattamente come le salverebbe un download. |
| Allow private hosts | `true` per raggiungere un server sulla tua rete. Per impostazione predefinita un indirizzo che si risolve in loopback, link-local o un intervallo privato è rifiutato, e l'errore lo nomina. |

Un download percorre ogni finestra: quando una risposta ne copre solo una parte, il resto viene richiesto di nuovo, e una fonte ancora corta dopo molte richieste è un errore che nomina *Bars per request*, mai un buco silenzioso. Una riga che non si può leggere è un errore che nomina la riga.

**Preset.** *Export preset* su un connector fornisce le sue impostazioni come JSON, mai le sue credenziali. Incollane uno sotto *Paste a preset* nel modulo di aggiunta per configurare la stessa fonte altrove.

Una fonte custom HTTP va live tramite polling, come i provider REST: vedi [Feed live con polling](/it/modules/charts#polled-live). Uno script può anche inviarle barre con push tramite un webhook, come per una fonte push qui sotto.

### Fonte push {#custom-push}

Una fonte che OpenTraderWorld non può prelevare (richieste firmate, OAuth, paginazione a cursore, protobuf, più simboli per risposta) viene alimentata invece dal tuo script: **Add connector**, scegli **Custom push source**, poi crea un webhook in [Webhooks](/it/modules/productivity#webhooks) con il target **Historical data** legato ad essa. Lo script invia con POST un JSON all'URL del webhook, in qualsiasi linguaggio.

| Campo | Cosa dice |
|---|---|
| Timeframes | Timeframe separati da virgola a cui lo script invia le barre (`1m, 1d`). Un grafico live può anche piegare i tick in uno qualsiasi di essi. |
| Columns, Timestamp unit, Bar stamp, Daily time zone, Asset types | Letti esattamente come per una fonte custom HTTP. |
| Symbols | Una lista fissa facoltativa per la ricerca dei simboli. |

Due payload:

- `{"symbol": "ACME", "timeframe": "1m", "bars": [...]}`: le barre, come lista di liste o lista di oggetti secondo *Columns*. Le barre il cui periodo è finito vengono scritte nel dataset di `(source, asset type, symbol, timeframe)`, creato alla prima scrittura. La barra ancora in formazione raggiunge i grafici che la osservano ma non viene salvata: inviala di nuovo quando il suo periodo è finito. Le barre più recenti raggiungono i grafici che le osservano. La risposta dice `written`, `first`, `last` e `forming_skipped` (barre in formazione escluse). Una barra che non si può leggere fa fallire l'intero payload con il motivo; niente è scritto a metà.
- `{"symbol": "ACME", "tick": {"ts": ..., "price": ..., "size": ...}}`: un singolo scambio, `ts` nell'unità del timestamp. Si piega nella candela in formazione di ogni timeframe a schermo. Un tick è solo live: senza grafico che lo osserva riceve la risposta `ignored` e non è salvato da nessuna parte, e un grafico che registra salva le candele chiuse che ha piegato.

Un `asset_type` facoltativo sceglie uno degli asset type della fonte (predefinito: il primo). Un body è al massimo di 64 KB, quindi invia lo storico lungo a lotti. Una fonte push non scarica nulla: il grafico mostra ciò che lo script ha inviato. La demo rifiuta i push.

### Serie di valori {#value-series}

Una fonte può portare **un numero per periodo** invece di candele: CPI, un tasso, un indice di sentiment, qualsiasi serie temporale. Imposta **Shape** su `value` su una fonte custom HTTP o push e mappa, in *Columns*, `period_start` e `value` (entrambi obbligatori) e facoltativamente `released_at`, l'istante in cui il valore è stato pubblicato. **Frequency** è `1d`, `1W`, `1M`, `1Q`, `1Y` o `irregular` (ogni riga sta da sola: decisioni sui tassi, rilasci), e **Unit** è testo libero. I timeframe non vengono chiesti. Una riga senza valore (vuoto, `null`, `NA`, `N/A`, `NaN`, `.`, `-`) viene saltata e contata, mai salvata come 0 o come il valore precedente; qualsiasi altro testo nella colonna del valore è un errore.

Una fonte di valori non è un mercato: le sue serie sono salvate in [Fundamentals](/it/modules/fundamentals#macro), non come dataset, e i suoi simboli sono codici di serie.

- **HTTP.** `{symbol}` nell'URL è il codice della serie. Aggiungi la serie da Fundamentals (**Add series**, la tua fonte nell'elenco dei provider): viene prelevata una volta per verificare il codice, poi aggiornata insieme alle altre serie macro.
- **Push.** Invia con POST `{"series": "CPI", "observations": [...]}` (righe secondo *Columns*, `"title"` facoltativo) al webhook legato alla fonte. La serie è creata al suo primo push.
- **File.** L'import salva allo stesso modo un file mappato con `shape: value`, sotto il codice di serie che indichi.

Un periodo è salvato una sola volta: un valore successivo lo sostituisce (vince l'ultima vintage; nessuna cronologia delle revisioni), e un orario di rilascio mancante non cancella mai uno già salvato. Una riga che non si può leggere fa fallire il payload con il suo numero di riga.

Sul grafico, una serie si disegna dalla scheda **Data series** del foglio degli indicatori (vedi [Serie di dati sul grafico](/it/modules/charts#data-series)).

### Guarda prima di scaricare

Non devi mettere in coda un job per scoprire se un simbolo vale la pena di essere salvato. Il grafico preleva una finestra tramite un connector e **non salva nulla**; quando la finestra sembra giusta, **salvala** e il normale job di download viene messo in coda esattamente per quell'intervallo. Salvare sopra barre che già hai consolida invece di duplicare, quindi aggiornare un dataset dal grafico è sicuro.

## Charts {#histviz}

Charts ha una pagina dedicata: [Charts](/it/modules/charts).

## Backtest {#backtest}

*Combina i segnali degli indicatori, dimensiona con il pyramiding, misura il vantaggio.* Scegli un dataset o un intero portafoglio, definisci le regole, esegui. Nessun codice.

Uno strumento che non hai ancora salvato è a una ricerca di distanza: **Cerca un simbolo live** nel selettore di dataset apre la ricerca di strumenti del grafico, e la finestra che scegli viene scaricata e salvata in Historical Data, così ogni esecuzione legge le stesse barre e può essere riprodotta. Quant Tools ha lo stesso pulsante.

### Strategia

- **Regole di ingresso / uscita** per lato, costruite da confronti tra indicatori, prezzo e valori fissi. Raggruppa le regole con **AND** (tutte devono valere) o **OR** (basta una).
- **Direzione**: long, short, o entrambe. Opzioni: derivare il lato short come specchio del long (operatori inversi, livelli degli oscillatori specchiati: RSI sotto 30 diventa RSI sopra 70; i filtri ADX, ATR e volume restano come sono), e **stop & reverse** (inverte la posizione quando scatta il segnale opposto).
- **Stop-loss / take-profit** per lato: ciascuno è una casella che attivi o disattivi in modo indipendente (percentuale dell'ingresso medio, o un multiplo dell'ATR dell'ultima candela chiusa prima dell'ingresso). Senza regole di uscita, le uscite avvengono tramite SL/TP, lo stop dinamico o inversione.
- **Stop dinamico** per lato: una percentuale del miglior prezzo dall'ingresso o una distanza di prezzo (*Distanza*), facoltativamente in attesa finché l'operazione non è in profitto di tanto (*Avvio a*), con uno spostamento facoltativo al prezzo d'ingresso (*Pareggio a*). Il livello è ricalcolato a ogni chiusura di candela e non arretra mai; l'uscita scatta durante la candela, come lo stop-loss.

### Sizing, account e costi

- Dimensiona per **percentuale dell'equity** o **quantità/lotti/contratti fissi**, con **leva** e **capitale iniziale**. La quantità fissa **scala con la leva**, seguendo la convenzione retail, quindi una leva di 3 su una dimensione fissa di 1 apre 3 unità.
- **Pyramiding**: consenti fino a N ingressi impilati quando il segnale di ingresso scatta di nuovo; SL/TP poi seguono il prezzo medio di ingresso. Un'aggiunta è inviata all'apertura, prima che la candela venga testata: una candela che poi colpisce lo stop chiude la posizione fatta dall'aggiunta, e uno stop spostato dall'aggiunta (breakeven) viene testato su quella stessa candela.
- **Costi**: fee (fissa o % del nozionale, per operazione o per unità) e **spread %**, così i risultati non sono fantasia. Una fee può essere negativa, per un rebate maker o un broker che paga per fill. La fee di ingresso esce dalla cassa al fill, come la addebita un broker, quindi equity, drawdown e aggiunte di una posizione aperta sono al netto.
- Le impostazioni senza senso (nessun capitale, una dimensione o leva pari o inferiore a zero, un contratto che non vale nulla, una griglia non negoziabile) sono rifiutate prima dell'esecuzione, e lo stesso vale per un dataset con una candela che non lo è (un high sotto il low, un prezzo che non è un numero), con quella candela nominata.

### Sizing (avanzato)

Oltre alla percentuale dell'equity e alla quantità fissa:

- **Rischio per operazione**: dimensiona in modo che uno stop-loss colpito costi una % fissa dell'equity (richiede uno stop sul lato negoziato).
- **Kelly frazionario**: dimensiona dal win rate e dal payoff delle ultime *N* operazioni di segnale della strategia, comprese quelle saltate (un'operazione in pareggio non è né vincita né perdita), scalato per la frazione scelta e con un tetto; una dimensione di warm-up è usata finché la finestra si riempie. Una fase perdente mette in pausa gli ingressi senza fermarli per sempre: riprendono quando il vantaggio torna.
- **Scaglioni di equity**: una tabella di soglie; lo scaglione più alto il cui livello è ≤ equity attuale imposta la dimensione.

### Portafoglio (multi-asset)

Aggiungi più dataset (fino a 8) ed esegui una strategia su tutti su un **orologio unito** (tutti bloccati sullo stesso timeframe):

- Un'**anteprima dell'allineamento** mostra la lunghezza dell'orologio unito, la finestra sovrapposta, le barre di warm-up degli indicatori (compreso il lookback cumulativo di un indicatore personalizzato concatenato), e le barre mancanti per asset, tutto prima di simulare.
- **Limiti di portafoglio**: limita il numero di posizioni aperte e l'esposizione totale / per asset. Una posizione detenuta a un'apertura mantiene il suo posto lì anche se si chiude più tardi in quella candela.
- **Sessioni**: gli asset le cui candele aprono a orari diversi (un giorno crypto alle 00:00 UTC, uno di New York alle 13:30) agiscono in quell'ordine. Un ordine alla prima apertura dimensiona e controlla i suoi limiti sulla chiusura precedente dell'asset successivo, non su un'apertura che non è ancora avvenuta.
- Una **ripartizione per asset** riporta operazioni, PnL netto, fee, win rate ed esposizione per ogni strumento.

### Strategia a griglia

Una scala di livelli di prezzo su **un solo** dataset, tra un limite inferiore e uno superiore; ogni cella compra in basso e vende al livello successivo, **long**, **short** o **neutral**. Dimensiona una quantità fissa per livello o dividi un budget totale tra le celle, con stop opzionali sopra/sotto la scala. I risultati riportano fill, round trip e inventario finale.

- **Neutral** opera su entrambi i lati della linea centrale: le celle sotto di essa comprano e vendono un livello più su, le celle sopra vendono short e ricomprano un livello più giù. Richiede un numero dispari di livelli.
- Un acquisto riposa solo su una linea **sotto** l'ultima chiusura (una vendita sopra), e viene eseguito alla linea, o all'apertura quando la candela apre oltre di essa. I target vengono eseguiti allo stesso modo.
- Uno **stop** sotto o sopra la scala viene eseguito al suo livello (all'apertura su un gap), dopo i fill che il prezzo ha incontrato lungo la strada, poi ferma la griglia.
- Senza limiti, la scala copre l'intervallo noto finora: il minimo più basso e il massimo più alto delle candele precedenti ciascuna.
- Fuori dalla finestra di trading con *close*, l'inventario esce all'apertura, prima di qualsiasi altra cosa nella candela.

### DCA (piano di accumulo)

Una terza modalità accanto alle regole di segnale e alla griglia, per il modo in cui la maggior parte del denaro viene davvero investita: un **basket ponderato**, acquistato nel tempo, mai ribilanciato.

- **Pesi, fissi.** Ogni euro impiegato è ripartito secondo i pesi che imposti per ticker. Nulla viene ribilanciato, quindi una regola che scatta su un asset di cinque impiega la quota di quell'asset.
- **Denaro in ingresso.** Il capitale iniziale è acquistato in un colpo alla prima barra di ogni asset. Tutto ciò che segue è **denaro nuovo**: un contributo ricorrente (per barra, giorno, settimana, mese, trimestre o anno, investito all'arrivo o tenuto come cassa), e regole di acquisto che immettono un importo quando la loro condizione vale.
- **Regole di acquisto**: un importo fisso, una % della cassa, del portafoglio o della base di costo, con un numero massimo di scatti e un cooldown, eseguite all'apertura della barra successiva.
- **Regole di vendita**: una % della posizione, l'intera posizione, un numero di unità o un importo, innescate da un **obiettivo di guadagno**, una condizione, o entrambi, con i proventi tenuti come cassa o prelevati.
- Le **condizioni** sono i normali gruppi di regole del motore più due famiglie scritte per questa modalità: **metriche di mercato** (calo dal massimo, rialzo dal minimo, variazione su N barre, variazione dall'inizio, volume relativo) e la **posizione live** (P&L %, deriva dall'ultimo acquisto, costo medio, unità, valore, peso %, cassa %, drawdown). Sono valutate per impostazione predefinita su un **indice basket ponderato**, o per asset, che poi compra solo gli asset che reggono.
- **Misure per un piano di accumulo**, non per una strategia: drawdown e Sharpe sulla curva **corretta per i depositi (time-weighted)**, così un deposito non è letto come un rally; rendimento sul denaro immesso; **IRR** per il rendimento money-weighted; e un benchmark dello stesso totale contribuito impiegato in un'unica soluzione all'inizio.

Sizing, pyramiding e stop non si applicano qui: le regole del piano decidono ogni fill.

### Finestra di trading

Un passo **Filters** decide *quando* la strategia può aprire, sull'orologio che scegli: un fuso orario con nome (`America/New_York`), che segue l'ora legale, o un offset UTC fisso, che non la segue:

- **Giorni della settimana** e **sessioni** (più d'una al giorno, una fine prima del suo inizio supera la mezzanotte).
- **Calendario**: opera solo in date indicate, o mai in esse. *Never* vince su *only*.
- Fuori dalla finestra la posizione è o **mantenuta** o **chiusa**, e anche le aggiunte di pyramiding possono essere bloccate. Gli ingressi sono filtrati; uscite, stop e take-profit continuano a girare su ogni barra.

### Costi e realismo dell'esecuzione

- **Slippage**: un numero fisso di tick o una percentuale del prezzo, applicata a ogni fill.
- **Funding**: un tasso annuo costante sul nozionale aperto per le stime dei perp (i long pagano, gli short ricevono).
- **Circuit breaker**: ferma il trading dopo una perdita giornaliera massima (per il giorno) o un drawdown massimo (per l'esecuzione).
- **Profilo dello strumento**: tick di prezzo, passo del lotto, quantità minima e moltiplicatore del contratto, così dimensioni e prezzi si agganciano a un contratto realistico. Ogni fill e ogni stop, target, limit e linea della griglia è arrotondato al tick, contro il trader: un acquisto paga il tick sopra, lo stop di un long sta un tick più in basso.

### Esecuzione degli ordini {#execution}

Come vengono eseguiti stop e target, sempre:

- Un'operazione è testata rispetto al suo stop e take profit **sulla candela in cui si apre**, non dalla successiva.
- Il **take profit è un ordine limit**: viene eseguito al target, senza slippage né spread addebitati, una volta che il lato che tratta lo raggiunge (il bid per un long, l'ask per uno short), oppure solo quando il prezzo **attraversa** il target se scegli quello (Advanced, *Execution*). Una candela che **apre oltre il target** lo esegue a quell'apertura, prima di qualsiasi altra cosa nella candela.
- Lo **stop loss è un ordine stop**: viene eseguito allo stop, o all'apertura quando la candela fa gap oltre, e paga spread e slippage.
- Quando una candela raggiunge **sia** lo stop sia il target e nient'altro dice quale è venuto prima, vince lo stop.
- Un'operazione chiusa dentro una candela (stop, target, limit) non viene riaperta all'apertura di quella candela, un prezzo precedente all'uscita: un nuovo ingresso aspetta la candela successiva.
- Ogni segnale deciso a una chiusura viene eseguito alla **prossima apertura**: un ingresso, la condizione di uscita, e *esci quando l'ingresso non regge più*. Nulla viene eseguito alla chiusura che ha prodotto la sua stessa decisione.
- MAE e MFE contano solo ciò che l'operazione ha vissuto: dal suo fill alla sua uscita, mai il resto della candela dopo che è uscita.

Opzioni nel passo **Advanced** (*Execution*), tutte disattivate per impostazione predefinita:

- **Ordine di ingresso**: market, o **limit**. Un limit riposa sotto il riferimento per comprare e sopra per vendere, a un offset (percentuale, distanza di prezzo o multiplo di ATR) dalla chiusura della candela di segnale o dall'apertura della candela successiva. Resta valido per il numero di candele che imposti, viene eseguito al tocco o solo quando il prezzo lo attraversa, e viene eseguito al proprio prezzo senza slippage (all'apertura quando una candela apre oltre). Un segnale che continua a reggere non sposta un ordine a riposo. Le aggiunte di pyramiding seguono la stessa regola.
- **Ordine di uscita**: la stessa scelta per le uscite da segnale (la condizione di uscita, e *esci quando l'ingresso non regge più*). Un limit di uscita che non viene eseguito in tempo o **passa a market** alla prossima apertura o viene **annullato**. Uno stop-and-reverse resta un'inversione a market.
- **Controlla un timeframe inferiore per SL/TP**: quando una candela raggiunge sia lo stop sia il target, o un limit viene eseguito a metà candela, l'esecuzione legge un timeframe inferiore dello stesso strumento (stesso provider) dentro *quella sola candela* per vedere cosa è venuto prima. Legge prima un dataset salvato a quel timeframe, poi le candele scaricate da un'esecuzione precedente, che sono conservate per esecuzioni future. *Auto* prende il timeframe salvato più fine, altrimenti il più fine che il provider serve in una richiesta per candela. Le candele del timeframe inferiore che non corrispondono alla candela (estremi diversi) non vengono usate.
- **Scarica le candele mancanti del timeframe inferiore**: con questa opzione, le candele che un'esecuzione richiede e non possiede sono scaricate dal provider, e solo quelle. Dopo un'esecuzione, un avviso dice quante candele si sono risolte come stop per mancanza di esse, con il costo (richieste e tempo) e una casella per prelevarle. Un download fino a circa 4 minuti parte da solo in una finestra di avanzamento; uno più lungo aspetta te, con il rate limit del provider e la quota rimasta sul suo connector, dato che può fallire quando non ne resta abbastanza. L'esecuzione poi si ripete con le candele scaricate. Quando il provider rifiuta (nessun permesso o abbonamento per quei dati, una chiave, un rate limit) o fallisce tre volte di fila, l'esecuzione smette di chiederglielo e lo dice accanto ai risultati. Un [bot](/it/modules/robots) con l'opzione scarica le candele sotto la candela appena chiusa quando servono, aspettando un momento che il provider le pubblichi; senza l'opzione, o quando non arrivano mai, vince lo stop.
- **Usa prezzi bid/ask**: i fill leggono bid e ask invece del mid e dello spread (un acquisto a market paga l'ask, stop e target di un long scattano sul bid). Sono prelevati dal provider solo per le candele in cui può avvenire un fill, nel modo più semplice che offre (vedi la tabella sotto), e conservati per esecuzioni future. Un prelievo breve parte da solo dopo l'esecuzione, uno lungo chiede prima, con la stessa finestra di avanzamento del timeframe inferiore. Una candela senza bid/ask usa lo spread, e il risultato dice quante. I provider senza bid/ask storico lasciano l'opzione disattivata e dicono perché.
- **Fee maker separata** (nel blocco Costi): i fill limit (limit di ingresso e uscita, take profit) pagano una fee propria, negativa per un rebate.
- **Prezzi grezzi**: azioni ed ETF sono prezzati su barre rettificate per split e dividendi dove il provider le dà (Yahoo, EODHD, Alpaca; le barre di Interactive Brokers arrivano rettificate per gli split). Spunta per eseguire su prezzi come scambiati. Un dataset azionario senza serie rettificata è segnalato accanto ai risultati.

Il risultato mostra gli ordini limit piazzati, eseguiti e scaduti, quante candele avevano sia uno stop sia un target a portata e come sono state risolte (timeframe inferiore o caso peggiore), e quanti fill sono stati prezzati su bid/ask.

#### Bid/ask e prezzo live per provider {#bid-ask-providers}

| Provider | Bid/ask storico (backtest) | Prezzo live (stop, target, limit del bot) | Bid/ask live (fill del bot) |
|---|---|---|---|
| Capital.com | Candele bid e ask | Sì | Sì |
| OANDA | Candele bid e ask | No, controllato alla chiusura della candela | Non usato |
| Interactive Brokers | Serie di candele bid e ask | Sì | Sì |
| FOREX.com | Candele bid e ask | No, controllato alla chiusura della candela | Non usato |
| Alpaca | Quotazioni all'apertura e alla chiusura della candela (azioni, ETF, crypto) | Sì | Sì |
| Massive | Quotazioni all'apertura e alla chiusura della candela (azioni, ETF, opzioni, forex) | Sì | Sì |
| Binance, Binance Futures, Kraken, OKX, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, Coinbase | Nessuno, si applica lo spread | Sì | Sì |
| TradeStation, Yahoo, EODHD, Alpha Vantage | Nessuno, si applica lo spread | No, controllato alla chiusura della candela | Non usato |

Con quotazioni lette all'apertura e alla chiusura, lo spread dentro la candela è la loro media attorno a high e low propri della candela.

#### Bot sul prezzo live {#paper-live}

Un [bot di trading](/it/modules/robots) (ciò che sono diventate le sessioni paper) legge i suoi segnali su candele chiuse, al suo timeframe, e osserva i suoi livelli sul prezzo live nel frattempo:

- **Stop loss, take profit e ordini limit** (ingresso e uscita) scattano sul primo prezzo live che li raggiunge, senza aspettare la chiusura della candela. Il **trailing stop** si sposta ancora a ogni chiusura, e il prezzo live lo fa scattare al livello impostato allora.
- Il fill è prezzato sul bid/ask live quando la strategia usa bid/ask, altrimenti sul prezzo live: spread e slippage della strategia non vengono aggiunti, dato che i costi sono quelli del broker. Viene **segnalato subito**, e l'esecuzione successiva lo riproduce sulla sua candela com'è avvenuto, senza un secondo alert.
- Un provider senza prezzo live per lo strumento è nominato nella procedura guidata del bot e nelle sue impostazioni: lì, stop, target e limit sono controllati alla chiusura della candela. Se il feed live si ferma, o l'app è offline, la candela riprende il comando e il log del bot lo dice.
- Un ingresso è **segnalato alla chiusura che dà il suo segnale**. Un ordine a market è annunciato al prezzo di quella chiusura, con la sua dimensione (presa sull'equity valorizzata a quella chiusura) e il suo **importo** di denaro per un broker che accetta un ordine nozionale in unità frazionarie, poi viene eseguito alla prossima apertura: sul primo prezzo live quando il provider ne trasmette uno (stop e target sono poi osservati live da quel fill), altrimenti all'apertura di quella candela una volta chiusa. Il prezzo è aggiornato senza un secondo alert. Un ordine limit è annunciato quando è piazzato (*Triggering limit order*), e il suo fill è segnalato quando avviene.
- Un ingresso limit eseguito live ottiene stop e target dall'esecuzione successiva; fino ad allora quella posizione è protetta alla chiusura della candela.

Un bot gira lo stesso motore del backtest, con i segnali, lo stop, il target e le opzioni di esecuzione della strategia, ma non i suoi costi, la finestra di trading, il capitale o lo strumento (vedi [Avvia come bot](#run-as-robot)). Con *Scarica le candele mancanti del timeframe inferiore* o bid/ask attivi, un'esecuzione preleva ciò che serve alla candela appena chiusa, aspettando un momento che il provider la pubblichi. La dashboard del bot elenca gli ordini che ha in attesa.

### Strategie e indicatori personalizzati {#strategies-and-custom-indicators}

- **Strategie con nome**: salva, cerca, duplica e modifica configurazioni complete di strategia. La finestra **Strategie** le cerca per nome o tag, filtra per tag e ordina dalle più recenti o dalle meno recenti; ogni riga ha *Apri*, *Automatizza* (vedi [Avvia come bot](#run-as-robot)), duplica ed elimina. Il salvataggio chiede un nome e dei tag, e su una strategia già salvata offre *Salva come nuova* o *Sovrascrivi*.
- **Versioni delle strategie** (opt-in): con il versionamento attivo in [Impostazioni → Versioni](/it/config/settings#versioning), una strategia salvata può essere versionata dal menu della cronologia nell'intestazione. Salva una versione (datata, con una nota opzionale), rivedi cosa diceva ogni passo, ripristinala (lo stato ripristinato è salvato come una nuova versione, annotata con la data della versione ripristinata, e mantiene il suo nome) o eliminala. La cronologia si apre in una finestra con una ricerca su note e date; la versione che corrisponde alla strategia attuale è segnata. Le note sono limitate a 500 caratteri. Le modifiche non salvate sono salvate prima che la versione venga presa. Disattivare il versionamento per una strategia chiede se mantenere o eliminare le sue versioni. Eliminare una strategia con versioni chiede se conservarle; quelle conservate possono ripristinarla da **Strategie eliminate** nell'intestazione della finestra **Strategie**. Gli agent con accesso in scrittura a Backtest possono fare lo stesso tramite [MCP](/it/config/ai-agents), salvando una versione dopo ogni aggiornamento come un commit.
- **Indicatori personalizzati**: costruisci i tuoi da passi con nome, senza codice. Ogni passo applica un indicatore integrato a una **sorgente** (un campo di prezzo o l'output di un passo precedente) oppure calcola una **formula** che referenzia i passi precedenti per nome (`@volume / @vol_avg`, con `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). Questo ti permette di concatenare indicatori: una Hull MA di un RSI, un MACD di un RSI, un rapporto di volume smussato, e così via. Gli indicatori che leggono candele intere (ATR, Stochastic, ADX, VWAP…) si applicano solo al prezzo, non a un passo derivato. I passi evidenziati sono l'output. Gli indicatori personalizzati diventano operandi nell'editor delle regole accanto a quelli integrati, e la libreria è **condivisa con il grafico**, che disegna la stessa definizione ([Indicatori personalizzati sul grafico](/it/modules/charts#custom-indicators-on-the-chart)).
- **Selettore di indicatori ricercabile**: scegli gli indicatori da un elenco raggruppato con filtro a digitazione (sia nell'editor delle regole sia nel builder degli indicatori personalizzati) invece di scorrere un lungo menu a tendina.

### Finestre di date e sweep di parametri (API)

**Finestre di date.** Il *Periodo del backtest* del passo **Dati** (*Inizio*, *Fine*) limita l'intervallo simulato di ogni dataset selezionato, ciascuno tagliato alle candele che contiene; lasciato vuoto, l'esecuzione usa tutti i dati. È ciò di cui hanno bisogno la validazione walk-forward e il taglio per regime: esegui dal 2019 al 2021, poi dal 2022 al 2024, e confronta. Via API, la stessa finestra è `from` / `to` su un'esecuzione (e sull'anteprima dell'allineamento), con `to` che include l'intero giorno.

Gli **sweep di parametri** vivono sull'API invece che nel modulo. Esistono per l'[assistente](/it/modules/agent) e per chiunque pilota l'app via [MCP](/it/config/ai-agents):

- **`POST /api/backtest/sweep`**: esegui una griglia di parametri lato server e ottieni **ogni prova**, insieme al numero di prove. I percorsi della griglia entrano negli array (`long.entry.conditions.0.left.period`), quindi i periodi degli indicatori sono sweepabili; limite di 4 assi e 64 prove.

Uno sweep restituisce anche uno **Sharpe deflazionato**: lo Sharpe che la migliore di N strategie *senza valore* ci si aspetterebbe raggiungere, dato quanto queste specifiche prove sono variate. Confronta il vincitore con quella soglia, non con zero: su barre giornaliere reali, la migliore di otto incroci di medie mobili che segna 0,59 contro una soglia di selezione di 0,70 significa *nessuna evidenza di vantaggio*, cosa che il solo massimo avrebbe nascosto.

Restituisce anche la **probabilità di overfitting del backtest** (PBO) della griglia: le curve di equity delle prove sono tagliate in 16 blocchi, ogni metà è usata una volta come insieme in-sample e una come out-of-sample, e la PBO è la quota di divisioni in cui il vincitore in-sample si classifica nella metà inferiore out-of-sample. La scheda [Compare](#quant) di Quant calcola la stessa cifra sulle esecuzioni salvate.

### Optimizer

Prendi un'esecuzione terminata e **varia i suoi parametri**: lunghezze e soglie degli indicatori per lato, stop (stop dinamico incluso), sizing, costi, limiti di portafoglio, impostazioni della griglia, e quali giorni della settimana escludere (ogni sottoinsieme è provato). Ogni parametro ha un da / a / passo, e l'intestazione conta le varianti mentre le allarghi, con un tetto perché una griglia resti finita.

- **Prima che parta**, stima il costo da ciò che le esecuzioni passate hanno misurato sulla tua macchina: millisecondi per variante, worker, tempo totale. Puoi fermarti in qualsiasi momento e mantenere ciò che è stato calcolato.
- **Classifica** sulla metrica che scegli (Sharpe, Sortino, rendimento, P&L netto, profit factor, win rate, expectancy, trade medio, max drawdown, operazioni); qualsiasi colonna riordina dopo. Con una divisione out-of-sample, ogni cifra in classifica è quella **in-sample**, e il rendimento out-of-sample è mostrato ma mai classificato: un vincitore scelto su di esso lo avrebbe visto.
- **Analisi** mostra la dispersione della metrica scelta su ogni variante: peggiore, media, migliore, e quante sono risultate positive. Un singolo buon numero vale poco se i suoi vicini sono terribili. Per ogni parametro, mostra la media ottenuta da ciascuno dei suoi valori e il suo migliore: un parametro le cui barre hanno tutte la stessa altezza non ha contato.
- **Nuvola 3D** disegna un punto per variante su tre assi a tua scelta (una metrica o un parametro dello sweep), colorato in profitto, in perdita o in pari. Trascina per ruotare, rotella per lo zoom, restringi ogni asse con il suo cursore, e clicca un punto per aprire quella variante.
- **Haircut per test multipli**: misurato sulle candele all'anno che i dati hanno davvero (un mercato 24/7 ha circa cinque volte più candele orarie di un'azione), il miglior Sharpe è mostrato contro la **soglia di selezione**, lo Sharpe che la migliore di altrettante strategie *senza valore* ci si aspetterebbe raggiungere. Sotto la soglia, provare così tante varianti basta a spiegare il vincitore.
- Clicca una variante per leggere il suo **backtest completo**, riprodotto dalle sue stesse impostazioni. Nulla è salvato finché non lo **conservi** nella cronologia.

### Divisione out-of-sample

Dividi i dati in una testa **in-sample** e una coda **out-of-sample**; la strategia gira su entrambe e i due blocchi di statistiche (rendimento, profit factor, win rate, max drawdown, operazioni) sono mostrati affiancati. Un grande divario tra le colonne è un segno di overfitting.

### Avvia come bot {#run-as-robot}

*Un'esecuzione terminata, lasciata correre in avanti.* **Avvia come bot** su un risultato, o **Automatizza** su una strategia salvata nella finestra **Strategie**, apre la procedura guidata di [Bot di trading](/it/modules/robots), dove si impostano strumenti, conto, capitale, protezioni, pianificazione e notifiche. Le sessioni paper ora vivono lì, con i loro dati, permessi e canali; un vecchio link paper apre la pagina del bot.

Un bot gira il normale motore del backtest, alle sue condizioni:

- **Solo i segnali sono congelati.** Entrate, uscite, stop e target della strategia sono conservati com'erano eseguiti; modificare poi la strategia non cambia nulla nel bot finché non lo aggiorni. Il denaro è del bot: la sua allocazione, la quota per posizione, la leva e le entrate per posizione (una sola su un conto broker). Le sue esclusioni sostituiscono la finestra di trading della strategia. Fee, spread, slippage e funding sono lasciati al broker, e il tick size, il valore del punto e il passo di dimensione vengono dal venue.
- **I propri strumenti.** Il passo *Strumenti* della procedura guidata sceglie cosa opera il bot, ciascuno con la sua fonte di dati, che si può cambiare in seguito.
- **Parte adesso, non nel passato.** Un bot a segnali agisce solo sull'ultima candela chiusa: ciò che la finestra mostra prima non è mai registrato né segnalato, e le posizioni che prende sono portate avanti così come sono state eseguite. Un bot a griglia o DCA semina il suo book dalla finestra una volta, riassunto in un singolo evento.
- **Sull'orologio della strategia.** Il bot gira a ogni chiusura del timeframe della sua strategia e decide sulla candela appena chiusa. **Scarica la candela che aspetta**, una volta chiusa; un'esecuzione che non trova nuove candele non costa nulla. La pianificazione impostata nella procedura guidata programma un **rapporto di stato**, non le esecuzioni.
- **Prima esecuzione alla creazione.** Il bot gira subito, in una finestra che segue il download del suo storico (*Esegui in background* per chiuderla). Su un conto broker, la stessa finestra offre poi di *Armarlo*.
- **Esclusioni**: giorni interi, fasce orarie e intervalli di date nel fuso orario del bot, in cui non apre nulla e continua a gestire le sue uscite. Con *Uscire dal mercato*, annulla anche i suoi ordini e chiude le sue posizioni quando un periodo inizia.
- I suoi stop, target e limit sono osservati [sul prezzo live](#paper-live) tra una chiusura e l'altra.

### Risultati

- Statistiche principali: rendimento (vs **buy & hold**), PnL netto e fee, win rate, profit factor, expectancy, max drawdown, Sharpe/Sortino. Su un portafoglio, il buy & hold è un paniere equipesato dei suoi asset.
- **Avvisi** sopra i risultati dicono ciò che i numeri nascondono: nessuna operazione aperta (con cosa controllare), meno di 30 operazioni, operazioni che durano circa una barra, un'esecuzione senza costi, una coda out-of-sample senza operazioni.
- **Buchi nei dati.** Nessuna operazione è portata attraverso un tratto di candele mancanti: un'operazione tagliata da uno di essi è lasciata fuori dai risultati, contata ed elencata (*Mostra le operazioni escluse*). Ogni buco dice se non è ancora scaricato, in download, o senza dati presso il provider, e *Scarica i dati mancanti* mette in coda i download dal risultato.
- **Curva di equity** sovrapposta al prezzo con marcatori di ingresso/uscita.
- Un **riepilogo di performance** completo (profitto/perdita lordi, payoff ratio, maggior vincita/perdita, max vincite/perdite consecutive, barre medie in operazione…) e l'**elenco completo delle operazioni** con **MAE/MFE** per operazione (peggior perdita aperta / miglior profitto aperto mentre era in operazione), filtrabile, e motivi di uscita (segnale svanito, segnale di uscita, stop-loss, stop dinamico, take-profit, invertita, reset griglia, finestra chiusa, fine dati).
- **Insights** su un'esecuzione salvata legge le sue operazioni in cerca di schemi su cui vale la pena agire, vedi [Insights](/it/modules/journal#insights).
- **Cronologia** conserva ogni esecuzione da sola, le ultime 300; un'esecuzione che metti tra i preferiti, o a cui dai un nome con *Salva risultati*, non viene mai eliminata. La finestra **Cronologia** cerca per simbolo o nome, mostra *Tutte* o *Preferite*, e per ogni esecuzione offre *Carica impostazioni*, *Report*, preferito ed eliminazione, più *Svuota cronologia*. Il menu **Report** di un'esecuzione terminata la esporta per intero, per lato e per asset: un **PDF** con ogni grafico (*Stampa / PDF* apre la pagina del report da stampare con il browser), o **Markdown** con le sole cifre (*Scarica .md*). Nessuno dei due contiene l'elenco delle operazioni; il file prende il nome della strategia e del momento dell'esportazione.

## Quant Tools {#quant}

Analisi sui tuoi dataset, sui tuoi backtest salvati e, per i derivati, direttamente da un provider. Le schede sono in sei gruppi.

Quali schede richiedono cosa:

- **Asset** e **Multi-asset** leggono i dataset di [Historical Data](#histdata) salvati. **Cerca un simbolo live** nel selettore ne salva uno all'istante, come in [Backtest](#backtest).
- **Strategy** legge le esecuzioni di [Backtest](#backtest) salvate.
- **Sizing** e **Calculators** prendono numeri che digiti (il volatility targeting legge anche un dataset).
- **Derivatives** legge un [connector](/it/config/connectors) Interactive Brokers o Massive concesso a Quant.

### Asset

Un dataset e una finestra temporale, condivisi da ogni scheda del gruppo.

- **Risk**: volatilità storica annualizzata, max drawdown, **Value at Risk** e **Conditional VaR** alla tua confidenza. La coda oltre il VaR è stimata in tre modi (normale, Cornish-Fisher, un fit di Pareto generalizzata delle peggiori perdite). Una tabella elenca i peggiori drawdown con profondità, date, e le barre impiegate per raggiungere il minimo e per recuperare, dato che una sola cifra di max drawdown nasconde quanto ci è voluto per colmare la buca.
- **Statistics**: che tipo di serie è.
  - Distribuzione contro una normale con la stessa media e volatilità: skew, curtosi in eccesso, un grafico QQ.
  - Dipendenza seriale: autocorrelazione dei rendimenti e dei rendimenti assoluti, con p-value di Ljung-Box. I rendimenti raramente ne mostrano, i rendimenti assoluti di solito sì: è il volatility clustering.
  - Trend o mean reversion: Hurst (R/S e DFA), variance ratio per orizzonte, e l'half-life del prezzo.
  - Stazionarietà: ADF e KPSS, letti insieme.
  - Se lo Sharpe ratio è distinguibile dalla fortuna: t-stat, Sharpe probabilistico, lunghezza minima del track record.
- **Volatility**:
  - Cinque stimatori sulle stesse barre. Close-to-close usa solo le chiusure; Parkinson, Garman-Klass, Rogers-Satchell e Yang-Zhang leggono anche il range della barra.
  - I loro percorsi rolling.
  - Un **cono di volatilità** che dice se la lettura di oggi è alta o bassa per il suo orizzonte.
  - Una previsione **GARCH(1,1)** con la sua persistenza e half-life degli shock.
- **Regimes**:
  - Un modello di Markov nascosto gaussiano divide i rendimenti in 2-4 stati, dal più calmo, e ombreggia il grafico dei prezzi per lo stato più probabile.
  - Rendimento, volatilità, tempo trascorso e permanenza tipica di ogni stato.
  - Le probabilità di transizione, e in quale stato è più probabile che sia il mercato adesso.
- **Events**: scegli una condizione (gap, grande chiusura, incrocio SMA o RSI, nuovo massimo o minimo a N barre, serie, picco di volume) e guarda cosa ha fatto il mercato dopo.
  - Rendimenti forward a più orizzonti contro la baseline incondizionata sulle stesse barre, con un p-value per orizzonte.
  - Il percorso medio intorno all'evento.
- **Seasonality**:
  - Una heatmap mese × giorno della settimana di rendimento medio, volatilità, range della barra o volume, più strisce per mese, giorno della settimana e (solo intraday) ora.
  - Ogni cella mostra il suo numero di campioni e il win rate. L'orologio orario è **UTC**.

### Multi-asset

Due o più dataset con lo stesso timeframe.

- **Portfolio**: matrice di correlazione, **frontiera efficiente** (una nuvola di allocazioni casuali; clicca il punto max-Sharpe o min-volatilità per leggere i suoi pesi) e **risk parity**.
- **Pairs**:
  - Cointegrazione (Engle-Granger, e Johansen in entrambe le direzioni) e lo spread con il suo hedge ratio, z-score e half-life.
  - Correlazione e beta rolling.
  - Correlazione lead-lag e causalità di Granger, per vedere se una serie si muove prima.
- **Basket**:
  - **PCA**: quante scommesse indipendenti contiene davvero il basket.
  - Un **dendrogramma** di correlazione: chi si muove insieme.
  - Un'allocazione **hierarchical risk parity**.
  - Una tabella di forza relativa a 1, 3, 6 e 12 mesi.
  - Uno stress test che mantiene una ponderazione attraverso ogni crisi passata che i dati coprono (2008, 2020, 2022 e altre).
- **Regression**:
  - I rendimenti di un asset su uno o più dataset di fattori (un indice, obbligazioni, oro, un settore).
  - Alpha con il suo t-stat, beta di ogni fattore, R², tracking error e information ratio.
  - Up/down capture e un beta rolling.

Mescolare classi di asset va bene, anche provider diversi: le barre sono abbinate per il **periodo** a cui appartengono, non per il timestamp con cui il provider le ha marcate. Una candela crypto giornaliera apre alle 00:00 UTC e una azionaria USA all'inizio della sessione di New York, ed entrambe sono lo stesso giorno. Ne seguono due cose, e il pannello dice quale si è applicata:

- Un basket che mescola un mercato 24/7 con uno a orario di borsa è misurato **settimanalmente**. Allineato giornalmente, il movimento di weekend dell'asset continuo finirebbe sulla stessa riga del lunedì dell'altro e sottostimerebbe quanto si muovono davvero insieme.
- L'annualizzazione è **contata sull'orologio** invece che presunta: gli stessi dataset giornalieri sono 252 periodi all'anno su una borsa e 365 su un mercato 24/7.

I dataset intraday sono l'eccezione: barre 4h ancorate a una sessione di trading e barre 4h ancorate all'orologio distano 90 minuti, quindi un basket intraday con provider misti viene rifiutato invece che approssimato. Usa dataset giornalieri, o un solo provider per l'intero basket.

### Strategy

Esecuzioni di backtest salvate. Ogni esecuzione viene riprodotta sul server per rigenerare le sue operazioni esatte.

- **Monte Carlo**: ricampiona le operazioni di un'esecuzione migliaia di volte (una per una, o a blocchi per tenere insieme le serie).
  - **Bande percentili** sul percorso dell'equity, equity finale e max drawdown.
  - La probabilità di finire in perdita.
  - Un **risk of ruin**: la quota di percorsi la cui equity è mai scesa a una soglia che imposti.
  - La vera curva di equity disegnata sopra.
- **Trades**: quanto valgono le operazioni per unità di rischio.
  - Expectancy in valuta e in **R**, la distribuzione dei multipli R, e **SQN** (al massimo su 100 operazioni, con la graduazione di Van Tharp).
  - Lo scatter **MAE/MFE**: quanto calore hanno preso le vincite, quanto lontano sono andate prima le perdite.
  - 1R è lo stop quando l'esecuzione ha uno stop percentuale, altrimenti la perdita media, e la pagina dice quale. Le esecuzioni Grid e DCA non registrano MAE/MFE, quindi lo scatter è omesso per loro.
- **Compare**: da 2 a 20 esecuzioni sulle loro date comuni.
  - Curve di equity ribasate, una tabella di rendimento, volatilità, Sharpe e drawdown, e la correlazione dei loro rendimenti.
  - Lo **Sharpe deflazionato** dell'esecuzione migliore, con le altre contate come le prove da cui è stata scelta.
  - La **probabilità di overfitting del backtest** (PBO, per cross-validation combinatoriale simmetrica su 8-16 blocchi). Una PBO sopra il 50% significa che il vincitore in-sample di solito finisce nella metà inferiore out-of-sample.

### Sizing

- **Dimensione della posizione**: dal tuo stack, ingresso, stop e rischio (percentuale o fisso), la **dimensione, nozionale, margine, esposizione e reward:risk**. Può **suggerire stop** da un dataset (volatilità, ATR, swing) e compilare l'ingresso dall'ultima chiusura.
- **Kelly**: la frazione di Kelly da win rate e payoff, con mezzo e quarto di Kelly. Il Kelly pieno massimizza la crescita di lungo periodo ma oscilla molto; la maggior parte dei trader dimensiona a metà o a un quarto.
- **Vol targeting**:
  - Mantieni volatilità target ÷ volatilità stimata dell'asset, con la stima rolling o EWMA, con tetto a una leva massima.
  - Ogni barra è dimensionata sulla stima nota prima di essa, quindi non c'è look-ahead.
  - Mostra il peso e le unità da detenere ora per la tua equity, e il track scalato contro il tenere l'asset piatto.
- **Risk of ruin**: la probabilità che un win rate, un payoff e un rischio per operazione raggiungano un dato drawdown, con un importo fisso o una frazione fissa rischiata per operazione. Tre risposte:
  - Le forme chiuse: Vince, per un importo fisso; il bound di Cramér-Lundberg, per entrambi i dimensionamenti.
  - Una simulazione sul numero di operazioni che imposti, con il suo errore standard e la curva di rovina per numero di operazioni.

### Calculators

- **Options**: prezzo e greche di Black-Scholes-Merton (vega e rho per punto, theta per giorno), un albero binomiale per l'esercizio americano con il premio di esercizio anticipato, e la **volatilità implicita** di un prezzo quotato.
- **Futures basis**: da un prezzo spot e uno future, il basis, il carry che implica all'anno, il repo implicito, il fair value al tuo tasso e rendimento, e il roll yield al contratto successivo.
- **Compounding**:
  - Dove portano un capitale e un rendimento per periodo, con contributi.
  - Il rendimento necessario per raggiungere un target, e quanti periodi ci vogliono.
  - Il guadagno necessario per risalire da un drawdown.
- **Sharpe test**: per uno Sharpe quotato senza i suoi dati.
  - È distinguibile da zero, o da un benchmark?
  - Quanto lungo deve essere il record?
  - Cosa ne resta una volta contato il numero di strategie provate (Sharpe deflazionato, con skew e curtosi)?

### Derivatives

Questi leggono direttamente il provider invece di un dataset salvato, quindi richiedono un connector **Interactive Brokers** o **Massive** concesso a Quant.

Un'esecuzione sono decine di richieste al provider, scandite dal provider. La pagina mostra le richieste fatte su quelle pianificate e cosa viene prelevato. Ciò che è stato prelevato è conservato per sei ore, quindi cambiare un tasso o una regola di roll ricalcola senza chiedere di nuovo al provider.

- **Futures curve**: i contratti con scadenza di un prodotto (`ES@CME` su Interactive Brokers, `ES` su Massive), scaduti compresi.
  - La **struttura a termine** sull'ultima sessione terminata.
  - Il **roll yield** tra il front e il contratto successivo nel tempo.
  - Una serie continua di tenere il front e fare il roll, rettificata all'indietro per rapporto così da finire al prezzo di oggi, accanto a quella giuntata che salta a ogni roll.
  - Il roll è una regola di calendario: il front è il contratto più vicino con più di *N* giorni residui.
  - Con un ticker spot (ad esempio `SPX` come indice), aggiunge il basis, il carry `ln(F/S)` all'anno, il repo implicito, e il mispricing rispetto al fair value al tasso e rendimento che inserisci.
  - Le curve Massive usano il prezzo di settlement di ogni sessione.
- **IV surface**: la catena di opzioni di un sottostante.
  - Alcune scadenze distribuite tra i giorni minimo e massimo che imposti, strike out-of-the-money su ciascun lato, ogni prezzo trasformato in una volatilità implicita Black-Scholes-Merton.
  - Smile per scadenza, la **struttura a termine ATM**, **risk reversal** e **butterfly** a 25 delta, e un controllo che la varianza totale ATM non scenda mai da una scadenza alla successiva.
  - Interactive Brokers prezza ogni opzione all'ultimo punto medio orario, preso nella stessa ora del sottostante, quindi non serve un abbonamento ai dati di mercato delle opzioni. Massive prezza ciascuna alla chiusura della sessione.
  - La pagina ti dice il numero di richieste prima di iniziare: con una chiave Massive gratuita (5 al minuto) una catena richiede diversi minuti.
- **Implied vs realized** (solo Interactive Brokers): la volatilità implicita a 30 giorni del sottostante, fino a dieci anni indietro, contro la volatilità close-to-close prima e dopo ogni giorno.
  - Il **premio di volatilità**: IV meno la volatilità che è seguita.
  - **IV rank** e **percentile** su un lookback che scegli.
  - Quanto bene l'IV ha previsto la volatilità realizzata (una regressione della realizzata successiva sull'IV).
  - La correlazione delle variazioni di IV con i movimenti di prezzo.

## Opzioni {#options}

*Leggi la catena di opzioni di un sottostante, costruisci una strategia, guarda cosa può rendere e cosa vincola.* Solo per analisi: OpenTraderWorld non invia ordini su opzioni e li rifiuta su ogni conto. Una posizione aperta in opzioni può comunque essere chiusa dal libro del broker.

### Fonti

Le catene arrivano da un connettore dati abilitato per Opzioni: **Interactive Brokers**, **Massive** o **Alpaca**. Una chiave Alpaca gratuita legge il feed indicativo: le transazioni sono in ritardo di 15 minuti e bid e ask sono quotazioni modificate, cosa che la pagina segnala. Imposta il Market data feed del connettore su `sip` con un piano a pagamento per le quotazioni OPRA. Alpaca non ha opzioni su indici e classifica gli ETF sotto Azioni.

### Catena

Scegli una fonte e un sottostante, poi le scadenze e gli strike da caricare. Una chiamata legge al massimo 8 scadenze e 400 contratti. Clicca un contratto per vederne quotazione, valore, greche accanto a quelle del provider, e payoff. **Colonne** (l'ingranaggio) sceglie e ordina le colonne della catena. Accanto al sottostante, *Apri sul grafico*, *Aggiungi a una watchlist* e *Scarica* (il suo storico, in Historical Data) agiscono su di esso senza lasciare la pagina.

Le opzioni su azioni ed ETF sono prezzate come **americane**, con esercizio anticipato; quelle su indici come **europee**. Una IV vuota non è un dato mancante: la quotazione è pari o inferiore a quanto pagherebbe l'esercizio adesso, quindi nessuna volatilità può spiegarla.

### Dividendi

La catena è prezzata con i **dividendi in contanti** del tuo provider di dividendi Fundamentals: quelli annunciati, poi lo schema del titolo proiettato in avanti e segnato come proiettato. Deseleziona *Prezzo con dividendi in contanti* per digitare invece un rendimento.

### Costruttore

Parti da un modello del manuale, dalla catena o a mano. **Strategie salvate** conserva le leg sotto un nome con delle note: ricaricane una, duplicala, eliminala, o aggiungila al confronto (*Confronta*) per disegnare il suo payoff sopra quello attuale. Il payoff mostra la posizione a scadenza, a una data a tua scelta, e lungo il percorso verso la scadenza. Le leg con scadenze diverse sono lette alla prima scadenza, quelle successive prezzate dal modello, quindi i loro estremi sono stime.

- **Shift IV** sposta la volatilità di ogni leg della stessa quantità.
- **Sticky strike** mantiene la volatilità di ogni strike quando lo spot si muove. **Sticky delta** la sposta lungo lo smile della catena caricata.
- **Potere d'acquisto** è una stima Reg T basata sulla strategia. Il tuo broker potrebbe chiedere di più, e il portfolio margin funziona in modo diverso.
- **Assegnazione anticipata**: una opzione americana corta può essere assegnata in qualsiasi giorno. Il Costruttore segnala una Call corta il cui valore temporale è inferiore al prossimo dividendo, una Put corta il cui valore temporale è inferiore agli interessi sul suo strike, e qualsiasi corta in the money nell'ultima settimana. Il controllo legge il prezzo di ogni leg, quindi nessun avviso non significa nessun rischio.
- **Probabilità di profitto** è una stima del modello, non una probabilità reale. I risultati reali sono spesso inferiori.
- **Commissioni, spese e slippage non sono conteggiati**: nessun connettore li pubblica.

### Volatilità

I pannelli superficie IV e storico IV di Quant Tools. Usano Black-Scholes, quindi le loro IV possono differire leggermente da quelle della catena.

## Scanner {#scanner}

Lo Scanner osserva un elenco di strumenti a ogni barra chiusa e ti avvisa quando le tue condizioni sono vere. Non piazza mai un ordine: un riscontro rimanda al grafico. Richiede Historical Data, legge tramite i [data connector](/it/config/connectors) concessi allo Scanner e notifica sui [canali](/it/config/settings#notifications) che gli sono concessi.

### Elementi e alveari

- Un **elemento** è uno strumento su un connector a un timeframe. Aggiungi elementi dalla ricerca dei simboli, oppure importa una lista grafici o una watchlist.
- Un simbolo di una watchlist viene aggiunto solo con una corrispondenza esatta su esattamente un connector concesso allo Scanner. Gli altri sono elencati con il motivo, da aggiungere dalla ricerca.
- Un **alveare** raggruppa elementi, e un elemento può stare in più alveari. Un elemento prende il colore del suo primo alveare, a meno che non ne abbia uno proprio.
- Un alveare contiene fino a 200 elementi per impostazione predefinita (da 1 a 2000, impostabile nella scheda Alveari). Ogni elemento viene letto una volta per barra, quindi un alveare grande significa molte letture.

### Segnali

Un segnale è una condizione riutilizzabile, costruita in uno di quattro modi:

- **Segnale**: condizioni su prezzi e indicatori, le stesse usate dai backtest e dagli alert del grafico, plot Pine Script della tua libreria inclusi. Un segnale che legge uno script è valutato sulle ultime 400 barre chiuse.
- **Evento**: movimento dall'apertura (della sessione, o del giorno in un fuso orario), movimento su un numero di barre, nuovo massimo, nuovo minimo, gap, picco di volume, espansione del range. Una soglia scatta sulla barra che la supera, non su ogni barra successiva. Una finestra che inizia a sessione in corso non conosce l'apertura, quindi resta muta.
- **Pattern**: engulfing, pin bar, inside bar, outside bar, doji, hammer, shooting star, inversione a tre barre, breakout, consolidamento, massimi e minimi crescenti, massimi e minimi decrescenti. La regola esatta di ciascuno è mostrata accanto.
- **Orario**: sessioni di mercato, giorni della settimana, una finestra da/a o un'ora esatta, in un fuso orario. Da solo è una pianificazione; con altri segnali li filtra. Una barra conta all'ora in cui si è chiusa.

**Prova** esegue un segnale sulle barre salvate di un elemento e dice su quante era vero.

### Alert

Un alert scansiona un elemento o un alveare con uno o più segnali, e ogni segnale deve essere vero sulla stessa barra chiusa. Per un OR, crea due alert.

- **Notifica**: un riepilogo per esecuzione, o un messaggio per riscontro. Un **intervallo di pausa** blocca un secondo riscontro sullo stesso elemento per quel numero di minuti.
- **Canali**: nessuno scelto significa tutti i canali concessi allo Scanner. La notifica nell'app arriva sempre.
- **Esegui ora** scansiona subito l'ultima barra chiusa di ogni elemento. I nuovi riscontri vengono registrati e inviati ai canali dell'alert, anche se è disattivato. L'intervallo di pausa si applica, e la scansione pianificata non li ripete.
- Un riscontro è registrato una volta per alert, elemento e barra, conservato 90 giorni ed elencato in **Riscontri** con i suoi valori e un link al grafico.
- Un problema (alveare eliminato, alveare oltre il suo limite, un elemento che non si riesce a leggere) è mostrato sull'alert e notificato una volta, poi un'altra volta quando si risolve.

La scansione gira ogni minuto. Un elemento viene letto solo quando una nuova barra si è chiusa dopo l'ultima vista: dal suo dataset salvato quando è aggiornato, altrimenti con una piccola richiesta tramite il suo connector.

### Bacheca

La **Bacheca** contiene bacheche con nome, mostrate come schede, e si carica solo quella aperta. Una bacheca è un insieme di viste, e una vista mostra un alveare come **griglia**, **nido d'ape** o piccoli grafici a **linee** (i primi 48 elementi).

- **Colora per**: variazione sulla barra, variazione dall'apertura, volume rispetto alla sua media, quanto è recente l'ultimo riscontro, o se un segnale è acceso.
- **Ordina per** ordina gli elementi, e **Solo riscontri** nasconde quelli che non hanno dato riscontri.
- **Live** segue il prezzo live finché la pagina è aperta, fino a 100 elementi per bacheca. Oltre, e per gli elementi il cui connector non può trasmettere in streaming, i valori restano sull'ultima barra chiusa e la bacheca lo dice.

In [modalità demo](/it/guide/demo), gli alert e le impostazioni sono in sola lettura, il live è disattivato e gli elementi sono limitati ai dataset salvati.

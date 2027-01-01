# Charts {#histviz}

Visualizza su un grafico qualsiasi strumento servito dai tuoi [connector](/it/config/connectors), scaricato o no. Le barre già salvate vengono lette dal tuo database e si recuperano solo quelle mancanti. Nulla viene salvato se non lo chiedi.

Charts richiede che il modulo [Historical Data](/it/modules/market-data#histdata) sia installato.

## Trovare uno strumento

Fai clic sul **simbolo in alto a sinistra di un grafico**. Una sola ricerca copre tutti i connector concessi a Charts, e ogni risultato indica il suo. Nella stessa finestra puoi filtrare per tipo di asset e selezionare o deselezionare i connector. Senza ricerca, elenca gli strumenti recenti e salvati.

- **Apri un file sul grafico** (il pulsante di caricamento) mostra un file di barre tramite il modulo di [importazione](/it/modules/market-data#import). Dura per la sessione, a meno che tu non spunti *Conserva in Dati storici*.
- **Future su Interactive Brokers**: la **serie continua** (`MNQ@CME`) è elencata prima delle scadenze datate. Su un contratto datato, le barre precedenti al suo passaggio a scadenza principale vengono dalla serie continua, spostate della differenza di prezzo tra i due. Il grafico segna dove finiscono (*Continuo*).

## Workspace {#workspaces}

Un workspace è una griglia di grafici, da 1x1 a 3x4. Scegli righe e colonne nella barra degli strumenti, trascina i separatori per ridimensionare, ingrandisci un grafico, o usa **Organizza** per scambiarne due. Ogni grafico ha il proprio strumento, timeframe, tipo e indicatori.

- **Il salvataggio** è manuale: *Salva* (<kbd>Ctrl/⌘+S</kbd>), *Salva come nuovo workspace* e *Torna all'ultimo salvataggio*. Vieni avvisato prima di uscire con modifiche non salvate.
- **Sincronizza mirino**: *Disattivato*, *Verticale* (tempo), *Orizzontale* (prezzo) o *Entrambi*.
- **Gruppi collegati**: dai lo stesso colore ai grafici con il loro pulsante di collegamento e condividono simbolo e mirino, e anche il periodo visibile se sono sullo stesso timeframe.
- **Orologi**: *Aggiungi un fuso orario*, dall'orologio nella barra in basso.

## L'elenco degli strumenti {#rail}

L'elenco a sinistra contiene due tipi di liste. Fai clic su una riga per aprirla nel grafico attivo, o trascinala su un altro.

- **Elenchi del grafico**, creati con `+`, e i tuoi strumenti **Recenti**.
- **Le liste del modulo Watchlists**, qui in sola lettura. Modificarne una ne crea una copia tra gli elenchi del grafico. *Copia questo elenco nelle Watchlist* fa il contrario. Una riga quotata da un connector si visualizza solo su quello stesso connector.

## Caricare la storia

Un grafico si apre sulle **ultime 1500 barre**. Il pulsante sul bordo sinistro carica quelle più vecchie, e nulla di più vecchio viene richiesto finché non fai clic.

- **Timeframe**: il menu elenca tutti quelli serviti dal connector. Scrivine un altro (`7m`, `3D`) per crearne uno personalizzato. Clic destro su un timeframe, o <kbd>F</kbd> al passaggio, per aggiungerlo ai **Preferiti**.
- **Mercato chiuso**: un grafico intraday mostra l'ultima sessione.
- **Cache**: le barre caricate restano nel browser, vedi [Cache dei grafici](/it/config/settings#chart-cache).

## Streaming live {#live}

Il grafico va live da solo quando il connector lo permette. Il controllo live mostra lo stato della connessione e il ritardo, e avvia o ferma il feed. Le barre live non vengono salvate, a meno che lo strumento sia salvato: in quel caso le barre chiuse si aggiungono al suo dataset.

- I grafici sullo stesso conto condividono una sola connessione al provider.
- Se un provider ha più connector, scegli quale usare nel controllo live.
- Cosa trasmette ogni provider è in [Streaming live](/it/config/connectors#live-streaming).

### Feed live con polling {#polled-live}

Ai provider senza feed live (Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com, sorgenti HTTP personalizzate) si chiedono le ultime barre a intervalli fissi. Il controllo live mostra allora *interrogato ogni 15 s*.

L'intervallo è l'impostazione del connector *Live poll interval (s)*: 15 per impostazione predefinita, da 5 a 3600. Ogni interrogazione è una richiesta per strumento sullo schermo e conta nel limite di richieste del connector; esaurito il limite, il polling si ferma finché non si azzera. La chiave gratuita di Alpha Vantage consente 25 richieste al giorno, quindi dura pochi minuti.

### Quando il live non parte

| Messaggio | Causa | Cosa fare |
|---|---|---|
| *Credenziali* / *Piano* | Credenziali errate, o un piano senza dati live (una chiave Massive gratuita scarica solo lo storico) | Correggi il connector, poi *Riprova* |
| *Abbonamento* | Il tuo conto non ha i dati live di questo strumento (Alpaca gratuito copre IEX, non SIP o OPRA) | Aggiungi l'abbonamento presso il provider, o scegli un altro strumento |
| *Simbolo* | Il feed live non conosce questo simbolo | Controlla il ticker |
| *Posto occupato* | Un altro programma usa l'unica connessione live del conto | Chiudilo; il grafico riprova da solo |
| *Non supportato* | Questo timeframe o tipo di asset non viene trasmesso | Scegli un timeframe elencato dal controllo |
| *Connettore non autorizzato per il grafico* | Charts non può usare questo connector | Concedilo dal link nel messaggio |
| *Linee dati di mercato* quasi tutte in uso | Interactive Brokers limita quanti simboli si trasmettono insieme | Chiudi un grafico o ferma un feed live |
| *Connessione* | La connessione è caduta | Nulla, si riconnette da sola |

## Tipi di grafico e impostazioni

- **Tipi**: candele, candele vuote, candele di volume, barre OHLC, massimo-minimo, colonne, linea, linea con marcatori, linea a gradini, area, area HLC, linea di base, Heikin Ashi, Renko, range, line break, Kagi, point & figure.
- **Indicatori**: sul prezzo o in un pannello proprio. Nascondi, imposta o rimuovi un indicatore dalla sua riga nell'intestazione del grafico, che ne mostra anche il valore sotto il cursore.
- **Muoversi**: trascina per spostarti, rotellina per lo zoom. La barra dei periodi sotto il grafico va da `1D` a `All`.
- **Pannelli**: trascina un bordo per ridimensionare, doppio clic per ripristinarlo, riordina con *Sposta pannello su* e *Sposta pannello giù*.
- **I modelli di grafico** salvano indicatori e disposizione con un nome, da applicare ad altri grafici.
- **I prezzi molto piccoli** si scrivono `0.0₅4549`: la cifra piccola è il numero di zeri.

L'ingranaggio di ogni grafico apre le sue impostazioni, con *Applica a tutti i grafici*:

| Scheda | Cosa imposti |
|---|---|
| *Simbolo*, *Scale*, *Sfondo* | Colori, scala lineare o logaritmica, lato della scala, griglia, separatori dei giorni, chiusura precedente, mirino, tooltip, linea ed etichetta dell'ultimo prezzo, conto alla rovescia alla chiusura della barra, linee bid e ask (grafici live, se il provider le trasmette) |
| *Trading* | Come si disegnano posizioni, ordini ed eseguiti, vedi [Sul grafico](/it/config/trading#sul-grafico) |
| *Dati* | **Salvataggio automatico dei dati**: salva ogni strumento la prima volta che lo apri. Disattivato per impostazione predefinita |

## Confrontare due strumenti

Aggiungi un secondo strumento a un grafico e scegli come leggere i due:

- **Variazione percentuale**: entrambi partono da zero a sinistra della finestra.
- **Rapporto**: il primo diviso per il secondo, a partire da 100. Sale quando il primo va meglio.

## Salvare il grafico

- **Come immagine**: un PNG del grafico così come appare.
- **Come pagina**: un file HTML con l'immagine, le barre, lo strumento, il periodo e gli indicatori. Si apre offline. Nulla viene caricato online.

Tipo, indicatori e disegni vengono salvati per strumento sul server poco dopo ogni modifica. Li ritrovi in qualsiasi grafico, workspace o browser.

## Indicatori personalizzati sul grafico {#custom-indicators-on-the-chart}

La finestra degli indicatori ha quattro schede: **Catalogo**, **Personalizzato**, **Pine Script** e **Serie di dati**.

Gli indicatori della scheda **Personalizzato** condividono la libreria con [Backtest](/it/modules/market-data#strategies-and-custom-indicators). Creane uno qui o scegline uno esistente, poi decidi se va sul prezzo o in un pannello proprio. La sua sorgente può essere un prezzo, un altro indicatore, una formula o una [serie di dati](#data-series) (per esempio `@close / @cpi`). Per una variazione o una volatilità calcolata su una serie di dati, imposta **Tra i valori** su *Solo nuovi valori*. Eliminare un indicatore dalla libreria lo rimuove da tutti i grafici e i modelli.

**Pine Script**: incolla un indicatore v5 o v6.

- Servono `//@version=5` o `6` e `indicator()`. `strategy()` e `library()` vengono rifiutati.
- Non supportati: `request.*`, `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*`, `strategy.*`. Un plot che ne ha bisogno è un errore; altrove viene saltato con un avviso.
- `alert()` e `alertcondition()` vengono saltati: imposta un [alert](#alerts) sul plot.
- Qualsiasi plot può fare da condizione in un [backtest](/it/modules/market-data#backtest).

**Future**: dimensione del tick, valore del punto e valuta vengono compilati dal database di [QuantConnect Lean](https://github.com/QuantConnect/Lean) (Apache 2.0) quando li lasci vuoti. Se un contratto è quotato su più borse, metti la borsa nel ticker (`ES@CME`). I margini non vengono compilati.

## Serie di dati sul grafico {#data-series}

La scheda **Serie di dati** elenca le serie salvate in [Fondamentali](/it/modules/fundamentals#macro): FRED, la BCE, una [sorgente di valori](/it/modules/market-data#value-series) o un file importato. Una serie è disegnata a gradini, in un pannello proprio o sopra le candele: ogni valore resta fino al successivo.

**Posizionata a** stabilisce dove inizia un valore:

- **Pubblicazione** (predefinito): il giorno in cui è stato pubblicato, o la fine del suo periodo se la sorgente non indica una data di pubblicazione. Il CPI di gennaio appare a febbraio.
- **Inizio periodo**: il primo giorno del suo periodo, quindi prima che fosse noto.

## Strumenti di disegno

La barra a sinistra del grafico contiene: linea di tendenza, linea orizzontale e verticale, raggio orizzontale, canale parallelo, rettangolo, ritracciamento ed estensione di Fibonacci, testo, fumetto, posizione long e short (ingresso, target, stop e R:R) e un righello (prezzo, percentuale, barre, tempo).

- Trascina le maniglie per modificare. Il **magnete** le aggancia a open, high, low o close di una barra.
- **I modelli di stile** salvano uno stile da riusare. Uno può essere il predefinito per i nuovi disegni.
- <kbd>Ctrl/⌘+C</kbd> e <kbd>Ctrl/⌘+V</kbd> copiano un disegno, anche su un altro strumento. <kbd>Ctrl/⌘+D</kbd> lo duplica. <kbd>Ctrl/⌘+Z</kbd> annulla l'ultimo disegno o ordine del backtest rapido.
- Un disegno appartiene allo strumento: appare su ogni timeframe e ogni grafico di quel simbolo.

### L'elenco degli oggetti

Elenca tutti i disegni dello strumento, con il loro prezzo. Da lì puoi nasconderli, bloccarli, eliminarli o riordinarli; l'ordine decide quale sta sopra.

## Scorciatoie IA {#ai-shortcuts}

Una scorciatoia è un prompt che salvi una volta ed esegui su qualsiasi grafico. La risposta del modello viene disegnata sul grafico invece di essere scritta come testo. Serve un provider configurato nel [modulo Agent](/it/modules/agent#aggiungi-un-provider).

Fai clic sul pulsante con le scintille accanto a **Indicatori** nella barra del grafico, poi **Gestisci…** → **Nuova scorciatoia**.

| Campo | Cosa fa |
|---|---|
| **Prompt** | Cosa cercare, ad es. *i supporti e le resistenze chiave delle ultime 200 barre*. |
| **Output** | **Livelli**: prezzi, come linee o raggi orizzontali. **Punti**: punti a un'ora e a un prezzo. **Previsione**: candele dopo l'ultima barra, che sono un'ipotesi del modello. **Disegni**: solo gli strumenti che spunti (linea di tendenza, canale, rettangolo, Fibonacci, testo…). |
| **Barre inviate** | Da 10 a 5000, 200 per impostazione predefinita. Se il grafico ne ha di meno, le completa il dataset salvato. Più barre costano più token, e il provider restituisce un errore se superano il limite del modello. |
| **Invia indicatori** | Invia anche i valori degli indicatori visibili sul grafico. Disattivato per impostazione predefinita. |
| **Provider**, **Modello** | Se non li cambi, il provider dell'agente e il suo modello predefinito. |
| **Competenza** | Una delle competenze dell'agente, o un tuo testo, aggiunta alle istruzioni. |
| **Ragionamento**, **Token max** | Quanto ragiona il modello e quanto può scrivere al massimo. Il ragionamento conta nei token di output. |

Per eseguire una scorciatoia, apri il menu e fai clic su di essa. Il menu mostra il tempo trascorso e un pulsante **Annulla**; un'esecuzione si ferma da sola dopo 10 minuti. Poi mostra la durata, i token e, se il provider lo indica, il costo.

- Il risultato è fatto di disegni normali: nascondili, bloccali o eliminali uno per uno nell'[elenco degli oggetti](#l-elenco-degli-oggetti). **Rimuovi disegni IA** elimina quelli su questo strumento e lascia i tuoi.
- Una seconda esecuzione si aggiunge alla prima, non la sostituisce.
- Una risposta disegna al massimo 50 oggetti, o 500 candele per una previsione.
- Il modello riceve il tuo prompt, la competenza, lo strumento, le barre e gli indicatori se li invii. Non ha strumenti operativi, quindi non può leggere gli altri moduli né inviare un ordine.
- *Answer cut at max tokens*: aumenta **Token max** o riduci **Ragionamento**. I token già usati vengono comunque fatturati.
- Le chiamate sono contate in **Impostazioni → Frequenza API**, non nel **Consumo** dell'agente.

## Alert {#alerts}

Un alert sorveglia lo strumento e ti avvisa quando la sua condizione si verifica, nell'app e sui [canali](/it/config/settings#notifications) che scegli (tutti per impostazione predefinita).

Creane uno dalla finestra degli alert, da una linea orizzontale o dal `+` sulla scala dei prezzi. Il `+` sulla scala del tempo crea un alert *all'ora*, che scatta una volta a quell'ora.

**Condizione**: due valori e come si incontrano. Un valore è un prezzo, un volume, un indicatore, un plot Pine Script, una metrica o un numero fisso.

| Condizione | Scatta quando |
|---|---|
| *Incrocia al rialzo*, *incrocia al ribasso*, *incrocia* | il primo valore attraversa il secondo. Non scatta se l'ha già superato |
| *Chiude sopra*, *chiude sotto* | una barra chiude oltre il livello, e di nuovo a ogni barra che lo fa |

Esempi: *SMA 9 incrocia al rialzo SMA 21*, *variazione su 5 barre sopra il 3 %*, *volume relativo (20) sopra 2*.

**Dove viene sorvegliato**:

| Modalità | Funziona ad app chiusa | Legge |
|---|---|---|
| *Live, app aperta* (predefinita quando il provider trasmette lo strumento) | No | il feed live |
| *Background live* | Sì | il feed live. Usa uno degli stream del provider |
| *In background* | Sì | le barre chiuse, quindi può scattare fino a una barra in ritardo |

- Un Pine Script viene sempre letto alla chiusura della barra. Un plot che legge oltre la sua barra viene rifiutato.
- Gli indicatori vengono letti sul timeframe del grafico.
- **Con che frequenza**: una volta, ogni volta, una volta per chiusura di barra, per tempo di attesa o per sessione di mercato. La data di scadenza è facoltativa.

**Tutti gli avvisi** li elenca per tutti gli strumenti, con l'ultima volta che ciascuno è scattato e il motivo quando uno non può funzionare. Da lì puoi modificarli, metterli in pausa, riarmarli o eliminarli. Gli alert attivi sono segnati anche sulle scale; fai clic su un segno per aprirlo.

### Trade su alert {#trade-on-alert}

Spunta *Send an order to a broker account when this alert fires* per entrare in posizione, o per uscire da quella che hai. La dimensione è in *Units*, *Amount* o *Risk*. Ingresso, stop loss e take profit sono distanze: *Amount*, *% of price*, *Ticks* o *ATR 14*.

Controlla l'ordine con **Preview**, poi armalo con **Arm**. Parte una volta e aspetta di essere riarmato. I requisiti del conto e i rifiuti sono in [Trade su alert](/it/config/trading#trade-on-alert).

## Broker book {#broker-book}

Sincronizza un [conto broker](/it/config/brokers) e il grafico mostra una linea per ogni posizione aperta, al suo prezzo medio, e per ogni ordine in attesa. Una posizione senza prezzo medio non ha linea.

È in sola lettura e si aggiorna quando premi *Sincronizza*. Con il trading attivo sul conto puoi anche spostare, annullare e chiudere dal grafico: vedi [Fare trading dal grafico](/it/config/trading), che copre il pannello ordini, l'[interruttore di emergenza](/it/config/trading#risk-limits) e le [guardie](/it/config/trading#guards).

**Indicatori di ingresso e uscita** (impostazioni del grafico, scheda *Trading*, disattivato per impostazione predefinita) mostra i tuoi eseguiti degli ultimi 30 giorni, 7 su Interactive Brokers.

## Backtest rapido {#quick-backtest}

Fai trading su un grafico a mano, senza inviare ordini. Attivalo con il pulsante del fulmine, poi **fai clic sul grafico per aprire una posizione e di nuovo per chiuderla**. Tieni premuto per scegliere lato e dimensione, e fai clic sulla freccia di un marcatore per invertirlo.

- La sessione copre tutti i grafici del workspace, e le sue cifre sono il loro totale.
- La dimensione è in unità, contratti (per il valore del punto) o nozionale.
- La barra sotto il workspace mostra il risultato, **Annulla** e **Azzera**. Espandila per le schede **Operazioni**, **Statistiche** e **Performance**.
- R è misurato sulla peggior perdita aperta di ogni operazione, dato che non c'è uno stop.
- La sessione dura finché non la chiudi o lasci la pagina. Non viene mai aggiunta al [Trading Journal](/it/modules/journal).

Il pulsante **Backtest** apre lo strumento in [Backtest](/it/modules/market-data#backtest), salvandolo prima se serve.

## Quando mancano dati

Un avviso sopra il grafico indica il motivo. Le barre arrivate restano sullo schermo.

| Motivo | Cosa è successo |
|---|---|
| **auth** | La credenziale del connector manca o è rifiutata. |
| **quota** | Il connector ha raggiunto il proprio [limite di richieste](/it/config/connectors#request-limits). |
| **rate_limit** | Il provider ha rallentato la richiesta. |
| **symbol** | Il provider non conosce questo ticker. |
| **depth** | Il provider non serve uno storico così vecchio su questo timeframe. |
| **empty** | Nessuna barra in questa finestra. |
| **history_start** | Nessuna barra più vecchia: lo storico del provider inizia qui. |
| **provider** | Qualsiasi altra risposta del provider. |

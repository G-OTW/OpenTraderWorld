# Data connector

Ogni modulo che legge dati di mercato attinge da **un unico elenco condiviso di connector**. Un account provider si crea una volta e si concede ai moduli che possono usarlo.

Gestiscili in **Impostazioni → Data connector**, o dal pulsante del connector che ogni modulo dati mette accanto al selettore del provider. Entrambi mostrano la stessa schermata; la vecchia pagina **/connectors** ora apre la sezione delle Impostazioni.

## Cos'è un connector

Un **connector è un'istanza con nome di un provider**, non il provider stesso. Gli appartengono quattro cose:

- **il provider**: Binance, Yahoo Finance, EODHD…;
- **le sue credenziali**: digitate, o collegate dal [Vault](/it/config/settings#vault). In sola scrittura: l'app sa sempre solo *quali* nomi di segreto sono impostati;
- **un limite di richieste opzionale**: un numero massimo di chiamate per periodo;
- **i moduli autorizzati a usarlo**: uno o più, oppure *tutti i moduli* (un wildcard che copre anche i moduli dati aggiunti nelle versioni future).

Più connector dello stesso provider possono coesistere. È questo il punto: una chiave in sola lettura per i grafici e una chiave separata per i download in blocco, ciascuna con il proprio limite, ciascuna concessa a un modulo diverso.

## Provider

| Provider | Credenziali | Tipi di asset | Ricerca simboli | Stream live |
|---|---|---|---|---|
| **Binance** | nessuna | crypto | sì | sì |
| **Binance USDⓈ-M Futures** | nessuna | crypto | sì | sì |
| **Bitfinex** | nessuna | crypto | sì | sì |
| **Bitget** | nessuna | crypto | sì | sì |
| **Bybit** | nessuna | crypto | sì | sì |
| **Bybit EU** | nessuna | crypto | sì | sì |
| **Deribit** | nessuna | crypto | sì | sì |
| **Gate.io** | nessuna | crypto | sì | sì |
| **KuCoin** | nessuna | crypto | sì | sì |
| **KuCoin Futures** | nessuna | crypto | sì | sì |
| **MEXC** | nessuna | crypto | sì | sì |
| **OKX** | nessuna | crypto | sì | sì |
| **Kraken** | nessuna | crypto | sì | sì |
| **Coinbase** | nessuna | crypto | sì | sì |
| **OANDA** | `api_token` (+ account id) | FX e CFD | sì | polling |
| **Yahoo Finance** | nessuna | azioni, ETF, indici, crypto | sì | polling |
| **Alpha Vantage** | `api_key` | azioni, ETF | sì | polling |
| **EODHD** | `api_key` | azioni, ETF, FX, crypto | sì | polling |
| **Alpaca** | `api_key`, `api_secret` | azioni, crypto, opzioni | sì | sì |
| **Massive (Polygon.io)** | `api_key` | azioni, ETF, opzioni, future, crypto, FX, indici | sì | sì, piano a pagamento |
| **TradeStation** | `client_id`, `client_secret`, `refresh_token` | azioni, ETF, opzioni, future, indici | per simbolo | polling |
| **FOREX.com (StoneX)** | `username`, `password`, `app_key` | FX e CFD | sì | polling |
| **Capital.com** | `api_key`, `identifier`, `api_password` | FX, indici, azioni, crypto (tutti CFD) | sì | sì |
| **Interactive Brokers** | nessuna (host + porta) | azioni, ETF, crypto, FX, indici, future, opzioni | sì | sì |
| **Fonte custom HTTP** | `auth_value`, quando l'endpoint ne richiede uno | ciò che dichiari | no | polling |
| **Fonte push custom** | nessuna | ciò che dichiari | no | i tick che il tuo script invia |

Le due fonti custom leggono un endpoint JSON che descrivi tu, o prendono le barre che il tuo script invia a un webhook: vedi [Una fonte custom HTTP](/it/modules/market-data#custom-http) e [Fonte push](/it/modules/market-data#custom-push). Il modulo di creazione elenca anche le fonti di [Fundamentals](/it/modules/fundamentals): EDGAR, FRED, il Tesoro USA, la BCE, Eurostat, la BRI, l'OCSE, l'FMI, BLS, BEA, EIA, lo US Census, la Banca Mondiale, la CFTC, FINRA, FMP, Finnhub, USAspending, LDA, USPTO e Quiver.

Quelli senza chiave funzionano nel momento in cui crei il connector. Ogni riga di provider rimanda alla propria documentazione API e riporta una nota sui rate limit, e un connector che fa streaming riporta anche una nota su cosa costa il live.

### Streaming live {#live-streaming}

La copertura live segue quella dei download: un provider che fa streaming lo fa su ogni timeframe che scarica. Sette fonti non hanno un socket live: Yahoo Finance, Alpha Vantage, EODHD, OANDA, TradeStation, FOREX.com e la fonte custom HTTP. La loro candela live è letta in polling dalle barre REST ogni 15 secondi, o ogni *Live poll interval (s)* impostato sul connector (almeno 5 secondi), e ogni lettura è una richiesta contro il limite del provider.

- Gli exchange crypto pubblicano un canale di candele per intervallo, quindi **ogni** timeframe che scaricano lo trasmettono anche in streaming, compreso il giornaliero: su un mercato 24/7 la candela giornaliera *è* il giorno epoch. Bitget e OKX ancorano le proprie candele giornaliere e settimanali alla mezzanotte di Hong Kong, quindi sia il download sia il feed live chiedono invece le varianti allineate a UTC, e una serie scaricata lì si allinea con una scaricata ovunque altrove.
- **OANDA, TradeStation e FOREX.com pubblicano prezzi live che i grafici non possono leggere.** OANDA e TradeStation li pubblicano su una risposta HTTP di lunga durata, e FOREX.com su Lightstreamer; nessuno dei tre è il WebSocket che i grafici live parlano. I loro download storici e il lato account funzionano; la candela live è invece letta in polling dalle barre REST.
- Alpaca, Massive e Interactive Brokers pubblicano ciascuno una sola granularità e il timeframe del grafico viene ricavato da essa: barre da un minuto su Alpaca (gli scambi di un'opzione, il cui feed non ha barre), aggregati da un minuto su Massive, ogni singolo scambio su Interactive Brokers (il punto medio su FX a pronti e crypto, barre da cinque secondi su opzioni e indici non CME). **Ogni timeframe è in streaming, giornaliero e settimanale inclusi**: una candela giornaliera o settimanale inizia dove iniziano le barre di sessione del provider e non a mezzanotte UTC, e viene riletta dal provider una volta chiusa, così la riga salvata è quella ufficiale.
- Il live viene spesso venduto separatamente dallo storico. Una chiave Massive gratuita scarica lo storico e viene rifiutata al login live; la chiave gratuita di Alpaca trasmette IEX e il feed indicativo delle opzioni ma non SIP o OPRA; Interactive Brokers serve ciò a cui il tuo account è abbonato. Quando un feed non può partire, il grafico dice quale di questi casi è e si ferma, invece di riconnettersi dietro un pallino che non diventa mai verde.
- La maggior parte di questi vendor consente **una connessione live per account**, quindi un secondo programma sulla stessa chiave prende il posto. Quel caso viene segnalato come tale e continua a riprovare, dato che si risolve quando chiudi l'altro.
- **Miglior bid e ask.** Gli exchange crypto, Alpaca (azioni e crypto), Massive (un piano Massive a parte) e Interactive Brokers trasmettono il miglior bid e ask del mercato, che un grafico può disegnare e su cui il paper trading esegue. Capital.com li legge dalle sue candele bid e ask. Gli indici non ne hanno.

**Alpaca** ha una sola impostazione per questo: *Market data feed*, `iex` (piano gratuito, il predefinito) o `sip` (a pagamento). Seleziona il socket live e il feed della catena di opzioni; i download non sono influenzati.

### I provider di derivati crypto

`BTCUSDT` è una coppia spot **e** un perpetual, e le due sono serie diverse: il perpetual tratta con un basis rispetto allo spot e un contratto con scadenza converge verso di esso. Quindi quale mercato contenga un dataset non viene mai dedotto dal ticker.

- **Binance USDⓈ-M Futures** è un provider a sé accanto a Binance, non un'impostazione di quest'ultimo. I contratti sono scritti come li scrive il mercato dei futures: `BTCUSDT` per un perpetual, `ETHUSDT_250926` per uno con scadenza. I contratti Coin-M (inversi) non sono serviti.
- **Bitget** ha un'impostazione *Market*, `spot` (il predefinito) o `usdt-futures`, perché scrive lo stesso ticker in modo identico su entrambi i book.
- **Bybit** ha la stessa impostazione *Market*, `spot` (il predefinito), `linear` o `inverse`. Linear copre i perpetui USDT (`BTCUSDT`), i perpetui USDC (`BTCPERP`) e i future USDT datati (`BTCUSDT-26DEC26`); inverse i contratti regolati nella coin (`BTCUSD`, `BTCUSDZ26`), il cui volume è salvato nella coin come per ogni altro book. Bybit non pubblica candele delle opzioni.
- **Bybit EU** è un provider a sé: bybit.eu è una piattaforma separata con il suo book spot, più sottile, e le sue coppie (`BTCEUR`, `BTCUSDC`), quindi i suoi prezzi non sono quelli di bybit.com.
- **Gate.io** ha un'impostazione *Market*, `spot` (predefinita) o `futures` (i perpetui regolati in USDT, volume salvato nella crypto), perché scrive lo stesso ticker (`BTC_USDT`) su entrambi i book. Gate.io conserva solo le ultime 10000 barre di ogni timeframe: lo storico a 1m risale quindi a circa una settimana e quello a 1h a circa un anno; un periodo più vecchio viene rifiutato con la data della barra più vecchia.
- **KuCoin** e **KuCoin Futures** sono due provider, perché KuCoin li gestisce come piattaforme separate con i loro simboli: `BTC-USDT` sullo spot, `XBTUSDTM` (margine in USDT) o `ETHUSDCM` (margine in USDC) sui futures, il cui volume è salvato nella crypto. I contratti con margine in crypto (`XBTUSDM`) non sono serviti. La candela settimanale spot di KuCoin apre di giovedì, quindi una settimana spot è costruita dai giorni, da lunedì a domenica.
- **MEXC** ha un'impostazione *Market*, `spot` (predefinita, coppie scritte `BTCUSDT`) o `futures` (i perpetui regolati nella valuta di quotazione, scritti `BTC_USDT`, volume salvato nella crypto). MEXC conserva 30 giorni di barre a 1m e 360 giorni di barre a 5m e 15m; 1h e oltre risalgono fino al listing. Un periodo più vecchio viene rifiutato con la data della barra più vecchia. Un socket spot trasmette al massimo 30 grafici.
- **Bitfinex** ha un'impostazione *Market*, `spot` (predefinita, coppie scritte `BTCUSD`, o `AVAX:USD` quando un codice supera tre lettere) o `derivatives` (i perpetui, scritti `BTCF0:USTF0`, volume salvato nella crypto). Ogni timeframe risale fino al listing. Bitfinex mantiene i propri codici valuta: `UST` è USDt.
- **Deribit** non richiede impostazioni: il nome dice il tipo, `BTC-PERPETUAL` (perpetuo inverso), `BTC_USDC-PERPETUAL` (regolato in USDC), `BTC-27DEC26` (future a scadenza), `BTC-27DEC26-100000-C` (opzione), `BTC_USDT` (spot). La sua barra giornaliera apre alle 08:00 UTC, l'ora di regolamento di Deribit, non a mezzanotte. Le coppie spot abbinate su Coinbase Exchange (`BTC_USDC`, `ETH_USDC`) non hanno candele su Deribit: scaricale da Coinbase.
- **OKX** non richiede impostazioni: i suoi id di strumento dicono su quale mercato è un ticker, `BTC-USDT` per lo spot, `BTC-USDT-SWAP` per un perpetual, `BTC-USD-241227` per un contratto con scadenza.

### OANDA

L'unico provider FX con chiave qui, e la sua chiave è quella dell'account: OANDA non emette token solo per dati di mercato, quindi il connector chiede lo stesso personal access token usato dal [conto broker](/it/config/brokers), più il numero di account tramite cui legge i prezzi.

- **Impostazioni**: *Account ID* (`001-004-1234567-001`) ed *Environment* (`live` o `practice`, che sono host diversi con token diversi).
- Gli **strumenti** si scrivono `base_quote`, indici e materie prime compresi: `EUR_USD`, `XAU_USD`, `SPX500_USD`. *Test connection* riporta quanti l'account è autorizzato a quotare.
- **Le candele giornaliere sono ancorate alla mezzanotte UTC.** Il predefinito di OANDA fa cambiare giorno alle 17:00 di New York, che è la sessione FX ma non il giorno su cui è salvato ogni altro dataset qui, quindi il connector chiede quello UTC.
- Il volume è un **conteggio di tick**, non una dimensione scambiata: un dealing desk pubblica quanti prezzi ha fatto, non quanto è passato di mano.

Quando un provider ha più connector, il controllo live del grafico acquisisce un selettore di account: due chiavi sono due diritti e due posti di connessione, quindi quale si consuma è una tua scelta, non un ripiego.

### TradeStation

Il suo scope di dati di mercato viaggia sulla chiave OAuth dell'account, quindi il connector chiede la stessa coppia di chiavi API e lo stesso refresh token usati dal [conto broker](/it/config/brokers). Non esiste una credenziale separata per i dati di mercato.

- **Impostazioni**: *Environment* (`live` o `sim`).
- I **simboli** sono quelli di TradeStation: `AAPL` per un'azione, `@ES` per il future continuo, `ESH26` per un contratto, `$SPX.X` per un indice cash, `MSFT 260116C400` per un'opzione. Digitarne uno lo cerca e mostra cos'è, il modo più rapido per scovare un refuso.
- **Le barre sono marcate alla chiusura**, quindi il connector sottrae l'intervallo e salva l'apertura, come ogni altra serie qui.
- **Sono offerti solo 1m, 5m, 15m e 1d.** TradeStation costruisce le barre intraday dall'apertura della *sessione*, quindi la sua candela oraria parte alle 9:30 e non si allineerebbe con la candela oraria di nessun altro posto della tua libreria. Scarica 15m e leggilo a qualsiasi timeframe intraday; il rifiuto lo dice.

### FOREX.com (StoneX)

Stessa storia: nessuna credenziale di dati di mercato propria, quindi accede con lo stesso username, password e AppKey del [conto broker](/it/config/brokers), e i due condividono una sessione.

- **Un mercato è un numero.** L'API prende un id di mercato numerico; tu digiti `EUR/USD` e il connector lo risolve. Quando un nome corrisponde a più mercati l'errore li elenca con i loro id, e scarichi per id.
- **Nessun volume.** Un dealing desk pubblica prezzi, non dimensioni, quindi la colonna del volume è zero invece di un numero plausibile.
- **Una barra giornaliera è la sessione del venue**, che cambia alla chiusura di New York, non a mezzanotte UTC. È il periodo in cui StoneX ha effettivamente scambiato ed è salvato come tale, quindi una serie giornaliera di qui non si sovrappone a una di un provider a giorno UTC.
- `4h` è rifiutato: StoneX non dice da dove inizia a contarlo. Scarica `1h` e leggilo a 4h.

### Capital.com

Il terzo con chiave che è quella dell'account: Capital.com non emette credenziali per dati di mercato, quindi il connector accede con la stessa chiave API, login e password personalizzata del [conto broker](/it/config/brokers), e i due condividono una sessione.

- **Impostazioni**: *Environment* (`live` o `demo`).
- **Uno strumento è un epic**, il nome di mercato di Capital.com: `EURUSD`, `US500`, `AAPL`, `BTCUSD`. La ricerca simboli li restituisce.
- **Una candela è il mid dei due lati** su cui tratta il desk, sia nel download sia sul grafico live.
- **Una barra giornaliera è la sessione del venue**, non il giorno UTC, quindi una serie giornaliera di qui non si sovrappone a una di un provider a giorno UTC.
- Il **live** viaggia sulla stessa sessione e consente 40 strumenti alla volta. Capital.com trasmette bid e ask come due candele separate, quindi un riquadro si riempie quando entrambi i lati hanno fatto tick.

### Interactive Brokers {#interactive-brokers}

Il caso a parte: non c'è URL del vendor né chiave API. Esegui **IB Gateway** o **TWS** sulla tua macchina e il connector parla il suo protocollo socket, quindi ciò che porta è un **indirizzo**, non una credenziale: un host e una porta, salvati in chiaro così una connessione fallita si può diagnosticare. I dati sono quelli a cui è abbonato il tuo account IB.

- **Impostazioni**: *Gateway host* (`host.docker.internal` per un gateway sulla stessa macchina, dato che OpenTraderWorld gira in un container) e *API port* (4001 live / 4002 paper per il Gateway, 7496 / 7497 per TWS).
- **Nel gateway**: Global Configuration → API → Settings, spunta *Enable ActiveX and Socket Clients*, e verifica che la porta corrisponda. Su Docker Desktop la chiamata arriva dal loopback dell'host, quindi *Allow connections from localhost only* la copre già; su Docker Engine deseleziona l'opzione e aggiungi `172.28.53.10` a *Trusted IPs*, che accetta indirizzi singoli e non un intervallo.
- **Test connection** riporta cosa ha risposto, e indica l'impostazione da cambiare quando nulla risponde.
- **Ticker**: `AAPL`, `SAN:EUR` o `7203@TSEJ:JPY` per le azioni, `EURUSD` per una coppia cash, un simbolo OCC per un'opzione. Un future si scrive con il suo mese, `ES.202512`, o con il simbolo locale che mostra TWS, `MNQU6`. I future vengono cercati sul gateway prima di scaricare qualsiasi cosa, quindi l'exchange è opzionale: quando il ticker indica più di una quotazione, l'errore le elenca e tu scegli.
- Il client id è scelto dall'app in una fascia privata alta, mai richiesto, quindi nulla di ciò che hai collegato al gateway viene disconnesso.
- Interactive Brokers consente 60 richieste storiche per finestra mobile di 10 minuti **per account** sulle barre di 30 secondi o meno: lì il connector si dà il ritmo da solo, quindi un backfill lungo di barre piccole è lento per progetto. Le barre più grandi aspettano solo 1,5 secondi tra due richieste.

Testato con **IB Gateway build 10.50.1e (25 ago 2026)**. Le build più vecchie dovrebbero funzionare, dato che il protocollo socket viene negoziato al ribasso, ma quella è la versione su cui questo connector è stato verificato.

## Creane uno

1. **Aggiungi connector**, scegli il provider e dagli un nome: il nome è ciò che mostrano i selettori dei moduli, quindi *Binance charts* è meglio di *Binance 2*.
2. Compila le credenziali richieste dal provider, oppure scegli dal Vault. I provider senza chiave saltano questo passaggio.
3. Scegli i **moduli** che serve. Aperto da un modulo, il nuovo connector viene concesso solo a quel modulo; aperto dalle Impostazioni, viene concesso a tutti.
4. Facoltativamente imposta un **limite di richieste** (vedi sotto).

Un connector a cui manca una credenziale richiesta mostra *assente* accanto a ciascuna che manca ed è saltato da ogni modulo finché non la imposti.

## Permessi per modulo

L'elenco dei permessi è **lato server**: un modulo che chiede un connector che non gli è mai stato concesso viene rifiutato, quindi una casella che vivesse solo nel browser sarebbe decorazione. Spuntare ogni modulo dati torna a collassare nel wildcard *tutti i moduli*, che mantiene coperti i futuri moduli dati.

I moduli concedibili oggi:

| Modulo | Cosa legge |
|---|---|
| **Historical Data** | l'elenco dei provider del modulo di download e la ricerca dei simboli |
| **Charts** | la ricerca simboli del grafico, le sue finestre su richiesta e il suo stream live |
| **Watchlists** | la fonte delle quotazioni di una lista, o di un singolo simbolo |
| **Trading Journal** | le candele dietro le schede Market data e Open risk |
| **Portfolio Tracker** | le candele dietro la curva giornaliera ricostruita, scaricate come job di Historical Data |
| **Quant Tools** | le schede Derivatives: contratti future, catene di opzioni e volatilità implicita, da Interactive Brokers o Massive |
| **Fundamentals** | ogni fonte del modulo: serie macro, dati societari, dataset degli aggregatori |
| **Scanner** | le barre di ogni elemento, per i suoi alert e la sua bacheca |
| **Options** | le catene di opzioni, da Interactive Brokers, Massive o Alpaca |
| **Bot di trading** | le candele e il prezzo live di un bot |

## Limiti di richieste {#request-limits}

Un limite è un conteggio di chiamate in uscita per **mese**, **settimana**, **giorno**, **ora** o **minuto**, tracciato per connector.

- Sui fetch su richiesta del grafico **blocca**: quando il connector raggiunge il limite la finestra torna con le barre già salvate e un avviso *request limit reached*, invece di bruciare in silenzio un piano a consumo.
- Un **download di Historical Data** si parcheggia finché la finestra non scorre, poi prosegue.
- Un **feed live con polling** si mette in pausa finché la finestra non scorre.
- Un aggiornamento di **Fundamentals** aspetta la finestra successiva.
- Ovunque altrove nell'app è **solo osservazione**: alimenta i contatori in [Impostazioni → Frequenza API](/it/config/settings#api-rate) e ti avvisa, ma nulla viene limitato.

Lascia il limite disattivato se preferisci che sia il provider a dire no.

## Dove si usano i connector

- **Historical Data**: l'elenco dei provider del modulo di download e la ricerca dei simboli.
- **Charts**: la scheda Data cerca in tutti i connector concessi al grafico insieme; lo stream live gira sul connector che scegli nel controllo live, o sul più vecchio concesso al grafico per quel provider.
- **Watchlists**: la fonte delle quotazioni di una lista, o di un singolo simbolo. CoinGecko e Yahoo restano disponibili senza alcun connector.
- **Trading Journal**: le candele dietro le schede Market data e Open risk, con una fonte selezionabile per tipo di asset.
- **Portfolio Tracker**: le candele dietro la curva giornaliera ricostruita, scaricate come job di Historical Data.
- **Quant Tools**: le schede Derivatives elencano i contratti future di un prodotto o la catena di opzioni di un sottostante e prezzano ciascuno. Solo Interactive Brokers e Massive li elencano; la storia della volatilità implicita viene dal solo Interactive Brokers.
- **Fundamentals**: ogni fonte del modulo: serie macro, dati societari, dataset degli aggregatori.
- **Scanner**: le barre di ogni elemento, per i suoi alert e la sua bacheca.
- **Options**: le catene di opzioni, da Interactive Brokers, Massive o Alpaca.
- **Bot di trading**: le candele e il prezzo live di un bot.

::: tip Aggiornamento dalle vecchie impostazioni per modulo
La scheda *Settings* di Historical Data e la scheda *Sources* di Watchlists non esistono più: erano due copie scollegate di questa schermata su due elenchi scollegati. Gli account creati in uno dei due ora sono connector qui, ciascuno ancora concesso al modulo da cui veniva, quindi all'aggiornamento la copertura non cambia. I nomi sono di nuovo univoci globalmente: un nome presente in entrambi gli elenchi viene tenuto una volta e l'altro rinominato `<name> #2`.
:::

# Riferimento delle impostazioni

Tutto ciò che sta sotto la voce **Impostazioni** del selettore dei moduli, nei gruppi della barra delle impostazioni.

## Generale {#general}

### Account {#account}

Cambia nome utente o password. La password attuale è richiesta per salvare le modifiche, e cambiare la password **ti disconnette da tutte le sessioni**.

Una nuova password deve avere almeno 12 caratteri e viene rifiutata se compare negli elenchi pubblici di violazioni. Vedi [Regole per la password](/it/config/security#password).

**Esci** disconnette questo browser.

### Predefiniti {#defaults}

- **Lingua**: si applica subito a tutta l'app (en, fr, de, es, it, pt, zh).
- **Valuta predefinita** e **fuso orario**: i valori iniziali che i moduli usano per i nuovi elementi e per la visualizzazione.
- **Borsa nella barra superiore**: mostra il codice di quella borsa nella barra superiore e se è in negoziazione ora. *Nessuna* non mostra nulla.
- **Mostra il pulsante flottante dell’agente**: il pulsante dell'[Agent](/it/modules/agent#the-floating-assistant) nell'angolo di ogni pagina.

### Moduli {#modules}

Installa e scollega i moduli. Tutto è incluso nell'app: installare rende solo un modulo disponibile nel selettore e nella dashboard; non viene scaricato nulla. Scollegare lo nasconde e lo rende inaccessibile; spunta *elimina anche i dati* per cancellare anche i suoi dati salvati (permanente).

## Sicurezza e accesso {#security-access}

### Sicurezza {#security}

Autenticazione a due fattori, il blocco del trading, il social login, i browser attualmente connessi al tuo account e per quanto tempo può durare una singola richiesta. Trattato in dettaglio in [Sicurezza dell'account](/it/config/security).

### Rete {#network}

Chi può raggiungere l'app: localhost, LAN, LAN + HTTPS o pubblico. Trattato in dettaglio in [Rete e accesso remoto](/it/config/network).

### Vault {#vault}

Un unico posto per le chiavi API e i segreti che l'app usa per tuo conto, invece di incollare la stessa chiave in ogni modulo che la richiede.

Un **vault** rappresenta un servizio esterno (ad es. *Binance*) e contiene **chiavi** con nome: `apikey`, `secretkey` e così via. Crea quante vault e chiavi ti servono; i moduli poi **collegano una chiave per riferimento** tramite un selettore condiviso, ovunque venga richiesto un segreto (connector dei provider, credenziali dei feed…).

- **Valori in sola scrittura.** Un segreto viene sigillato al salvataggio e non può più essere visualizzato, solo sostituito o eliminato. I *nomi* delle chiavi restano visibili. Tutto è cifrato a riposo con la chiave principale dell'app.
- **Scollega prima di eliminare.** Eliminare un vault o una chiave ancora collegati a un modulo è bloccato; rimuovi prima il riferimento lì. Ogni vault mostra quante connessioni lo usano.
- Il **tracciamento delle richieste** è opzionale e **per vault, non per chiave**: tutte le chiavi di un vault contano sullo stesso contatore. Il limite è solo informativo (osserva e mostra); nulla viene mai limitato. Alimenta la stessa vista di [Frequenza API](#api-rate).

I segreti dei feed di notizie accettano anche segnaposto inline <code v-pre>{{vault.item}}</code>, risolti dallo scheduler al momento del polling. Vedi [Notizie](/it/modules/news-research#news).

## Connessioni {#connections}

### Data connector {#data-connectors}

L'elenco condiviso degli account dei provider di dati di mercato usati da Historical Data, Charts, Watchlists, Trading Journal, Portfolio Tracker, Quant Tools, Fundamentals, Scanner, Options e Bot di trading: credenziali, limiti di richieste e quali moduli possono usare ciascuno. Trattato in [Data connector](/it/config/connectors). La stessa schermata si apre dal pulsante del connector dentro ogni modulo dati, e la vecchia pagina **/connectors** ora porta qui.

### Broker {#brokers}

L'elenco condiviso degli **account broker** usati da Trading Journal, Portfolio Tracker, Charts, Bot di trading, MyWealth e Tax Calculator: credenziali, impostazioni per broker e quali moduli possono usare ciascuno. Trattato in [Conti broker](/it/config/brokers). Un account si limita a leggere finché non attivi il suo permesso **trading**; il grafico può allora inserire, modificare e annullare ordini e chiudere posizioni su di esso. Anche il trading live, i limiti di rischio e gli [account di paper trading](/it/config/paper-trading) si impostano qui. Vedi [Fare trading dal grafico](/it/config/trading).

### Sessioni di mercato {#sessions}

Finestre di negoziazione con nome (inizio, fine, giorni) nel fuso della piazza, quindi seguono l'ora legale. Un avviso del grafico può scattare una volta per sessione.

### Borse {#exchanges}

Gli orari regolari di ogni borsa nel suo fuso, pause pranzo, festività e mezze sedute, e se è aperta ora. Il calendario viene aggiornato dal progetto una volta alla settimana; **Controlla ora** lo scarica su richiesta.

### Notifiche {#notifications}

L'elenco condiviso dei **canali di notifica**: dove l'app è autorizzata a inviare, creati una volta e riutilizzati da ogni modulo che notifica.

Un canale è una destinazione **di tua proprietà**. Ciascuno contiene un segreto, digitato qui o collegato dalla [Vault](#vault), sigillato al salvataggio e mai più mostrato.

| Canale | Cosa porti | Segreto | Altri campi |
|---|---|---|---|
| **Email** | il tuo server SMTP | password | host, porta (587 STARTTLS, 465 TLS), mittente, destinatario, nome utente |
| **Telegram** | un bot BotFather | token del bot | chat id |
| **Slack** | un Incoming Webhook | l'URL del webhook | nessuno |
| **Discord** | un Webhook di canale | l'URL del webhook | nessuno |

Tutti e quattro sono gratuiti per l'host: porti tu l'account, l'app non porta nulla a cui registrarsi. Alcuni campi **non segreti** accettano anche un elemento del vault, il **chat id** di Telegram per esempio, così un canale può essere configurato senza che quell'id stia in chiaro nella configurazione.

I moduli a cui si può concedere un canale:

| Modulo | Cosa invia |
|---|---|
| **RemindMe** | un promemoria scattato |
| **Watchlists** | un avviso di prezzo, il riepilogo giornaliero dei titoli in movimento |
| **Mailbox** | un account email che richiede attenzione |
| **Webhooks** | un payload in entrata reindirizzato a un modulo |
| **Historical Data** | un parcheggio lungo, la fine di un lotto di download, un feed live caduto per due minuti e poi tornato |
| **Charts** | un avviso del grafico scattato, un account fermato al suo limite di perdita, una posizione che si è discostata o un ordine rimasto non regolato presso il broker |
| **Journal** | l'arricchimento con dati di mercato di una nuova operazione, una sincronizzazione broker che ha portato operazioni, una sincronizzazione fallita, un prelievo broker in background terminato |
| **Bot di trading** | un fill o un'azione di protezione di un bot, o il suo riepilogo raggruppato |
| **Portfolio Tracker** | avvisi di deriva, di concentrazione e di operazioni pianificate, il riepilogo, una sincronizzazione broker che ha scritto o trattenuto operazioni, una sincronizzazione fallita, un prelievo broker in background terminato |
| **Fundamentals** | un nuovo periodo per una serie, nuovi filing per una società |
| **Scanner** | i risultati di un alert (un riepilogo per esecuzione, o uno per risultato), un alert che non può girare |
| **Subscriptions** | un rinnovo o la fine di una prova, una categoria oltre il suo budget mensile |
| **MyWealth** | l'elenco settimanale delle valutazioni da aggiornare |
| **Tax Calculator** | un recupero dal broker in background per un anno fiscale, completato o fallito |
| **Automator** | qualunque cosa invii un blocco `notify` |
| **Sicurezza (accessi, token, esposizione)** | non è un modulo: un accesso da un nuovo indirizzo, password o codici errati, token e gateway degli agent, controllo esterno, esposizione di rete, metodi di accesso, il blocco del trading, un backup preso con le credenziali. Vedi [Sicurezza dell'account](/it/config/security#sessions) |

- **Permessi, per modulo.** Ogni canale indica i moduli autorizzati a inviarvi, oppure *tutti*. Il controllo viene eseguito lato server: un modulo a cui non è mai stato concesso un canale non può raggiungerlo, e il segreto di quel canale non viene nemmeno decifrato per lui.
- **Un interruttore per canale.** Disattivare un canale lo silenzia ovunque senza eliminarlo né eliminare le sue credenziali.
- **Invio di prova** prima di fidarti di uno.

**Suono degli alert.** Scegli uno di sette suoni brevi (o *None*, il predefinito) e premi *Listen* per ascoltarlo. Suona nell'app aperta quando scatta un alert di grafico, watchlist o scanner; gli alert che scattano insieme suonano una volta sola. Il browser tiene il suono bloccato fino al tuo primo clic o tasto premuto nella scheda. La scelta è salvata nel tuo account, quindi ti segue su un altro browser.

**Suono dei promemoria** funziona allo stesso modo, per un promemoria RemindMe che scatta mentre l'app è aperta.

La stessa schermata si apre dall'interno di ogni modulo che notifica, così un canale si può aggiungere al volo senza lasciare la pagina in cui sei. È deliberatamente assente dal catalogo [MCP](#mcp): nessun agent può creare un canale o ampliare un permesso.

### MCP {#mcp}

Permetti agli agent IA di usare l'app tramite un gateway controllato. Trattato in [Agent IA (MCP)](/it/config/ai-agents).

### Controllo esterno {#external-control}

Pilota l'app da un canale chat (Telegram, Slack, Discord). Trattato in [Controllo esterno (chat)](/it/config/external-control).

## Voce {#voice}

Comandi push-to-talk e dettatura. Trattato in [Controllo vocale](/it/config/voice). Il microfono funziona solo su HTTPS o su localhost.

### Voce e scorciatoia

Il motore vocale e le due scorciatoie.

### Comandi vocali

I tuoi comandi vocali.

## Dati {#data}

### Gestisci dati {#manage-data}

Uso dello spazio per modulo (tabelle, righe, dimensione) con il totale del database, e un'azione **Cancella** per eliminare definitivamente i dati di un modulo (digita il suo nome per confermare). La cancellazione non si può annullare.

I moduli che conservano record datati (email, notizie, eventi del calendario, notifiche, eventi webhook, cronologia delle esecuzioni, chat dell'agent, eventi dei bot, risultati dello scanner, job di download, documenti dei fondamentali) hanno anche **Pulisci**: elimina solo ciò che è più vecchio di un'età che scegli in giorni, settimane, mesi o anni. La finestra indica cosa conserva ciascuno (email con stella, promemoria, workflow, candele…). Anche la pulizia non si può annullare.

### Cache dei grafici {#chart-cache}

Le barre caricate da un grafico restano in questo browser, quindi tornare su un simbolo o ricaricare la pagina ridisegna subito e recupera solo le barre più recenti. Due impostazioni, conservate per browser come la cache stessa:

- **Conserva le barre caricate**: fino alla chiusura della scheda, 1 ora, 6 ore, 1 giorno (il predefinito), 3 giorni o 7 giorni, contati dall'ultima volta che un grafico ha scritto la serie.
- **Svuota alla disconnessione** (attivo per impostazione predefinita): disconnettersi svuota la cache di questo browser.

### Versioni {#versioning}

Due interruttori: **File dell'editor** e **Strategie**, ciascuno con il numero di versioni salvate e la loro dimensione. Attivarne uno avvisa che ogni versione è una copia completa e che il database cresce a ogni versione (immagini e video non vengono mai duplicati). Disattivarne uno chiede se mantenere le versioni (nascoste finché non lo riattivi) o eliminarle tutte. Una volta attiva un'area, il versionamento si attiva per singolo file o per singola strategia dal menu della sua cronologia: vedi [Editor](/it/modules/productivity#editor) e [Backtest](/it/modules/market-data#strategies-and-custom-indicators).

### Backup e ripristino {#backup-restore}

Due schede, ciascuna con un lato **Backup** e uno **Ripristina**:

- **Completo**: comandi `pg_dump` e `psql` pronti da copiare per il tuo deployment, comprese le varianti cifrate, più lo stato del backup automatico sulle istanze che ne eseguono uno.
- **Parziale**: scegli i moduli che vuoi, scaricali come un unico zip e ricarica quello zip qui o su un'altra istanza. Entrambi i lati sono contati prima: cosa stai prelevando, per modulo e per tabella, e cosa contiene un file che carichi rispetto a ciò che c'è già.

Vedi [Backup e ripristino](/it/guide/backup-restore).

## Sistema {#system}

### Aggiorna app {#update-app}

Mostra la versione attuale, controlla su GitHub se ce n'è una più recente ed elenca i comandi di aggiornamento da eseguire sull'host. Vedi [Aggiornamento](/it/guide/updating).

### Log {#logs}

L'archivio dei log dell'app, ricercabile per messaggio/target. Il **livello di cattura** imposta la severità minima scritta nell'archivio (ha effetto subito). Livelli più bassi catturano più dettaglio e usano più spazio. Qui puoi cancellare i log salvati.

### Frequenza API {#api-rate}

Una dashboard delle chiamate in uscita verso provider di dati esterni (dati di mercato, FX, quotazioni, feed), contate per giorno UTC: numero di richieste per provider, errori, risposte di rate limit, limiti pubblicati dove noti, e un elenco dei rate limit raggiunti di recente. Esiste per vedere quanto sei vicino ai limiti dei piani gratuiti di un provider.

**Questa pagina non limita nulla**: osserva soltanto. Il [limite di richieste di un connector](/it/config/connectors#request-limits) è l'unico limite che l'app rispetta, e solo in pochi punti: i fetch su richiesta del grafico si fermano lì, i download di Historical Data si parcheggiano finché la sua finestra non scorre, i feed live con polling si mettono in pausa e gli aggiornamenti di Fundamentals aspettano. Ovunque altrove un limite informa e avvisa, e resta il provider a dire no.

### Crediti {#credits}

Le fonti di dati e i progetti upstream che ogni modulo può usare, compresi i provider che non hai configurato.

### Informazioni {#about}

Versione, link del progetto e pulsanti di condivisione.

## Note legali e rischi {#legal-risk}

Tre pagine da leggere.

### Termini e responsabilità

Le condizioni d'uso.

### Licenza

La licenza FSL-1.1-MIT in linguaggio semplice; il file `LICENSE` è il testo che fa fede.

### Rischi di trading e dei dati

Rischi di trading, di terze parti e informatici.

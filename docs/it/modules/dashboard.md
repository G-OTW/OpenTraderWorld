# Dashboard e navigazione

La schermata iniziale dell'app, più le due cose che stanno sopra ogni modulo: la casella di ricerca e la casella delle notifiche.

La barra in alto contiene anche la scorciatoia dell'Agent, il microfono del [controllo vocale](/it/config/voice), i timer fissati dal [Time Tracker](/it/modules/productivity#time), e un orologio con lo stato della tua borsa di riferimento e l'ora locale.

## Primi passi {#get-started}

Su una nuova installazione, una scheda **Primi passi** ti guida in tre passaggi: **Collega un connettore dati**, **Collega un broker** (un conto paper conta) e **Personalizza la dashboard**. Ogni passaggio si spunta da solo quando è davvero completato. Se il layout fornito ti va bene, **Fatto** chiude l'ultimo passaggio senza modificare nulla. Quando tutti i passaggi sono completati la scheda si ritira per sempre; **Nascondi questa guida** la chiude prima.

## Pagine della dashboard

La dashboard offre sei pagine predefinite, una per modo di lavorare: **Investor** (posizioni di lungo periodo), **Trader** (esecuzione e sessione di mercato), **Quant** (ricerca, backtest e lavoro algoritmico), **Portfolio** (posizioni), **Utilities** (automazione, note e strumenti) e **Scanner** (alveari, segnali e risultati). Ognuna parte con un insieme di widget già pronto. Vengono create una volta e poi sono pagine normali: riorganizzale come vuoi. Solo le tue pagine si possono eliminare.

Crei anche **le tue pagine** con **Custom +** nella sezione **Area di lavoro** della barra laterale, che elenca le tue dashboard. Ognuna ha un nome, una descrizione opzionale e un breve **tag** mostrato nella barra dei preferiti. La **barra dei preferiti** in alto contiene da una a cinque pagine, aggiunte o tolte con la stella accanto; la sua prima voce è la pagina su cui si apre la dashboard. Quando la barra è piena, una nuova stella chiede quale preferito sostituire.

Usale come si divide una giornata di trading: una pagina *Morning* con il feed di notizie, il calendario economico e la checklist della routine; una pagina *Positions* con il portafoglio e la watchlist; una pagina *Admin* con todo e timer.

## Modificare un layout

**Personalizza** apre la modalità **Modifica layout**. Una pagina è una griglia libera di 12 colonne: le tessere scorrono da sinistra a destra e vanno a capo sulla riga successiva, e nessuna riga viene salvata. In modalità modifica puoi:

- aggiungere **tessere di modulo** (un link a un modulo, e lo stesso modulo può comparire in qualsiasi numero di pagine) o **widget** con la tessera **Aggiungi**; **Aggiungi widget** nell'intestazione funziona anche fuori dalla modalità modifica;
- trascinare una tessera ovunque: le tessere successive si spostano e la griglia si riorganizza; **ridimensionare** qualsiasi tessera per estensione in colonne;
- impostare l'altezza di una riga (**Compatto**, **Standard**, **Grande** o **Alto**) e aprire la **configurazione** di un widget (l'ingranaggio sulla tessera), dove l'altezza **Titolo** fa del widget una fascia di intestazione a tutta larghezza, per un titolo di sezione in Free text, e **Tema** tiene la scheda **Chiaro** o **Scuro** qualunque sia il tema dell'app (**Predefinito (app)** lo segue; cambiare **Widget type** lo mantiene);
- inserire uno **Spaziatore**: uno spazio a tutta larghezza di altezza regolabile.

Le tessere sono link, non copie: rimuoverne una da una pagina non tocca mai il modulo né i suoi dati.

## Widget

Un widget è un'anteprima live e interattiva di un modulo: legge e scrive tramite l'API di quel modulo, quindi ciò che fai nel widget è reale. I widget il cui modulo non è installato semplicemente non vengono offerti.

La maggior parte dei widget esiste in più **varianti**, ognuna una vista diversa degli stessi dati: Net worth, per esempio, offre il valore attuale, la sua variazione, un trend, attività contro passività, una ripartizione per categoria, le attività da rivedere e le attività principali. **Aggiungi widget** mostra ogni variante come una scheda a sé, e **Widget type** nella configurazione del widget la cambia in seguito. La tabella indica cosa copre ogni widget nell'insieme delle sue varianti.

| Widget | Cosa fa |
|---|---|
| **Free text** | Una nota o un titolo che scrivi tu, in markdown-lite. |
| **Notes** | I documenti dell'Editor modificati di recente, quanti ne hai, e un campo di una riga per creare una nota. |
| **News feed** | Ultimi elementi di un feed scelto, come elenco o griglia. |
| **Mailbox** | Gli ultimi messaggi non letti, il numero di non letti, lo stato di sincronizzazione degli account e i messaggi per mittente. |
| **Time tracker** | Avvia/ferma un timer di progetto senza lasciare la pagina, più il tempo tracciato, il valore del tempo, l'uso del budget, i progetti vicini alla scadenza, i progetti principali e le voci recenti. |
| **Quick trade** | Scegli una categoria + un modello e apri il modulo di aggiunta operazione. |
| **Journal analytics** | Per una categoria del journal o per tutte, partendo da quella predefinita: PnL netto, win rate, profit factor, expectancy, curva dell'equity, trade migliore/peggiore, serie di vincite/perdite, trade e PnL per gruppo, posizioni aperte, esposizione, avviso di correlazione, analisi del comportamento, heatmap del PnL giornaliero e trade recenti. |
| **Goals** | Gli obiettivi aperti con avanzamento, aggiungibili inline; obiettivi per stato e per categoria, avanzamento medio, in scadenza, obiettivi scaduti e l'avanzamento di un singolo obiettivo. |
| **ToDo** | Attività in arrivo, spuntabili sul posto; completamento, fasce di scadenza, attività scadute, attività per categoria e il backlog senza data. |
| **Trading routine** | La checklist di oggi, spuntabile sul posto; serie di costanza, tasso di completamento, modelli e attività rapide. |
| **Mindset** | Il check-in del giorno, la serie di check-in, lo storico delle voci e la ripartizione delle risposte. |
| **Reminder** | Un modulo rapido per aggiungere un promemoria, con gli stessi campi di RemindMe. |
| **Reminder stats** | Notifiche non lette, promemoria in arrivo, attivi o inattivi e scaduti, notifiche recenti, e quello che scatta più spesso. |
| **Calendar** | Questa settimana, gli eventi in arrivo, il conteggio di oggi, gli eventi per categoria, un mini mese, e ciò che scade a breve tra promemoria, attività e obiettivi. |
| **Economic calendar** | Prossimi eventi macro, in versione compatta. |
| **Portfolio** | Un riepilogo del portafoglio con valore live, PnL, liquidità vs investito, rendite e rendite in arrivo, la sua evoluzione, i maggiori movimenti, posizione migliore e peggiore, allocazione per asset class, un confronto tra più portafogli e le posizioni. |
| **Subscriptions** | La spesa ricorrente mensile e annuale, la previsione del mese prossimo, attivi vs inattivi, spesa per categoria, storico e previsione della spesa, prossimi addebiti e i più costosi. |
| **Net worth** | Patrimonio netto attuale, la sua variazione su una finestra che imposti, il suo andamento, attività vs passività, una ripartizione per categoria, gli asset da rivedere e i maggiori asset. |
| **Watchlist** | Quotazioni live di una lista scelta (prezzo, variazione 24h e 7g), i maggiori movimenti, migliore/peggiore di oggi, la panoramica di un simbolo, lo stato di sincronizzazione, gli alert di prezzo vicini all'attivazione e i simboli per tipo di asset. |
| **Scanner** | Un alveare come favo colorato secondo la misura che scegli (**Hive Honeycomb**), come piccoli grafici a linee delle chiusure recenti (**Hive Lines**), o come tabella con le colonne che scegli (**Hive Table**). |
| **Fundamentals** | Serie e bacheche macro, uno snapshot aziendale, una voce di bilancio per trimestre, anno o TTM, aziende ordinabili, filing filtrati, prossimi utili e valutazione rispetto ai peer salvati. Letto dai dati salvati senza consumare quota del provider. |
| **Automator** | Workflow in esecuzione, prossime esecuzioni pianificate, stato delle esecuzioni, tasso di successo per workflow, errori recenti ed esecuzioni rapide preferite. |
| **Webhooks** | Eventi ricevuti, eventi recenti, tasso di errore per endpoint ed endpoint diventati silenziosi. |
| **Historical data** | Dataset salvati, spazio occupato, la coda dei download, problemi di download, buchi di copertura, freschezza e download falliti. |
| **Backtest** | Migliore esecuzione salvata, la classifica, la libreria di strategie e le esecuzioni rapide preferite. |
| **Finance database** | Preferiti per classificazione e cartella, l'aggiornamento del catalogo e i preferiti obsoleti. |
| **Charts** | Layout e liste salvati, alert attivi sul grafico e attività recente degli alert. |
| **Managers' portfolios** | Gestori seguiti, i portafogli più grandi, la deriva delle posizioni e le principali posizioni per variazione. |
| **Community Docs** | La libreria di riferimenti, riferimenti salvati per categoria, aggiunte recenti, accesso rapido e il mix di riferimenti. |
| **Quant tools** | Dataset e backtest disponibili, rischio e drawdown di un singolo asset, correlazione, stagionalità, volatilità realizzata rispetto al suo intervallo storico e il regime di mercato stimato. |
| **Tax calculator** | Imposta stimata dell'anno, l'aliquota effettiva e una tabella anno su anno. |
| **Prompt store** | I tuoi prompt per tag, clicca uno per copiarlo; i prompt aggiornati di recente e i più iterati. |
| **Resources** | Segnalibri di una categoria scelta, totale delle risorse, risorse per categoria, aggiunte recenti, voci da arricchire e domini più salvati. |
| **Agent** | Chiedi all'assistente: scegli modello e strumenti, invia, e arrivi nella conversazione. |
| **Agent activity** | Conversazioni recenti e consumo di token. |

I widget Fundamentals e Quant si aggiornano ogni cinque minuti mentre la pagina è visibile. Mantengono il risultato precedente durante l'aggiornamento e spiegano un aggiornamento fallito. Fundamentals legge solo snapshot salvati; carica o aggiorna i dati mancanti nella pagina del modulo corrispondente.

Nelle **impostazioni del widget**, scegli un dataset Quant o un basket da due a venti dataset compatibili. I membri di un basket devono condividere un timeframe; i membri intraday devono condividere anche un provider. Risk offre una confidenza VaR storica del 90%, 95% o 99%, la stagionalità offre rendimenti, volatilità, volume o range di barra, e le schede di volatilità e regime espongono la loro finestra o il numero di stati. Ogni analisi mostra la storia effettiva e la dimensione del campione.

Le impostazioni di Fundamentals ti permettono di scegliere e ordinare le serie di una bacheca macro, scegliere fino a quattro metriche aziendali o colonne di tabella, selezionare aziende peer e filtrare filing e utili sulle aziende seguite. Il TTM di un bilancio somma quattro trimestri consecutivi ed è disponibile per le voci di conto economico e di flusso di cassa; i valori dello stato patrimoniale restano osservazioni a fine periodo. Un confronto anno su anno richiede lo stesso periodo fiscale dell'anno precedente e una base di confronto positiva.

Passa il mouse, dai il focus o tocca una cella della heatmap per ispezionare il valore e il numero di campioni. Le celle mancanti sono tratteggiate, distinte da uno zero misurato. Le schede strette mostrano riepiloghi di stagionalità mensile o le correlazioni di coppia più forti. I link dei widget aprono la scheda del modulo pertinente con la serie, il dataset o il basket selezionato.

Sugli schermi fino a 767px di larghezza, le schede della dashboard si impilano in una sola colonna, e in modalità modifica i pulsanti **Sposta su** / **Sposta giù** sostituiscono il trascinamento. La disposizione salvata resta disponibile su schermi più larghi.

## Ricerca globale

La casella di ricerca nella barra in alto, a cui si dà il focus da ovunque con <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd>, oppure con <kbd>/</kbd> quando non stai scrivendo in un campo.

Per impostazione predefinita cerca tra i **nomi dei moduli**, le **sezioni delle Impostazioni** e le voci di **Resources**. L'**interruttore dei livelli** accanto alla casella la estende ai tuoi contenuti: pagine dell'Editor, Goals, eventi del Calendar, ToDo, Routines, promemoria, prompt, oggetti delle email, Community Docs, e società, serie e documenti di Fundamentals.

Due cose che di proposito non fa: cerca **solo in titoli e nomi, mai nei corpi**, e cerca solo nei moduli che hai installato. I risultati tornano raggruppati per tipo, prima le corrispondenze di prefisso; <kbd>↑</kbd>/<kbd>↓</kbd> e <kbd>Invio</kbd> li navigano.

## Notifiche

La campanella nella barra in alto porta un conteggio dei non letti e apre la **casella delle notifiche**, dove arrivano i promemoria di [RemindMe](/it/modules/productivity#remindme) quando scattano, insieme alle notifiche degli altri moduli: workflow dell'Automator, [webhook](/it/modules/productivity#webhooks) in entrata, alert di watchlist, dei grafici e dello Scanner, Bot di trading, il Journal, Portfolio Tracker, Fundamentals, Tax Calculator, Subscriptions e MyWealth, job in background come i controlli della mailbox, i download di dati e le sincronizzazioni del broker, ed eventi di sicurezza come un accesso da un indirizzo mai usato da questo account. Una notifica che scatta mentre sei nell'app scivola dentro anche come banner.

La consegna a **email, Telegram, Slack o Discord** passa dai [canali di notifica](/it/config/settings#notifications) condivisi nelle Impostazioni, dove decidi anche quali moduli possono inviare a ciascuno. La casella stessa è sempre attiva e non richiede configurazione.

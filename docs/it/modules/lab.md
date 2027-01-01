# Lab

Un **banco di lavoro per la ricerca**. Uno studio contiene una domanda, gli asset su cui viene posta, ogni run lanciato per rispondere, le tabelle, i file scaricati e il report. Lanci le analisi tu stesso, oppure affidi un obiettivo a un agente che usa le stesse.

Il Lab non aggiunge un proprio motore per ciò che l'app fa già: le statistiche vengono da Quant Tools, i segnali dallo Scanner, le strategie da Backtest, i dati aziendali da Fundamentals, le tabelle dall'Editor. Richiede l'installazione di **Historical Data** e dell'**Editor**.

Il Lab serve alla ricerca. Non invia ordini e non tocca i bot di trading.

## Studi

**Lab → Nuovo studio** parte da uno studio vuoto o da un modello:

| Modello | Chiede | Domanda posta |
|---|---|---|
| Mettere alla prova un'idea | un dataset | Questo schema o questa regola ha tenuto nella storia dell'asset? |
| Scoprire un asset | un dataset | Quali sono le caratteristiche di questo asset? |
| Trovare asset che si comportano allo stesso modo | un dataset | Quali asset si muovono con esso o ne condividono il profilo? |
| Ricerca fondamentale | un'azienda | Cosa dicono i suoi indici, i ricavi, i margini e la crescita? |
| Scansionare un insieme di asset | un universo | Quali asset dell'insieme si distinguono? |

Un modello compila la domanda, collega gli asset, mette le azioni suggerite in cima al catalogo e scrive un obiettivo per l'agente che puoi modificare. Nulla parte da solo.

Gli studi stanno in **cartelle** (annidate), portano **tag** e si possono cercare, spostare, duplicare e archiviare. Uno studio archiviato è in sola lettura. Eliminare uno studio elimina i suoi run, documenti e note; due caselle decidono se le sue tabelle (la sua cartella dell'Editor) e i suoi oggetti temporanei negli altri moduli vengono eliminati con lui.

## Universi

Un **universo** è un elenco con nome di strumenti (simbolo, fornitore, timeframe) con un intervallo di date. La libreria (**Lab → Universi**) è condivisa: un universo può essere collegato a più studi, e uno studio può contenerne più di uno.

**Aggiungi strumenti** apre lo stesso selettore di Charts: cerca in ogni fonte da cui Historical Data può scaricare, oppure prendi uno strumento recente, preferito o archiviato, poi spunta uno o più timeframe per ciascuno. Le righe si possono riordinare o rimuovere, e **Duplica** copia un universo.

**Inizio** e **Fine** stabiliscono l'intervallo più ampio che l'universo contiene; una fine vuota significa fino a ora. Senza una data di inizio non si scarica nulla, e i run leggono ciò che è già memorizzato.

La tabella mostra, per ogni strumento, l'intervallo e il numero di candele memorizzate, e il suo stato: pronto, da scaricare, download o download fallito con il motivo.

Non devi preparare i dati in anticipo: un run lanciato dal Lab scarica le candele mancanti tramite Historical Data, le aspetta, poi parte. **Scarica** lo fa in anticipo. Viene recuperata solo la parte dell'intervallo non memorizzata. Eliminare un universo conserva le candele in Historical Data.

Il Lab non legge alcun file per conto proprio. Importa prima un CSV in Historical Data, poi sceglilo sotto **Archiviati**.

### Ambito delle esecuzioni

In fondo alla scheda **Universo** di uno studio, **Ambito delle esecuzioni** restringe ogni run di quello studio, a mano o dall'agente:

- un intervallo di date dentro quello dell'universo. Una data vuota prende quella dell'universo;
- giorni della settimana e sessioni intraday. Le sessioni non si applicano a candele di un giorno o più;
- date da tenere in esclusiva, o da escludere.

Un backtest apre operazioni solo dentro l'ambito. Ogni altra azione legge solo le candele al suo interno. Il risultato di un run indica l'ambito usato.

## Azioni

La scheda **Azioni** elenca il catalogo. Scegli un'azione, spunta i dataset, compila il modulo, avvia.

| Famiglia | Azioni |
|---|---|
| Scoprire | Profilo dell'asset (rendimento, rischio, distribuzione, regime di volatilità, trend, stagionalità, liquidità), Asset simili |
| Quant e statistiche | Rischio, Statistiche, Volatilità, Regimi, Coppie, Paniere, Portafoglio, Regressione, Target di vol |
| Probabilità ed eventi | Eventi (cosa è seguito a una condizione), Kelly, Rischio di rovina |
| Segnali | Scansione del segnale: dove un segnale dello Scanner si è verificato nella storia di ogni asset, e cosa è seguito |
| Idee | Backtest: una strategia su ogni asset |
| Fondamentali | Fondamentali di un'azienda, Aziende a confronto, Serie macro |
| Codice | Script Python, vedi [Sandbox del codice](#code-sandbox) |

I campi percentuali accettano percentuali: digita `2` per il 2 %, `95` per una confidenza del 95 %.

### Segnali e strategie senza lasciare il modulo

**Scansione del segnale** prende un segnale salvato nello Scanner, oppure uno costruito nel modulo: un evento (movimento, gap, nuovo massimo o minimo, picco di volume, espansione del range), una figura di candele (engulfing, pin bar, inside bar, breakout, consolidamento e altre) o un momento della giornata o della settimana. **Crealo anche nello Scanner** crea un alveare con questi asset e un alert attivo, che poi notifica a ogni riscontro.

**Backtest** prende una strategia salvata nel modulo Backtest, eseguita dal suo motore, oppure una regola costruita nel modulo: entrare quando scatta una condizione, tenere N candele, con stop e target facoltativi. Quella regola gira nel Lab sulle candele memorizzate. La condizione viene valutata alla chiusura di una candela, l'ingresso avviene all'apertura della successiva, e il risultato indica le ipotesi di costo che ha usato.

### Leggere un risultato

Un risultato si apre con le sue cifre chiave, poi grafici e tabelle. Eventi, Scansione del segnale, Backtest, Coppie e Asset simili aggiungono **una frase di verdetto** rispetto a un riferimento (una candela qualsiasi, buy and hold, un test di cointegrazione), con la regola che l'ha prodotta. Con troppo pochi casi il verdetto lo dice invece di concludere.

Gli asset che non quotano sullo stesso calendario vengono confrontati su un orologio più ampio, e il risultato lo indica.

### Tutti gli asset insieme

Un'azione che prende un dataset può girare su **ogni asset** di un universo, fino a 100. Il confronto allinea gli asset in una tabella: ordinala, scegli le colonne, esportala in CSV o salvala come tabella dello studio. Un asset in errore viene elencato con il motivo e non ferma gli altri.

Da una classifica di Asset simili, spunta delle righe per accoppiarne una con l'asset di riferimento, profilarle o salvarle come nuovo universo.

## Tabelle

Una tabella di uno studio è un **database dell'Editor**, salvato nella cartella dell'Editor `Lab/<studio>`. La scheda Tabelle le elenca e **Apri nell'Editor** offre le viste, gli ordinamenti e i filtri dell'Editor. Esiste una sola copia, quindi una modifica da una parte è la stessa modifica dall'altra.

## Documenti e collegamenti

I **documenti** sono i file di uno studio: caricamenti, pagine scaricate da un URL, esportazioni, script e ciò che hanno prodotto. Il visualizzatore mostra PDF, HTML, Markdown, CSV, JSON, immagini e testo. Una pagina HTML scaricata viene mostrata senza script e senza accesso alla rete. Spunta più documenti per eliminarli in una volta sola.

Gli **oggetti collegati** sono oggetti di altri moduli su cui lo studio si basa: un documento, un dataset, un backtest salvato, una strategia, un indicatore, un segnale, alert o alveare dello Scanner, una lista di grafici. Scollegare non elimina mai l'oggetto. Un oggetto eliminato nel suo modulo appare come «mancante».

Gli **oggetti temporanei** sono quelli che un run ha creato in un altro modulo per questo studio. Lì si chiamano `lab:<codice dello studio>/...`, così si possono distinguere. **Conserva** ne rende uno permanente e toglie il prefisso. Si possono eliminare uno alla volta, per run o tutti insieme; nulla viene eliminato senza una richiesta.

## Agente {#agent}

La scheda **Agente** riceve un obiettivo di ricerca. Il run lavora sul server: chiudi la pagina e torna, il flusso viene riprodotto dall'inizio. Puoi inviare un'istruzione mentre lavora (viene letta alla fine del giro in corso), mettere in pausa, riprendere, fermare e proseguire un run terminato con un seguito. Un run interrotto da un riavvio del server può essere ripreso.

L'agente usa i provider, i modelli, le persona, la memoria e i server MCP esterni del [modulo Agent](/it/modules/agent). Nessun provider è preselezionato, e il Lab non lavora come agente finché non ne è configurato uno lì. La parte manuale del Lab non ne richiede nessuno.

Cosa fa in un run:

- esegue le azioni del catalogo, singole o in blocco, e ne legge i risultati;
- crea e riempie tabelle;
- scarica pagine web come documenti e le legge;
- esegue Python nella sandbox quando è avviata;
- tiene una pagina **Piano e note** nella cartella dell'Editor dello studio (obiettivo, piano, decisioni, avanzamento, risultati, domande aperte), riletta a ogni ripresa;
- avvia **sotto-agenti** per compiti delimitati. Ognuno lavora nel proprio contesto e restituisce un risultato breve;
- scrive il report, con una fonte per ogni cifra.

Un risultato di uno strumento troppo lungo per il contesto viene salvato come documento e letto a porzioni. I run lunghi vengono compattati in un riassunto.

### Accesso

**Accesso oltre il Lab** stabilisce cosa può raggiungere un run fuori dallo studio:

- **Ricerca Lab** (predefinito): legge tutti i moduli tranne quelli di trading (broker, ordini, bot), crea in Lab, Editor, Scanner, Backtest, Charts, Quant Tools, Fundamentals e Historical Data, non elimina nulla fuori dallo studio. I suoi livelli si cambiano in **Impostazioni → MCP**, sul token chiamato «Lab research».
- **Uno dei miei token**: i moduli e i livelli di un token MCP che scegli.
- **Solo Lab**: lo studio, le sue azioni, tabelle, documenti e note.

**Modalità automatica** spenta: ogni scrittura fuori dallo studio ti chiede prima conferma, qualunque cosa permetta la persona. Accesa: le creazioni passano. Un'eliminazione chiede in entrambi i casi.

### Impostazioni del run

Per studio: il modello dell'agente principale, dei sotto-agenti e dei riassunti, il livello di ragionamento, la finestra di contesto e la soglia di compattazione, i token di output massimi, i giri di strumenti per run e per sotto-agente, i sotto-agenti in parallelo, la cache del prompt e un limite per run in token di output o in dollari. **Consumo dell'agente** mostra token, letture e scritture della cache, richieste e costo per run, per ruolo e per modello.

## Grafo

La scheda **Grafo** disegna il percorso di uno studio in corsie: input (dataset, fonti web), run, ciò che gli agenti hanno avviato, output (tabelle, documenti, oggetti in altri moduli), report. Viene costruito dai run e dai collegamenti, e si aggiorna mentre un run lavora. Fai clic su un nodo per aprire il run, la tabella, il documento o l'oggetto nel suo modulo.

## Report

La scheda **Report** contiene un report Markdown per studio. Ci sono tre modi per compilarlo, e si combinano:

- **Scrivi con l'IA** avvia l'agente dello studio. Legge il report attuale, le note e ogni risultato, poi scrive il report completo, o completa quello già presente. La pagina mostra il testo man mano che viene scritto. Richiede un agente configurato, vedi [Agente](#agent).
- **Inserisci i risultati grezzi** ne fa una bozza a partire dai run, dalle tabelle e dai documenti. Chiede conferma prima di sostituire un report che ha un contenuto.
- Modificalo a mano.

Una fonte si cita con `[run:<id>]`, `[group:<id>]` (un blocco di run), `[piece:<id>]` o `[table:<id>]` e si legge come un link numerato verso di essa. Esportazione in Markdown, testo o PDF.

### Grafici in un report

Un blocco di codice delimitato di linguaggio `chart` disegna un grafico. Nomina una fonte dello studio, mai i numeri, così un grafico mostra sempre ciò che la sua fonte contiene:

````md
```chart
{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"], "title": "Sharpe by asset"}
```
````

| Fonte | Blocco |
|---|---|
| Un grafico di un run | `{"run": "<id>", "chart": "equity"}` |
| Una cifra chiave di un blocco di run, una barra per asset | `{"group": "<id>", "y": "max_drawdown"}` |
| Colonne di una tabella | `{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"]}` |
| Colonne di un documento CSV | `{"piece": "<id>", "kind": "line", "x": "time", "y": ["rsi"]}` |
| Un'immagine, per esempio prodotta da uno script | `{"piece": "<id>"}` |

L'agente scrive questi blocchi da sé. I grafici compaiono nella pagina e nel PDF; uno che non può essere disegnato ne indica il motivo.

## Sandbox del codice {#code-sandbox}

Per ciò che il catalogo non copre, uno studio può eseguire uno **script Python**. La sandbox è un container separato e facoltativo. Senza di essa il resto del Lab funziona.

Avviala sull'host (il comando è mostrato anche in **Impostazioni del Lab**, con un pulsante di copia):

```bash
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core
```

- Lo script riceve i dataset, le tabelle e i documenti che spunti, in `data/`, `tables/` e `pieces/`, elencati in `inputs.json`. Scrive sotto `out/`. I file scritti lì diventano documenti, e i file CSV possono diventare tabelle.
- Il container non ha rete, né accesso al database, né segreti. Non può nemmeno chiamare l'app.
- Limite di tempo per run: 120 s di default, 1800 s al massimo. Memoria e CPU sono limitate da `OTW_LAB_SANDBOX_MEM` (2 GB) e `OTW_LAB_SANDBOX_CPUS` (2).
- Installati: pandas, numpy, scipy, statsmodels, scikit-learn, matplotlib, pyarrow. Aggiungi pacchetti in **Impostazioni del Lab → Pacchetti aggiuntivi**, poi esegui di nuovo il comando per ricostruire l'immagine. La rete si usa solo durante la build.

Lo script e il suo output restano come documenti del run, così un calcolo può essere riletto ed eseguito di nuovo.

Il codice parte solo dall'app: l'esecuzione di script non è nel catalogo MCP.

## Da un agente esterno

Gli studi, gli universi, le azioni, i run, le tabelle, i documenti, i collegamenti, il grafo e il report del Lab sono nel [catalogo MCP](/it/config/ai-agents), sotto il modulo `lab` di un token. Un agente esterno può guidare uno studio come fa quello integrato. L'esecuzione di codice e il download di file binari restano esclusi.

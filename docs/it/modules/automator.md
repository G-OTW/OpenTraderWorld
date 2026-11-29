# Automator

*Workflow che fanno girare la tua app.* Un workflow è un elenco di passi: chiama un endpoint della tua API OpenTraderWorld, chiama qualsiasi URL esterno, fai una domanda al tuo provider IA, rimodella la risposta, notifica te stesso. Eseguilo a mano, con una pianificazione o da un webhook in entrata.

Usi tipici: un brief pre-market del lunedì che legge gli eventi economici della settimana e le tue watchlist e invia un unico messaggio Telegram; un export notturno del journal verso un servizio esterno; un webhook di prezzo smistato in una notifica; un riepilogo settimanale scritto dall'assistente dai tuoi numeri.

Il modulo vive su **/automator** con cinque sezioni: **Workflow**, **Pianificazioni**, **Agenda** (un calendario delle esecuzioni a venire), **Esecuzioni** e **Job**: ogni job in background dell'app (sincronizzazioni broker, controlli della posta, tassi di cambio, Managers' portfolios) con il suo intervallo, l'ultima e la prossima esecuzione, **Esegui ora**, **Metti in pausa** e un **Registro esecuzioni**.

La stella su un workflow lo segna come **Preferito**: l'ordinamento **Preferiti per primi** lo mette in cima, e il widget Favorite Quick Runs della dashboard lo avvia.

## La griglia

L'editor è una griglia, non una tela: nessun filo da tracciare.

- **I passi vanno dall'alto in basso, i task dentro un passo da sinistra a destra.** Tutto viene eseguito uno dopo l'altro. Un passo raggruppa i task che appartengono allo stesso momento del workflow, non li avvia insieme.
- Trascina un blocco dalla palette su uno **spazio**: lo spazio tra due passi apre un nuovo passo, lo spazio tra due task lo inserisce in quel passo. Ogni destinazione valida è evidenziata prima del rilascio.
- Un task può leggere solo ciò che è girato **prima** di lui. Sposta una scheda e i suoi riferimenti vengono ricontrollati al salvataggio successivo.
- **Salvataggio automatico** 1,2 s dopo ogni modifica, **Ctrl/Cmd+Z** per annullare. Un blocco ancora in compilazione è tenuto come **bozza**: non gira mai e nessuna pianificazione lo prende finché non è valido.

## Blocchi

| Blocco | Cosa fa |
|---|---|
| **App call** | Un endpoint della tua API, eseguito in-process. La palette elenca gli endpoint che un workflow può raggiungere; cliccane uno e il blocco arriva già puntato su di esso, con la forma attesa del body a portata di mano. |
| **Web call** | Qualsiasi URL esterno all'app: metodo, query, header, body JSON/testo/form, risposta letta come JSON, testo, CSV o binario, con un limite di dimensione della risposta. |
| **AI step** | Un turno di modello, senza conversazione intorno. Scegli una persona e un prompt salvato o scrivi le istruzioni; chiedi un **oggetto JSON** quando il blocco successivo deve leggere campi invece di prosa. Chiama il tuo provider e costa token a ogni esecuzione. |
| **Transform** | Rimodella ciò che è venuto prima: `pick` un valore, `set` un oggetto, `format` una stringa, `csv_parse` un CSV, `join` un elenco in una riga. |
| **Notify** | Una notifica in-app e i tuoi [canali di notifica](/it/config/settings#notifications) (email, Telegram, Slack, Discord). Nessuna selezione significa ogni canale abilitato concesso all'Automator. |
| **Wait** | Mette in pausa l'esecuzione. **Stop** risponde comunque durante l'attesa. |

Un grafo scritto prima della griglia, o composto da un agente, può contenere anche un blocco **Condizione** che divide il flusso in Sì e No. Viene ancora eseguito, ma la palette non lo offre più.

Ogni blocco ha anche le impostazioni **Errori e tempi**. **Se fallisce** interrompe l'esecuzione (predefinito) o continua con il blocco successivo, e l'errore resta leggibile nello `status` e nell'`error` del blocco. **Nuovi tentativi** riesegue un blocco fallito fino a 5 volte, con un'**Attesa tra i tentativi** da 1 a 300 s (5 s per impostazione predefinita). **Tempo massimo** limita il blocco a un valore da 1 a 600 s, entro ciò che resta del limite di esecuzione. Un workflow contiene al massimo 60 blocchi.

## Passare dati tra i blocchi

Ogni blocco ha un **Riferimento**, mostrato in cima al suo editor. Un blocco successivo legge il suo risultato con un'espressione:

```
{{steps.http1.output}}                     the whole answer
{{steps.http1.output.items.0.name}}        one field of it
{{steps.http1.status}}                     ok | simulated | failed | skipped
{{steps.http1.error}}                      the failure message, empty on success
{{run.started_at}} {{run.trigger}} {{workflow.name}} {{input.key}}
```

I filtri si concatenano dopo una pipe: `json`, `upper`, `lower`, `trim`, `round:2`, `date:"DD/MM/YYYY"`, `default:"n/a"`. Solo `default` salva un valore che non c'è.

Questo **non è un linguaggio**: niente aritmetica, niente codice. Ogni riferimento è controllato **al salvataggio del grafo**, rispetto ai blocchi che davvero lo precedono, quindi un collegamento rotto viene rifiutato nell'editor invece che alle tre di notte.

## Segreti

Una password o una chiave API appartiene al [Vault](/it/config/settings#vault), mai digitata in un campo. Referenziala con <code v-pre>{{vault.myvault.mykey}}</code> in un header, in un valore di query o nel body di una richiesta, gli unici posti in cui è accettata (mai in un URL), e il valore risolto viene ripulito dalla cronologia delle esecuzioni. Un segreto non ancora salvato si aggiunge dal campo con **Nuova cassaforte**, senza lasciare il blocco. Un valore di query raggiunge comunque i log del sito che chiami, quindi preferisci un header.

## Permessi

- **App call richiede un token di accesso.** Sceglilo nelle **Impostazioni** del workflow, dove **Nuovo token** ne crea uno senza lasciare l'editor; i token si gestiscono in [Impostazioni → MCP](/it/config/ai-agents). Nessun token significa nessuna chiamata interna, e un workflow può raggiungere solo ciò che il suo token concede, entro la stessa allowlist del gateway MCP.
- **Web call rifiuta la tua rete.** Gli indirizzi loopback, privati, CGNAT e link-local sono rifiutati a meno che il blocco consenta esplicitamente destinazioni interne. L'host viene risolto prima e la connessione è vincolata all'indirizzo controllato, e ogni salto di redirect viene ricontrollato.
- **Notify richiede un permesso.** Un canale si propone qui solo dopo che l'Automator ne ha ricevuto la concessione in Impostazioni → Notifiche.

## Provarlo, poi eseguirlo

- **Test run** esegue le letture e riporta cosa una scrittura o un invio *avrebbe* fatto, quindi nulla esce dall'app. Un blocco che legge un valore che solo una scrittura simulata avrebbe potuto produrre è a sua volta riportato come **simulated**, invece di far fallire un test che un'esecuzione reale supererebbe.
- **Testa questo blocco** esegue un blocco da solo, stesse regole.
- **Esegui ora** lo fa davvero. **Stop** viene controllato tra i blocchi e durante un'attesa; un'esecuzione oltre il **limite di esecuzione** del workflow viene chiusa come timeout.
- Quando un'azione sull'elenco dei workflow fallisce (nessun token, un token troppo ristretto, un'esecuzione già in corso, un grafo vuoto o non valido), il messaggio dice come rimediare, con un link all'editor, alle esecuzioni, alle pianificazioni o alle Impostazioni.

## Esecuzioni

Ogni esecuzione conserva **una riga per blocco**: cosa è stato inviato, cosa è tornato, lo stato e i tempi, così un workflow fallito alle 3 di notte indica il blocco e mostra il payload. Un output oltre 256 KB viene messo da parte e recuperato su richiesta. La cronologia è ridotta alle ultime 50 esecuzioni per workflow (10 per i test run).

## Pianificazioni {#schedules}

Ogni N minuti, ogni giorno, alcuni giorni della settimana, ogni mese, o una volta in un dato momento, impostata con lo stesso selettore di ricorrenza di promemoria e routine, ciascuna con il proprio **fuso IANA**, così una regola impostata su Europe/Paris segue Parigi e non il server.

- **Nessuna sovrapposizione**: se un'esecuzione è ancora in corso quando scade l'occorrenza successiva, quell'occorrenza viene **scartata**, non messa in coda.
- **Recupero** (opzionale): se l'app era spenta all'ora prevista, esegui una volta all'avvio.
- L'ora legale è gestita, non ignorata: un'ora locale saltata gira alla fine del salto, una raddoppiata gira una volta. Una regola mensile impostata oltre la fine di un mese corto gira nel suo ultimo giorno.
- Una pianificazione può essere **fissata a una versione** del workflow. Salvare un nuovo grafo chiede se le pianificazioni fissate debbano seguirlo; il salvataggio automatico non ne riposiziona mai una da solo.
- **Pausa / riprendi** dalla scheda del workflow o dall'elenco Pianificazioni. Un workflow disabilitato non viene mai avviato da una pianificazione, ma eseguirlo a mano funziona comunque.

::: warning Una scrittura pianificata scrive
Una App call puntata su un endpoint che modifica i tuoi dati lo farà a ogni esecuzione, senza supervisione. L'editor segnala quegli endpoint; testa il workflow prima di pianificarlo.
:::

## Avvio da webhook {#webhook-trigger}

Un [webhook](/it/modules/productivity#webhooks) in entrata può puntare a un workflow: ogni richiesta avvia un'esecuzione reale con <code v-pre>{{run.trigger}}</code> impostato a `webhook`. Un body che è un oggetto JSON si legge campo per campo come <code v-pre>{{input.field}}</code>; qualsiasi altro body arriva intero come <code v-pre>{{input.text}}</code>. Valgono le regole dello scheduler: un workflow disabilitato non viene avviato, e una richiesta che arriva mentre il workflow è ancora in esecuzione viene scartata.

## Lasciare che un agent costruisca un workflow {#letting-an-agent-build-a-workflow}

Comporre un grafo è la cosa più difficile che questo modulo ti chiede, ed è esattamente il tipo
di lavoro in cui un [agent IA](/it/config/ai-agents) è bravo. Quindi un agent con un token con il
permesso **Automator** può leggere i tuoi workflow, crearne uno, scriverne il grafo e testarlo,
poi adottarlo, eseguirlo, pianificarlo, riportarlo a una revisione precedente o eliminarlo.

Il limite che non può superare è un privilegio che il workflow possiede di suo:

- Un grafo salvato da un agent arriva come **bozza**, mai come il grafo che gira, finché non
  viene adottato, dall'agent o da te con Salva nell'editor. Fino ad allora, un workflow già in
  pianificazione continua a eseguire la versione che hai salvato. La risposta dell'agent porta
  il link all'editor, così puoi leggere prima la bozza.
- Un agent non può collegare il **token di accesso** di un workflow. Quell'involucro è ciò che trasforma un grafo
  in permessi, quindi lo concedi a mano, dopo aver letto il grafo che eseguirà.
- Un workflow che porta un token di accesso, legge un segreto del vault o raggiunge la tua rete
  locale non viene messo in esecuzione da un agent: adottarlo, eseguirlo, riportarlo indietro o
  mantenere attiva una pianificazione viene rifiutato, con il link all'editor dove lo fai tu.
  Mettere in pausa o eliminare una pianificazione è sempre consentito, perché toglie soltanto un'esecuzione.
- I suoi **test run** sono sigillati: notifiche e chiamate esterne sono forzate a off, e senza
  involucro collegato una App call fallisce in modo chiuso. Un test verifica che il grafo giri, che le sue
  espressioni si risolvano e che le sue transform facciano ciò che dichiarano, senza raggiungere nulla. Un
  workflow che porta già un token viene rifiutato: quello lo testi tu.

Il motivo della linea è che un workflow gira con **il proprio** token, non con quello del chiamante.
Un agent capace sia di scrivere un grafo sia di avviarlo erediterebbe tutto ciò che quel token concede,
qualunque cosa dicessero i suoi permessi. Quindi un agent mette in esecuzione solo un grafo che non
spende nulla oltre la propria portata.

In [modalità demo](/it/guide/demo) l'Automator è in sola lettura: puoi consultare i workflow, le loro revisioni e lo storico delle esecuzioni, ma non eseguirne, testarne o salvarne uno.

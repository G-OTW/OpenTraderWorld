# Données de marché et backtesting

Ces modules forment une chaîne : **Historical Data** télécharge l'historique de prix dans des jeux de données locaux ; **Backtest** et **Quant Tools** travaillent sur ces jeux de données, **Charts** trace n'importe quel instrument qu'un connector sert, stocké ou non, et **Scanner** scanne des instruments sur les mêmes connectors. Les quatre exigent que Historical Data soit installé, puisqu'il possède le catalogue de jeux de données qu'ils lisent. **Options** lit ses chaînes directement depuis un connector et n'a besoin d'aucun jeu de données.

## Historical Data {#histdata}

Téléchargez des bougies OHLCV depuis des fournisseurs externes dans des jeux de données stockés dans votre base, ou [importez un fichier](#import) que vous avez déjà. Une fois stockées, les données sont à vous : tracez-les, backtestez-les, exportez-les, sans re-téléchargement.

### Fournisseurs et identifiants

Les fournisseurs sont configurés une fois, de façon centralisée, sous forme de **[data connectors](/fr/config/connectors)** : un compte de fournisseur nommé avec ses identifiants, une limite de requêtes optionnelle, et les modules autorisés à l'utiliser. Historical Data n'a **aucun réglage de fournisseur propre** : le bouton **Connecteurs** dans l'en-tête de page, à côté des onglets *Télécharger* et *Jeux de données*, ouvre le même écran partagé que celui des Paramètres, dans une fenêtre. Quand le connector choisi n'a pas ses identifiants, le formulaire les nomme et propose *Ouvrir les paramètres*, qui ouvre cette fenêtre.

Certains fournisseurs sont **sans clé** (Binance et Binance futures, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo Finance) et fonctionnent immédiatement ; les autres exigent une clé API, et la plupart ont des offres gratuites. Un connector auquel il manque ses identifiants affiche *identifiants requis* et est ignoré jusqu'à ce que vous les renseigniez.

Les appels sortants sont comptés dans **Paramètres → Débit API** pour que vous puissiez surveiller votre usage de l'offre gratuite.

### Téléchargement

Choisissez fournisseur, type d'actif, unité de temps, ticker et plage de dates, puis **Télécharger**. Notes :

- **Les tickers sont vérifiés d'abord.** La zone ticker suggère des symboles du fournisseur pendant la saisie. Au **Télécharger**, chaque ticker doit être résolu chez le fournisseur avant que rien ne soit mis en file : un ticker qu'il ne liste pas est refusé avec les correspondances les plus proches qu'il propose, et rien n'est mis en file. Un fournisseur sans recherche de symbole vérifie plutôt le ticker avec son premier téléchargement.
- Les **futures** utilisent des codes de contrat : base + lettre du mois + chiffre de l'année (`F G H J K M N Q U V X Z` = janv…déc), p. ex. `GCJ5` pour l'or d'avril 2025.
- Les **options** sont construites à partir du sous-jacent, de l'échéance, call/put et du strike.
- **Limites intraday** : Yahoo Finance ne sert les barres intraday que sur une profondeur limitée : 30 jours en 1m, 60 jours en 5m et 15m, 730 jours en 1h. L'historique plus ancien est disponible en **1d / 1w** sans limite. Sur un connector Yahoo, le formulaire vous avertit avant de mettre en file une plage impossible.

::: warning Jeux de données téléchargés avant la v0.0.15
Avant la v0.0.15, un téléchargement ou une mise à jour qui atteignait l'heure courante pouvait stocker la bougie encore en formation, et les mises à jour suivantes démarraient après elle. Un tel jeu de données peut contenir des **bougies incomplètes** (high, low, close et volume tronqués). Retéléchargez-le pour les remplacer. Depuis la v0.0.15, une bougie n'est stockée qu'une fois sa période terminée.

| Fournisseur | Jeux de données pouvant contenir des bougies incomplètes |
|---|---|
| Coinbase, Kraken, Yahoo Finance, Alpaca, Massive, EODHD, Alpha Vantage, Capital.com, Interactive Brokers | téléchargés ou mis à jour avant la v0.0.15 |
| Binance (spot) | téléchargés ou mis à jour avant la v0.0.12 |
| Binance USDⓈ-M, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, OANDA, TradeStation, FOREX.com | aucun |
:::

### Plusieurs à la fois

Un seul formulaire met en file tout un lot : cochez **autant d'unités de temps** que nécessaire et saisissez **plusieurs tickers séparés par des virgules** (`BTCUSDT, ETHUSDT, SOLUSDT`). Un téléchargement est mis en file par couple symbole × unité de temps (3 symboles × 2 unités de temps = 6 téléchargements), tous sur le même connector et la même plage de dates.

Avant d'appuyer sur Télécharger, le formulaire **chiffre le lot** : combien de téléchargements, environ combien de requêtes au fournisseur cela coûte, et le temps minimum que cela prendra (ils s'exécutent l'un après l'autre pour respecter les limites de débit du fournisseur). Quand le connector porte une [limite de requêtes](/fr/config/connectors#request-limits), une petite jauge montre la part de la fenêtre courante déjà dépensée, et la ligne vous avertit quand le lot la dépasse. Ce n'est pas bloqué : le reste attend la réinitialisation du quota et reprend de lui-même.

### Suivre les tâches

Les téléchargements s'exécutent comme des **tâches** d'arrière-plan, tronçon par tronçon, avec une progression en direct. Filtrez les tâches par statut, fournisseur, unité de temps ou ticker ; un lot est groupé sous un en-tête montrant combien de ses téléchargements sont terminés.

- **Une tâche qui a atteint une limite est `waiting`, pas en échec.** La ligne dit pourquoi (*quota atteint* ou *limite de débit du fournisseur*) et décompte jusqu'au moment où elle reprend d'elle-même.
- **Annuler** arrête toute tâche non terminée, et un clic annule **le reste d'un lot**. Une annulation prend effet en moins d'une seconde, même en pleine requête : le tronçon en cours est abandonné et les barres déjà écrites sont conservées.
- **Relancer** sur une tâche en échec, annulée ou partielle la remet en file depuis là où elle s'est arrêtée ; les barres déjà stockées sont conservées.
- Une longue pause et la fin d'un lot déclenchent une notification, poussée vers les [canaux](/fr/config/settings#notifications) accordés à Historical Data.

### Jeux de données

L'onglet **Datasets** liste tout ce qui est stocké : nombre de barres, plage de dates, taille. Filtrez la liste par fournisseur, unité de temps, ticker, tag ou taille minimale (*Min Mo*), et triez-la par taille de fichier. Chaque ligne porte trois boutons vers la suite de la série : **Graphique**, **Backtest** et **Quant**, chacun ouvrant le module sur ce jeu de données. Tout ce qui entretient la série se trouve dans le menu **Plus d’actions** de la ligne :

- **Récupérer les plus récentes** : récupère les barres plus récentes que la dernière stockée (compléter un jeu de données).
- **Actualiser** : un [rafraîchissement planifié](#refresh) de ses dernières barres.
- **Vérifier les trous** : trouve les bougies manquantes, distinguées des jours fériés et des minutes sans échange, et récupère celles que vous choisissez après l'estimation des requêtes.
- **Exporter** en **CSV** ou **Parquet**. Le CSV s'ouvre dans n'importe quel tableur ; le Parquet est les mêmes barres typées et compressées, environ un dixième de la taille, lu par `pd.read_parquet` sans analyse de dates ni devinette de types. Le fichier Parquet porte aussi l'instrument, l'unité de temps et la source dans ses propres métadonnées, donc le réimporter n'importe où dans l'application remplit le formulaire tout seul.
- **Supprimer** un jeu de données (supprime toutes ses barres).

Les téléchargements Capital.com, OANDA et FOREX.com stockent aussi le **bid et l'ask** de chaque bougie ; pour les autres fournisseurs un backtest les récupère quand il [en a besoin](#bid-ask-providers).

Les jeux de données importés figurent dans la même liste, nommés d'après l'origine de leur fichier plutôt que d'après un fournisseur. Leur menu **Plus d’actions** n'a pas *Récupérer les plus récentes* : il n'y a pas de fournisseur derrière eux, et le moyen d'en étendre un est un autre fichier.

#### Rafraîchissement planifié {#refresh}

**Rafraîchir** sur un jeu de données règle la fréquence à laquelle ses dernières barres sont récupérées à nouveau : désactivé, chaque minute, 5 minutes, 15 minutes, heure ou jour, sur une fenêtre des *N* dernières barres (200 par défaut). Chaque passage passe par le connector du jeu de données, une source HTTP personnalisée comprise, respecte son délai entre requêtes et s'arrête à son quota déclaré ; seules les barres dont la période est terminée sont écrites, par-dessus ce qui est stocké. La ligne montre quand il a tourné pour la dernière fois, ou pourquoi il a échoué.

Un jeu de données importé se rafraîchit quand il sait où se trouve son fichier : une **URL** (récupérée sous la même protection contre les adresses privées qu'une source HTTP personnalisée), ou un chemin dans le **dossier d'import** du serveur (`OTW_IMPORT_DIR`, `/data/import` par défaut ; décommentez le volume dans `deploy/docker-compose.yml`). Le fichier est relu avec le mappage de son dernier import, et ses *N* dernières barres sont écrites. Un chemin qui sort du dossier, par `..` ou par un lien, est refusé. Une source push n'a rien à récupérer, et un import sans source n'a rien à lire : les deux refusent un rafraîchissement et le disent.

### Importer votre propre fichier {#import}

**Import** dans l'onglet Datasets lit un historique de prix que vous avez déjà : un dump d'exchange, un export de broker, un tableur, l'archive d'un éditeur. CSV, TSV, TXT, JSON ou **Parquet**, jusqu'à 20 Mo, une ligne par barre.

Le fichier ne quitte jamais votre navigateur entre les étapes et n'est jamais stocké sur le serveur : chaque étape le renvoie, donc il n'y a pas de téléversement à moitié fini à reprendre ou nettoyer.

**Les colonnes sont proposées, vous les confirmez.** Les en-têtes sont comparés à un dictionnaire multilingue (six langues) *et* à l'aspect réel des valeurs, donc `Date;Ouverture;Plus haut;…` et `open_time,open,high,low,close,volume` se mappent tous deux. Un point à côté de chaque colonne indique la confiance du détecteur ; ce dont il n'est pas sûr vous est laissé. Corriger une colonne lui apprend : le fichier suivant avec cet en-tête se mappe tout seul. Les colonnes **ajustées** d'ouverture, haut, bas et clôture (le `Adj Close` d'un éditeur) se mappent sur leurs propres champs et ne sont jamais lues comme le prix.

Un fichier qui empile plusieurs tables (un relevé de broker, chaque ligne étiquetée avec sa section) reçoit un sélecteur **Tableau** : choisissez la table qui contient les barres, ou *Tout le fichier, à plat* pour le lire comme une seule grille.

Un fichier Parquet est lu dans la même grille qu'un CSV, donc la détection des colonnes, l'étape de mappage et l'aperçu fonctionnent à l'identique. Ses types sont respectés : un horodatage INT96 hérité (ce qu'écrivent Spark et les anciens pandas) et un `DATE` deviennent des dates, un `DECIMAL` garde son échelle, un null reste une cellule vide. Le même lecteur sert les imports du Journal et de Portfolio, qui acceptent donc aussi le Parquet.

Les **horodatages** sont lus comme des dates ou des entiers Unix en secondes, millisecondes, microsecondes ou nanosecondes, détectés par colonne et modifiables. Un horodatage texte sans fuseau est lu au décalage que vous choisissez, ce qui décide de *la période* à laquelle appartient chaque ligne, pas seulement de son affichage.

**Ce qui manque est rempli, jamais inventé.** Un fichier avec une seule colonne de prix est une série de clôtures (une VL, un niveau d'indice) : open, high et low sont remplis depuis la clôture, faisant une barre plate, et le formulaire le dit. Une colonne que vous *avez* mappée et qui est vide sur une ligne est une erreur nommant sa ligne, pas un zéro.

Avant que quoi que ce soit soit écrit, l'aperçu rapporte sur tout le fichier : barres, lignes, colonnes, première et dernière date, l'espacement réel de vos horodatages (proposé comme unité de temps), périodes manquantes à cet espacement, lignes partageant une période, barres dont high/low ne contiennent pas open/close, et chaque ligne illisible.

**Ce que le fichier ne peut pas dire, vous le dites.** Un fichier dit "Close" ; il ne dit pas que les barres sont AAPL en journalier. L'import demande donc :

- **Ticker**, **type d'actif** et **unité de temps** (l'unité de temps est pré-remplie depuis l'espacement du fichier).
- **Source** : le broker, la place ou l'éditeur d'où vient le fichier, en texte libre. Elle fait *partie de l'identité de la série*, donc le même instrument exporté par deux brokers reste deux jeux de données au lieu de deux rubans moyennés en un.
- **Nom** et **tags** : vos propres étiquettes, utilisées pour retrouver la série dans le catalogue et la filtrer.

**Importer deux fois est sans danger.** Un réimport atterrit sur le même jeu de données et écrase période par période : même fichier, même résultat. Les périodes qui se chevauchent sont comptées dans l'aperçu avant que vous validiez.

Un fichier Parquet exporté d'ici saute l'essentiel de ce formulaire : il connaît déjà son ticker, son type d'actif, son unité de temps et sa source, et ne remplit que les cases que vous avez laissées vides, donc ce que vous avez saisi l'emporte. Exportez, modifiez dans pandas, réimportez.

Une fois importée, la série est un jeu de données ordinaire : backtests, Quant Tools, enrichissement du journal et proxys de facteurs du portefeuille la lisent comme n'importe quelle série téléchargée.

### Une source HTTP personnalisée {#custom-http}

Un endpoint REST qui répond des bougies en JSON peut être un connector sans aucun code : **Ajouter un connector**, choisissez **Custom HTTP source**, décrivez l'endpoint, puis **Tester la connexion**. Chaque connector de ce type est sa propre source, avec son propre identifiant de fournisseur, donc deux d'entre eux ne partagent jamais un jeu de données.

| Champ | Ce qu'il dit |
|---|---|
| URL template | L'endpoint des barres. `{symbol}` est obligatoire ; `{tf}`, `{from}`, `{to}`, `{limit}` et `{asset_type}` sont remplis quand ils sont présents. `{from}`/`{to}` suivent l'unité de timestamp ; `{from_s}`, `{from_ms}`, `{from_iso}` (et pareil pour `to`) en forcent une. |
| Méthode, corps POST | `GET` ou `POST`. Un corps POST est du JSON avec les mêmes placeholders. |
| Timeframes | JSON de l'unité de temps du graphique vers le jeton propre à la source, p. ex. `{"1m": "1", "1h": "60", "1d": "D"}`. Seules ces unités de temps sont proposées. |
| Rows path | Chemin à points vers les lignes (`data.candles`, `result.0`). Vide quand la réponse est les lignes. |
| Columns | JSON nommant où se trouvent `ts`, `open`, `high`, `low`, `close` et `volume`. Un nombre est une position (chaque ligne est une liste), un texte est une clé (chaque ligne est un objet, ou la réponse est un objet de listes parallèles). `ts` et `close` sont obligatoires ; un open, high ou low manquant fait une barre plate sur la clôture. |
| Timestamp unit | `s`, `ms` ou `iso`. Une heure ISO sans décalage est lue en UTC. |
| Bar stamp | `open` (défaut) ou `close`. Un horodatage de clôture est reculé d'une barre. |
| Daily time zone | Nom IANA de l'endroit où commence le jour de la source (`America/New_York`). Les barres journalières et hebdomadaires sont stockées à minuit de ce jour. |
| Asset types | Groupes séparés par des virgules sous lesquels les barres sont classées. Vide signifie `other`. |
| Bars per request, delay | Le plus de barres qu'une requête renvoie (`{limit}`), et la pause gardée entre deux requêtes. |
| Auth header or query parameter | Où va le credential `auth_value`. La valeur elle-même est un credential scellé, défini depuis le coffre. |
| Symbols, Symbols URL, path, key | Une liste fixe pour la recherche de symboles, ou un endpoint qui en répond une. Sans l'un ni l'autre, saisissez le symbole dans le graphique. |
| Test symbol | Ce que demande **Tester la connexion**. Le test montre les dernières barres analysées, exactement comme un téléchargement les stockerait. |
| Allow private hosts | `true` pour joindre un serveur de votre propre réseau. Par défaut une adresse qui se résout en loopback, link-local ou plage privée est refusée, et l'erreur la nomme. |

Un téléchargement parcourt chaque fenêtre : quand une réponse n'en couvre qu'une partie, le reste est redemandé, et une source encore trop courte après de nombreuses requêtes est une erreur qui nomme *Bars per request*, jamais un trou silencieux. Une ligne illisible est une erreur qui nomme la ligne.

**Préréglages.** *Export preset* sur un connector donne ses réglages en JSON, jamais ses identifiants. Collez-en un sous *Paste a preset* dans le formulaire d'ajout pour monter la même source ailleurs.

Une source HTTP personnalisée passe en direct par interrogation, comme les fournisseurs REST : voir [Flux live interrogé](/fr/modules/charts#polled-live). Un script peut aussi y pousser des barres par un webhook, comme pour une source push ci-dessous.

### Source push {#custom-push}

Une source qu'OpenTraderWorld ne peut pas récupérer (requêtes signées, OAuth, pagination par curseur, protobuf, plusieurs symboles par réponse) est alimentée par votre propre script : **Ajouter un connector**, choisissez **Custom push source**, puis créez un webhook dans [Webhooks](/fr/modules/productivity#webhooks) avec la cible **Historical data** qui lui est liée. Le script envoie du JSON en POST à l'URL du webhook, dans n'importe quel langage.

| Champ | Ce qu'il dit |
|---|---|
| Timeframes | Unités de temps séparées par des virgules auxquelles le script pousse des barres (`1m, 1d`). Un graphique live peut aussi y replier des ticks. |
| Columns, Timestamp unit, Bar stamp, Daily time zone, Asset types | Lus exactement comme pour une source HTTP personnalisée. |
| Symbols | Une liste fixe facultative pour la recherche de symboles. |

Deux charges utiles :

- `{"symbol": "ACME", "timeframe": "1m", "bars": [...]}` : les barres, en liste de listes ou liste d'objets suivant *Columns*. Les barres dont la période est terminée sont écrites dans le jeu de données de `(source, asset type, symbol, timeframe)`, créé à la première écriture. La barre encore en formation atteint les graphiques qui la regardent mais n'est pas stockée : poussez-la de nouveau une fois sa période terminée. Les barres les plus récentes atteignent les graphiques qui les regardent. La réponse donne `written`, `first`, `last` et `forming_skipped` (barres en formation écartées). Une barre illisible fait échouer toute la charge avec la raison ; rien n'est à moitié écrit.
- `{"symbol": "ACME", "tick": {"ts": ..., "price": ..., "size": ...}}` : une transaction, `ts` dans l'unité de timestamp. Elle se replie dans la bougie en formation de chaque unité de temps affichée. Un tick est live seulement : sans graphique qui le regarde il est répondu `ignored` et stocké nulle part, et un graphique qui enregistre stocke les bougies closes qu'il a repliées.

Un `asset_type` facultatif choisit l'un des types d'actifs de la source (défaut : le premier). Un corps fait 64 Ko au plus, donc envoyez un long historique par lots. Une source push ne télécharge rien : le graphique montre ce que le script a envoyé. La démo refuse les pushes.

### Séries de valeurs {#value-series}

Une source peut porter **un nombre par période** au lieu de bougies : CPI, un taux, un indice de sentiment, toute série temporelle. Réglez **Shape** sur `value` sur une source HTTP ou push personnalisée et mappez, dans *Columns*, `period_start` et `value` (tous deux obligatoires) et éventuellement `released_at`, l'instant où la valeur a été publiée. **Frequency** est `1d`, `1W`, `1M`, `1Q`, `1Y` ou `irregular` (chaque ligne est isolée : décisions de taux, publications), et **Unit** est du texte libre. Les unités de temps ne sont pas demandées. Une ligne sans valeur (vide, `null`, `NA`, `N/A`, `NaN`, `.`, `-`) est ignorée et comptée, jamais stockée comme 0 ni comme la valeur précédente ; tout autre texte dans la colonne de valeur est une erreur.

Une source de valeurs n'est pas un marché : ses séries sont stockées dans [Fundamentals](/fr/modules/fundamentals#macro), pas comme jeux de données, et ses symboles sont des codes de série.

- **HTTP.** `{symbol}` dans l'URL est le code de la série. Ajoutez la série depuis Fundamentals (**Add series**, votre source dans la liste des fournisseurs) : elle est récupérée une fois pour vérifier le code, puis rafraîchie avec les autres séries macro.
- **Push.** Envoyez en POST `{"series": "CPI", "observations": [...]}` (lignes selon *Columns*, `"title"` facultatif) au webhook lié à la source. La série est créée à son premier push.
- **Fichier.** L'import stocke de la même façon un fichier mappé avec `shape: value`, sous le code de série que vous donnez.

Une période est stockée une fois : une valeur plus tardive la remplace (la dernière version l'emporte ; pas d'historique de révisions), et une heure de publication manquante n'efface jamais une déjà stockée. Une ligne illisible fait échouer la charge avec son numéro de ligne.

Sur le graphique, une série se trace depuis l'onglet **Data series** de la fiche d'indicateurs (voir [Séries de données sur le graphique](/fr/modules/charts#data-series)).

### Regarder avant de télécharger

Vous n'avez pas à mettre une tâche en file pour savoir si un symbole vaut d'être stocké. Le graphique récupère une fenêtre via un connector et **ne stocke rien** ; quand la fenêtre vous convient, **enregistrez-la** et la tâche de téléchargement normale est mise en file pour exactement cette plage. Enregistrer par-dessus des barres que vous détenez déjà consolide au lieu de dupliquer, donc compléter un jeu de données depuis le graphique est sans danger.

## Charts {#histviz}

Charts a sa propre page : [Charts](/fr/modules/charts).

## Backtest {#backtest}

*Combinez des signaux d'indicateurs, dimensionnez avec pyramidage, mesurez l'avantage.* Choisissez un jeu de données ou tout un portefeuille, définissez des règles, lancez. Sans code.

Un instrument que vous n'avez pas encore stocké est à une recherche : **Chercher un symbole en direct** dans le sélecteur de jeu de données ouvre la recherche d'instruments du graphique, et la fenêtre choisie est téléchargée et stockée dans Historical Data, donc chaque exécution lit les mêmes barres et peut être reproduite. Quant Tools a le même bouton.

### Stratégie

- **Règles d'entrée / de sortie** par sens, construites à partir de comparaisons entre indicateurs, prix et valeurs fixes. Groupez les règles avec **AND** (toutes doivent tenir) ou **OR** (une seule suffit).
- **Direction** : long, short, ou les deux. Options : dériver le côté short comme le miroir du long (opérateurs inversés, niveaux d'oscillateurs en miroir : RSI sous 30 devient RSI au-dessus de 70 ; filtres ADX, ATR et volume conservés tels quels), et **stop & reverse** (inverser la position quand le signal opposé se déclenche).
- **Stop-loss / take-profit** par sens : chacun est une case que vous activez ou désactivez indépendamment (pourcentage de l'entrée moyenne, ou multiple de l'ATR de la dernière bougie close avant l'entrée). Sans règles de sortie, les sorties se font via SL/TP, le stop suiveur ou renversement.
- **Stop suiveur** par sens : un pourcentage du meilleur prix depuis l'entrée ou une distance de prix (*Distance*), éventuellement retenu jusqu'à ce que le trade atteigne ce gain (*Départ à*), avec un passage optionnel au prix d'entrée (*Seuil à*). Son niveau est recalculé à chaque clôture de bougie et ne recule jamais ; la sortie se déclenche en cours de bougie, comme le stop-loss.

### Dimensionnement, compte et coûts

- Dimensionnez en **pourcentage de l'équité** ou en **quantité/lots/contrats fixes**, avec **levier** et **capital de départ**. La quantité fixe **évolue avec le levier**, selon la convention retail, donc un levier de 3 sur une taille fixe de 1 ouvre 3 unités.
- **Pyramidage** : autorisez jusqu'à N entrées empilées quand le signal d'entrée se redéclenche ; SL/TP suivent alors le prix d'entrée moyen. Un ajout est envoyé à l'ouverture, avant que la bougie soit testée : une bougie qui touche ensuite le stop clôt la position que l'ajout a faite, et un stop que l'ajout a déplacé (breakeven) est testé sur cette même bougie.
- **Coûts** : frais (fixes ou % du notionnel, par trade ou par unité) et **spread %**, pour que les résultats ne soient pas fantaisistes. Des frais peuvent être négatifs, pour une remise maker ou un broker qui paie par exécution. Les frais d'entrée sortent du cash à l'exécution, comme un broker les débite, donc l'équité, le drawdown et les ajouts d'une position ouverte sont nets de ceux-ci.
- Les réglages sans sens (pas de capital, une taille ou un levier de zéro ou moins, un contrat sans valeur, une grille impossible à trader) sont refusés avant l'exécution, de même qu'un jeu de données contenant une bougie qui n'en est pas une (un high sous le low, un prix qui n'est pas un nombre), avec cette bougie nommée.

### Dimensionnement (avancé)

Au-delà du pourcentage de l'équité et de la quantité fixe :

- **Risque par trade** : dimensionne pour qu'un stop-loss touché coûte un % fixe de l'équité (exige un stop sur le sens tradé).
- **Kelly fractionnaire** : dimensionne à partir du taux de réussite et du payoff des *N* derniers trades signalés de la stratégie, ignorés compris (un trade à l'équilibre n'est ni un gain ni une perte), multiplié par la fraction choisie et plafonné ; une taille d'échauffement est utilisée jusqu'à ce que la fenêtre se remplisse. Une période perdante met les entrées en pause sans les arrêter définitivement : elles reprennent quand l'avantage revient.
- **Paliers d'équité** : une table de seuils ; le palier le plus haut dont le niveau est ≤ l'équité actuelle fixe la taille.

### Portefeuille (multi-actifs)

Ajoutez plusieurs jeux de données (jusqu'à 8) et exécutez une stratégie sur tous sur une **horloge fusionnée** (tous verrouillés sur la même unité de temps) :

- Un **aperçu d'alignement** montre la longueur de l'horloge fusionnée, la fenêtre de chevauchement, les barres d'échauffement des indicateurs (y compris le recul cumulé d'un indicateur personnalisé enchaîné), et les barres manquantes par actif, avant même que vous simuliez.
- **Limites de portefeuille** : plafonnez le nombre de positions ouvertes et l'exposition totale / par actif. Une position détenue à une ouverture garde sa place là même si elle se clôt plus tard dans cette bougie.
- **Séances** : les actifs dont les bougies s'ouvrent à des heures différentes (un jour crypto à 00:00 UTC, un jour New York à 13:30) agissent dans cet ordre. Un ordre à l'ouverture la plus précoce dimensionne et vérifie ses limites sur la clôture précédente de l'actif plus tardif, pas sur une ouverture qui n'a pas encore eu lieu.
- Une **ventilation par actif** rapporte trades, PnL net, frais, taux de réussite et exposition pour chaque instrument.

### Stratégie de grille

Une échelle de niveaux de prix sur **un seul** jeu de données, entre une borne basse et une borne haute ; chaque cellule achète bas et vend au niveau suivant, **long**, **short** ou **neutre**. Dimensionnez une quantité fixe par niveau ou répartissez un budget total entre les cellules, avec des stops optionnels au-dessus/en dessous de l'échelle. Les résultats rapportent exécutions, allers-retours et inventaire final.

- **Neutre** trade les deux côtés de la ligne centrale : les cellules en dessous achètent et vendent un niveau au-dessus, les cellules au-dessus vendent à découvert et rachètent un niveau en dessous. Il faut un nombre impair de niveaux.
- Un achat ne repose que sur une ligne **sous** la dernière clôture (une vente au-dessus), et s'exécute à la ligne, ou à l'ouverture quand la bougie s'ouvre au-delà. Les objectifs s'exécutent de la même façon.
- Un **stop** sous ou au-dessus de l'échelle s'exécute à son niveau (à l'ouverture sur un gap), après les exécutions que le prix a rencontrées en chemin, puis arrête la grille.
- Sans bornes, l'échelle couvre la plage connue jusque-là : le plus bas et le plus haut des bougies précédant chacune.
- Hors de la fenêtre de trading avec *close*, l'inventaire part à l'ouverture, avant tout autre événement de la bougie.

### DCA (plan d'épargne)

Un troisième mode à côté des règles de signaux et de la grille, pour la façon dont l'argent est réellement investi le plus souvent : un **panier pondéré**, acheté dans le temps, jamais rééquilibré.

- **Pondérations fixes.** Chaque euro déployé est réparti selon les pondérations que vous fixez par ticker. Rien n'est rééquilibré, donc une règle qui se déclenche sur un actif sur cinq déploie la part propre de cet actif.
- **Argent entrant.** Le capital de départ est acheté d'un coup à la première barre de chaque actif. Tout ce qui suit est de l'**argent frais** : un apport récurrent (par barre, jour, semaine, mois, trimestre ou année, investi à l'arrivée ou gardé en cash), et des règles d'achat qui versent un montant quand leur condition tient.
- **Règles d'achat** : un montant fixe, un % du cash, du portefeuille ou du prix de revient, avec un nombre maximal de déclenchements et un délai de réarmement, exécutées à l'ouverture de la barre suivante.
- **Règles de vente** : un % de la position, toute la position, un nombre d'unités ou un montant, déclenchées par un **objectif de gain**, une condition, ou les deux, avec le produit gardé en cash ou retiré.
- Les **conditions** sont les groupes de règles ordinaires du moteur plus deux familles écrites pour ce mode : les **métriques de marché** (baisse depuis le plus haut, hausse depuis le plus bas, variation sur N barres, variation depuis le début, volume relatif) et la **position en cours** (P&L %, dérive depuis le dernier achat, coût moyen, unités, valeur, poids %, cash %, drawdown). Elles sont évaluées par défaut sur un **indice de panier pondéré**, ou par actif, qui n'achète alors que les actifs qui tiennent.
- **Des mesures pour un plan d'épargne**, pas pour une stratégie : drawdown et Sharpe sur la courbe **corrigée des dépôts (pondérée par le temps)**, pour qu'un dépôt ne soit pas lu comme une hausse ; rendement sur l'argent investi ; **TRI** pour le rendement pondéré par l'argent ; et un benchmark du même total apporté déployé en une seule fois au début.

Dimensionnement, pyramidage et stops ne s'appliquent pas ici : les règles propres du plan décident de chaque exécution.

### Fenêtre de trading

Une étape **Filters** décide *quand* la stratégie peut ouvrir, sur l'horloge que vous choisissez : un fuseau horaire nommé (`America/New_York`), qui suit l'heure d'été, ou un décalage UTC fixe, qui ne la suit pas :

- **Jours de semaine** et **séances** (plusieurs par jour, une fin avant son début passe minuit).
- **Calendrier** : ne trader que certaines dates, ou jamais ces dates. *Jamais* l'emporte sur *seulement*.
- Hors de la fenêtre la position est soit **conservée**, soit **clôturée**, et les ajouts de pyramidage peuvent aussi être bloqués. Les entrées sont filtrées ; les sorties, stops et take-profits continuent de tourner à chaque barre.

### Coûts et réalisme d'exécution

- **Slippage** : un nombre fixe de ticks ou un pourcentage du prix, appliqué à chaque exécution.
- **Funding** : un taux annuel constant sur le notionnel ouvert pour les estimations de perp (les longs paient, les shorts reçoivent).
- **Coupe-circuits** : arrêtent le trading après une perte quotidienne maximale (pour la journée) ou un drawdown maximal (pour l'exécution).
- **Profil d'instrument** : tick de prix, pas de lot, quantité minimale et multiplicateur de contrat, pour que tailles et prix s'alignent sur un contrat réaliste. Chaque exécution et chaque stop, objectif, limite et ligne de grille est arrondi sur le tick, contre le trader : un achat paie le tick au-dessus, le stop d'un long se place un tick plus bas.

### Exécution des ordres {#execution}

Comment les stops et objectifs s'exécutent, toujours :

- Un trade est testé face à son stop et son take profit **sur la bougie où il s'ouvre**, pas à partir de la suivante.
- Le **take profit est un ordre à cours limité** : il s'exécute à l'objectif, sans slippage ni spread facturé, dès que le côté qui traite l'atteint (le bid pour un long, l'ask pour un short), ou seulement quand le prix **traverse** l'objectif si vous choisissez cela (Avancé, *Exécution*). Une bougie qui **s'ouvre au-delà de l'objectif** l'exécute à cette ouverture, avant tout autre événement de la bougie.
- Le **stop loss est un ordre stop** : il s'exécute au stop, ou à l'ouverture quand la bougie le dépasse en gap, et paie spread et slippage.
- Quand une bougie atteint **à la fois** le stop et l'objectif et que rien d'autre ne dit lequel est venu en premier, le stop l'emporte.
- Un trade clôturé dans une bougie (stop, objectif, limite) n'est pas rouvert à l'ouverture de cette bougie, un prix d'avant la sortie : une nouvelle entrée attend la bougie suivante.
- Tout signal décidé à une clôture est exécuté à **l'ouverture suivante** : une entrée, la condition de sortie, et *sortir quand l'entrée ne tient plus*. Rien ne s'exécute à la clôture qui a produit sa propre décision.
- MAE et MFE ne comptent que ce que le trade a vécu : de son exécution à sa sortie, jamais le reste de la bougie après son départ.

Options de l'étape **Advanced** (*Exécution*), toutes désactivées par défaut :

- **Ordre d'entrée** : au marché, ou **limite**. Une limite repose sous la référence pour acheter et au-dessus pour vendre, à un décalage (pourcentage, distance de prix ou multiple d'ATR) de la clôture de la bougie du signal ou de l'ouverture de la bougie suivante. Elle reste valide le nombre de bougies que vous fixez, s'exécute au toucher ou seulement quand le prix la traverse, et s'exécute à son propre prix sans slippage (à l'ouverture quand une bougie s'ouvre au-delà). Un signal qui continue de tenir ne déplace pas un ordre en attente. Les ajouts de pyramidage suivent la même règle.
- **Ordre de sortie** : le même choix pour les sorties sur signal (la condition de sortie, et *sortir quand l'entrée ne tient plus*). Une limite de sortie qui ne s'exécute pas à temps soit **passe au marché** à l'ouverture suivante, soit est **annulée**. Un stop-and-reverse reste un renversement au marché.
- **Vérifier l'unité de temps inférieure pour SL/TP** : quand une bougie atteint à la fois le stop et l'objectif, ou qu'une limite s'exécute en milieu de bougie, l'exécution lit une unité de temps inférieure du même instrument (même fournisseur) à l'intérieur de *cette bougie seule* pour voir ce qui est venu en premier. Elle lit d'abord un jeu de données stocké à cette unité de temps, puis des bougies téléchargées par une exécution antérieure, qui sont conservées pour les exécutions suivantes. *Auto* prend l'unité de temps stockée la plus fine, sinon la plus fine que le fournisseur sert en une requête par bougie. Les bougies d'unité inférieure qui ne correspondent pas à la bougie (extrêmes différents) ne sont pas utilisées.
- **Télécharger les bougies d'unité inférieure manquantes** : avec cette option, les bougies dont une exécution a besoin et qu'elle ne détient pas sont téléchargées auprès du fournisseur, et seulement celles-là. Après une exécution, un avis dit combien de bougies se sont réglées en stop faute de celles-ci, avec le coût (requêtes et temps) et une case pour les récupérer. Un téléchargement jusqu'à environ 4 minutes démarre de lui-même dans une fenêtre de progression ; un plus long vous attend, avec la limite de débit du fournisseur et le quota restant sur son connector, car il peut échouer s'il n'en reste pas assez. L'exécution rejoue ensuite avec les bougies téléchargées. Quand le fournisseur refuse (pas de permission ou d'abonnement pour ces données, une clé, une limite de débit) ou échoue trois fois de suite, l'exécution cesse de le solliciter et le dit à côté des résultats. Un [bot](/fr/modules/robots) avec l'option télécharge les bougies sous la bougie qui vient de clore quand elle en a besoin, en attendant un instant que le fournisseur les publie ; sans l'option, ou quand elles ne viennent jamais, le stop l'emporte.
- **Utiliser les prix bid/ask** : les exécutions lisent le bid et l'ask au lieu du mid et du spread (un achat au marché paie l'ask, le stop et l'objectif d'un long se déclenchent sur le bid). Ils sont récupérés auprès du fournisseur uniquement pour les bougies où une exécution peut avoir lieu, de la façon la plus simple qu'il offre (voir le tableau ci-dessous), et conservés pour les exécutions suivantes. Une courte récupération démarre d'elle-même après l'exécution, une longue demande d'abord, avec la même fenêtre de progression que l'unité de temps inférieure. Une bougie sans bid/ask utilise le spread, et le résultat dit combien. Les fournisseurs sans bid/ask historique laissent l'option désactivée et disent pourquoi.
- **Frais maker séparés** (dans le bloc Coûts) : les exécutions limite (limites d'entrée et de sortie, take profit) paient leurs propres frais, négatifs pour une remise.
- **Prix bruts** : actions et ETF sont cotés sur des barres ajustées des splits et dividendes quand le fournisseur les donne (Yahoo, EODHD, Alpaca ; les barres Interactive Brokers arrivent ajustées des splits). Cochez ceci pour exécuter sur les prix tels que tradés. Un jeu de données d'actions sans série ajustée est signalé à côté des résultats.

Le résultat montre les ordres limite placés, exécutés et expirés, combien de bougies avaient à la fois un stop et un objectif à portée et comment elles ont été réglées (unité de temps inférieure ou pire cas), et combien d'exécutions ont été cotées au bid/ask.

#### Bid/ask et prix en direct par fournisseur {#bid-ask-providers}

| Fournisseur | Bid/ask historique (backtest) | Prix en direct (stops, objectifs, limites des bots) | Bid/ask en direct (exécutions des bots) |
|---|---|---|---|
| Capital.com | Bougies bid et ask | Oui | Oui |
| OANDA | Bougies bid et ask | Non, vérifié à la clôture de la bougie | Non utilisé |
| Interactive Brokers | Séries de bougies bid et ask | Oui | Oui |
| FOREX.com | Bougies bid et ask | Non, vérifié à la clôture de la bougie | Non utilisé |
| Alpaca | Cotations à l'ouverture et à la clôture de la bougie (actions, ETF, crypto) | Oui | Oui |
| Massive | Cotations à l'ouverture et à la clôture de la bougie (actions, ETF, options, forex) | Oui | Oui |
| Binance, Binance Futures, Kraken, OKX, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, Coinbase | Aucun, le spread s'applique | Oui | Oui |
| TradeStation, Yahoo, EODHD, Alpha Vantage | Aucun, le spread s'applique | Non, vérifié à la clôture de la bougie | Non utilisé |

Avec des cotations lues à l'ouverture et à la clôture, le spread à l'intérieur de la bougie est leur moyenne autour du high et du low propres de la bougie.

#### Bots sur le prix en direct {#paper-live}

Un [bot de trading](/fr/modules/robots) (ce que sont devenues les sessions paper) lit ses signaux sur des bougies closes, à son unité de temps, et surveille ses niveaux sur le prix en direct entre-temps :

- Le **stop loss, le take profit et les ordres limite** (entrée et sortie) se déclenchent au premier prix en direct qui les atteint, sans attendre la clôture de la bougie. Le **stop suiveur** se déplace toujours à chaque clôture, et le prix en direct le déclenche au niveau fixé alors.
- L'exécution est cotée au bid/ask en direct quand la stratégie utilise le bid/ask, sinon au prix en direct : le spread et le slippage de la stratégie ne sont pas ajoutés, puisque les coûts sont ceux du broker. Elle est **alertée immédiatement**, et l'exécution suivante la rejoue sur sa bougie telle qu'elle s'est produite, sans seconde alerte.
- Un fournisseur sans prix en direct pour l'instrument est nommé dans l'assistant du bot et dans les réglages du bot : là, stops, objectifs et limites sont vérifiés à la clôture de la bougie. Si le flux en direct s'arrête, ou que l'application est hors ligne, la bougie reprend la main et le journal du bot le dit.
- Une entrée est **alertée à la clôture qui donne son signal**. Un ordre au marché est annoncé au prix de cette clôture, avec sa taille (prise sur l'équité valorisée à cette clôture) et son **montant** en argent pour un broker qui prend un ordre en notionnel en unités fractionnaires, puis s'exécute à l'ouverture suivante : au premier prix en direct quand le fournisseur en diffuse un (son stop et son objectif sont alors surveillés en direct à partir de cette exécution), sinon à l'ouverture de cette bougie une fois close. Le prix est mis à jour sans seconde alerte. Un ordre limite est annoncé quand il est placé (*Triggering limit order*), et son exécution est alertée quand elle a lieu.
- Une entrée limite exécutée en direct reçoit son stop et son objectif à l'exécution suivante ; d'ici là cette position est protégée à la clôture de la bougie.

Un bot fait tourner le même moteur que le backtest, avec les signaux, le stop, l'objectif et les options d'exécution de la stratégie, mais pas ses coûts, sa fenêtre de trading, son capital ni son instrument (voir [Lancer en bot](#run-as-robot)). Avec *Télécharger les bougies d'unité inférieure manquantes* ou le bid/ask activé, une exécution récupère ce dont a besoin la bougie qui vient de clore, en attendant un instant que le fournisseur la publie. Le tableau de bord du bot liste les ordres qu'il a en attente.

### Stratégies et indicateurs personnalisés {#strategies-and-custom-indicators}

- **Stratégies nommées** : enregistrez, cherchez, dupliquez et modifiez des configurations de stratégie complètes. La fenêtre **Stratégies** les cherche par nom ou tag, filtre par tag et trie des plus récentes ou des plus anciennes d'abord ; chaque ligne a *Ouvrir*, *Automatiser* (voir [Lancer en bot](#run-as-robot)), dupliquer et supprimer. L'enregistrement demande un nom et des tags, et sur une stratégie déjà enregistrée propose *Enregistrer comme nouvelle* ou *Écraser*.
- **Versions de stratégie** (optionnel) : avec le versionnage activé dans [Paramètres → Versions](/fr/config/settings#versioning), une stratégie enregistrée peut être versionnée depuis le menu d'historique de l'en-tête. Enregistrez une version (datée, avec une note optionnelle), relisez ce que disait chaque étape, restaurez-la (l'état restauré est enregistré comme une nouvelle version, annotée avec la date de la version restaurée, et garde son nom) ou supprimez-la. L'historique s'ouvre dans une fenêtre avec une recherche sur les notes et les dates ; la version correspondant à la stratégie actuelle est marquée. Les notes sont plafonnées à 500 caractères. Les modifications non enregistrées sont enregistrées avant que la version soit prise. Désactiver le versionnage pour une stratégie demande s'il faut conserver ou supprimer ses versions. Supprimer une stratégie qui a des versions demande s'il faut les conserver ; celles conservées peuvent la restaurer depuis **Stratégies supprimées** dans l'en-tête de la fenêtre **Stratégies**. Les agents avec accès en écriture à Backtest peuvent faire de même via [MCP](/fr/config/ai-agents), en enregistrant une version après chaque mise à jour comme un commit.
- **Indicateurs personnalisés** : construisez les vôtres à partir d'étapes nommées, sans code. Chaque étape applique soit un indicateur intégré à une **source** (un champ de prix ou la sortie d'une étape antérieure), soit calcule une **formule** référençant des étapes antérieures par leur nom (`@volume / @vol_avg`, avec `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). Cela permet d'enchaîner des indicateurs : une Hull MA d'un RSI, un MACD d'un RSI, un ratio de volume lissé, etc. Les indicateurs qui lisent des bougies complètes (ATR, Stochastique, ADX, VWAP…) ne s'appliquent qu'au prix, pas à une étape dérivée. La ou les étapes en surbrillance sont la sortie. Les indicateurs personnalisés deviennent des opérandes dans l'éditeur de règles à côté des intégrés, et la bibliothèque est **partagée avec le graphique**, qui trace la même définition ([Indicateurs personnalisés sur le graphique](/fr/modules/charts#custom-indicators-on-the-chart)).

- **Sélecteur d'indicateurs avec recherche** : choisissez les indicateurs dans une liste groupée filtrable à la frappe (dans l'éditeur de règles comme dans le constructeur d'indicateurs personnalisés) au lieu de faire défiler un long menu déroulant.

### Fenêtres de dates et balayages de paramètres (API)

**Fenêtres de dates.** La *Période du backtest* (*Début*, *Fin*) de l'étape **Données** restreint la période simulée de chaque jeu de données sélectionné, chacun limité aux bougies qu'il contient ; laissée vide, l'exécution utilise toutes les données. C'est ce dont ont besoin la validation walk-forward et le découpage par régimes : exécutez 2019 à 2021, puis 2022 à 2024, et comparez. Via l'API, la même fenêtre est `from` / `to` sur une exécution (et sur l'aperçu d'alignement), `to` incluant toute la journée.

Les **balayages de paramètres** vivent dans l'API plutôt que dans le formulaire. Ils existent pour l'[assistant](/fr/modules/agent) et pour quiconque pilote l'application via [MCP](/fr/config/ai-agents) :

- **`POST /api/backtest/sweep`** : exécute une grille de paramètres côté serveur et renvoie **chaque essai**, avec le nombre d'essais. Les chemins de la grille pénètrent dans les tableaux (`long.entry.conditions.0.left.period`), donc les périodes d'indicateurs sont balayables ; plafonné à 4 axes et 64 essais.

Un balayage renvoie aussi un **Sharpe dégonflé** : le Sharpe que le meilleur de N stratégies *sans valeur* atteindrait vraisemblablement, vu l'ampleur de la variation de ces essais précis. Comparez le gagnant à cette barre, pas à zéro : sur de vraies barres journalières, le meilleur de huit croisements de moyennes mobiles à 0,59 face à une barre de sélection de 0,70 signifie *aucune preuve d'un avantage*, ce que le maximum seul aurait caché.

Il renvoie aussi la **probabilité de surajustement du backtest** (PBO) de la grille : les courbes d'équité des essais sont découpées en 16 blocs, chaque moitié sert une fois d'ensemble in-sample et une fois d'ensemble out-of-sample, et la PBO est la part des découpages où le gagnant in-sample se classe dans la moitié basse en out-of-sample. L'onglet [Compare](#quant) de Quant calcule le même chiffre sur des exécutions enregistrées.

### Optimiseur

Prenez une exécution terminée et **faites varier ses paramètres** : longueurs et seuils d'indicateurs par sens, stops (stop suiveur compris), dimensionnement, coûts, limites de portefeuille, réglages de grille, et quels jours de semaine exclure (chaque sous-ensemble est essayé). Chaque paramètre reçoit un de / à / pas, et l'en-tête compte les variantes à mesure que vous élargissez, plafonné pour qu'une grille reste finie.

- **Avant le démarrage**, il estime le coût à partir de ce que les exécutions passées ont mesuré sur votre machine : millisecondes par variante, workers, durée totale. Vous pouvez arrêter à tout moment et garder ce qui a été calculé.
- **Classement** sur la métrique que vous choisissez (Sharpe, Sortino, rendement, P&L net, profit factor, taux de réussite, espérance, trade moyen, drawdown max, trades) ; n'importe quelle colonne retrie ensuite. Avec un découpage out-of-sample, chaque chiffre classé est celui **in-sample**, et le rendement out-of-sample est affiché mais jamais classé : un gagnant choisi dessus l'aurait vu.
- **L'analyse** montre la dispersion de la métrique choisie sur toutes les variantes : pire, moyenne, meilleure, et combien sont sorties positives. Un seul bon chiffre ne veut pas dire grand-chose si ses voisins sont terribles. Par paramètre, elle montre la moyenne obtenue par chacune de ses valeurs et sa meilleure : un paramètre dont les barres ont toutes la même hauteur n'a pas compté.
- **Nuage 3D** trace un point par variante sur trois axes de votre choix (une métrique ou un paramètre balayé), coloré gagnant, perdant ou neutre. Glissez pour tourner, molette pour zoomer, resserrez chaque axe avec son curseur, et cliquez sur un point pour ouvrir cette variante.
- **Décote pour tests multiples** : mesurée sur les bougies par an que les données ont réellement (un marché 24h/24 a environ cinq fois plus de bougies horaires qu'une action), le meilleur Sharpe est montré face à la **barre de sélection**, le Sharpe que le meilleur d'autant de stratégies *sans valeur* atteindrait vraisemblablement. En dessous de la barre, essayer autant de variantes suffit à expliquer le gagnant.
- Cliquez sur une variante pour lire son **backtest complet**, rejoué depuis ses propres réglages. Rien n'est stocké tant que vous ne la **gardez** pas dans l'historique.

### Découpage out-of-sample

Découpez les données en une tête **in-sample** et une queue **out-of-sample** ; la stratégie tourne sur les deux et les deux blocs de statistiques (rendement, profit factor, taux de réussite, drawdown max, trades) sont montrés côte à côte. Un grand écart entre les colonnes est un signe de surajustement.

### Lancer en bot {#run-as-robot}

*Une exécution terminée, laissée tourner vers l'avant.* **Lancer en bot** sur un résultat, ou **Automatiser** sur une stratégie enregistrée dans la fenêtre **Stratégies**, ouvre l'assistant de [Trading Bots](/fr/modules/robots), où se règlent les instruments, le compte, le capital, les garde-fous, la planification et les notifications. Les sessions paper vivent désormais là, avec leurs données, autorisations et canaux ; un ancien lien de paper ouvre la page du bot.

Un bot fait tourner le moteur de backtest ordinaire, à ses propres conditions :

- **Seuls les signaux sont figés.** Les entrées, sorties, stop et objectif de la stratégie sont gardés tels qu'ils ont tourné ; modifier la stratégie ensuite ne change rien au bot tant que vous ne le mettez pas à jour. L'argent est celui du bot : son allocation, sa part par position, son levier et ses entrées par position (une sur un compte broker). Ses exclusions remplacent la fenêtre de trading de la stratégie. Frais, spread, slippage et funding sont laissés au broker, et le pas de cotation, la valeur du point et le pas de taille viennent de la place.
- **Ses propres instruments.** L'étape *Instruments* de l'assistant choisit ce que trade le bot, chacun avec sa source de données, modifiable ensuite.
- **Il démarre maintenant, pas dans le passé.** Un bot à signaux n'agit que sur la dernière bougie close : ce que la fenêtre montre avant n'est jamais enregistré ni alerté, et les positions qu'il prend sont reportées telles qu'elles ont été exécutées. Un bot de grille ou DCA amorce son book depuis la fenêtre une seule fois, résumé en un seul événement.
- **Sur l'horloge de la stratégie.** Le bot tourne à chaque clôture de l'unité de temps de sa stratégie et décide sur la bougie qui vient de clore. Il **télécharge la bougie qu'il attend**, une fois close ; une exécution qui ne trouve aucune nouvelle bougie ne coûte rien. La planification réglée dans l'assistant prévoit un **rapport de statut**, pas les exécutions.
- **Première exécution à la création.** Le bot tourne aussitôt, dans une fenêtre qui suit le téléchargement de son historique (*Continuer en arrière-plan* pour la fermer). Sur un compte broker, la même fenêtre propose ensuite de l'*Armer*.
- **Exclusions** : jours entiers, plages horaires et plages de dates dans le fuseau horaire du bot, où il n'ouvre rien et gère toujours ses sorties. Avec *Sortir du marché*, il annule aussi ses ordres et clôture ses positions quand une période commence.
- Ses stops, objectifs et limites sont surveillés [sur le prix en direct](#paper-live) entre les clôtures.

### Résultats

- Statistiques principales : rendement (vs **buy & hold**), PnL net et frais, taux de réussite, profit factor, espérance, drawdown max, Sharpe/Sortino. Sur un portefeuille, le buy & hold est un panier équipondéré de ses actifs.
- Des **avertissements** au-dessus des résultats disent ce que cachent les chiffres : aucun trade ouvert (avec ce qu'il faut vérifier), moins de 30 trades, des trades qui durent environ une bougie, une exécution sans coûts, une queue out-of-sample sans trade.
- **Trous dans les données.** Aucun trade n'est porté à travers une plage de bougies manquantes : un trade coupé par l'une d'elles est écarté des résultats, compté et listé (*Afficher les trades exclus*). Chaque trou dit s'il n'est pas encore téléchargé, en cours de téléchargement, ou sans données chez le fournisseur, et *Télécharger les données manquantes* met les téléchargements en file depuis le résultat.
- **Courbe d'équité** superposée au prix avec marqueurs d'entrée/sortie.
- Un **résumé de performance** complet (profit/perte brut, payoff ratio, plus gros gain/perte, nombre maximal de gains/pertes consécutifs, barres moyennes en trade…) et la **liste complète des trades** avec **MAE/MFE** par trade (pire perte ouverte / meilleur profit ouvert pendant le trade), filtrable, et motifs de sortie (signal estompé, signal de sortie, stop-loss, stop suiveur, take-profit, renversé, reset de grille, fenêtre fermée, fin des données).
- **Analyses** sur une exécution enregistrée lit ses trades à la recherche de constats utiles, voir [Analyses](/fr/modules/journal#insights).
- **Historique** garde chaque exécution de lui-même, les 300 dernières ; une exécution que vous étoilez, ou nommez avec *Enregistrer les résultats*, n'est jamais purgée. La fenêtre **Historique** cherche par symbole ou nom, affiche *Tout* ou *Étoilées* et propose par exécution *Charger les réglages*, *Rapport*, étoiler et supprimer, plus *Vider l'historique*. Le menu **Rapports** d'une exécution terminée l'exporte en entier, par sens et par actif : un **PDF** avec chaque graphique (*Imprimer / PDF* ouvre la page du rapport pour que votre navigateur l'imprime), ou du **Markdown** avec les seuls chiffres (*Télécharger .md*). Aucun ne contient la liste des trades ; le fichier est nommé d'après la stratégie et le moment de l'export.

## Quant Tools {#quant}

Analyses sur vos jeux de données, vos backtests enregistrés et, pour les dérivés, directement depuis un fournisseur. Les onglets forment six groupes.

Quels onglets ont besoin de quoi :

- **Asset** et **Multi-asset** lisent des jeux de données [Historical Data](#histdata) stockés. **Chercher un symbole en direct** dans le sélecteur en stocke un sur-le-champ, comme dans [Backtest](#backtest).
- **Strategy** lit des exécutions [Backtest](#backtest) enregistrées.
- **Sizing** et **Calculators** prennent des nombres que vous saisissez (le ciblage de volatilité lit aussi un jeu de données).
- **Derivatives** lit un [connector](/fr/config/connectors) Interactive Brokers ou Massive accordé à Quant.

### Asset

Un jeu de données et une fenêtre de temps, partagés par chaque onglet du groupe.

- **Risk** : volatilité historique annualisée, drawdown max, **Value at Risk** et **Conditional VaR** à votre niveau de confiance. La queue au-delà de la VaR est estimée de trois façons (normale, Cornish-Fisher, un ajustement de Pareto généralisée sur les pires pertes). Un tableau liste les pires drawdowns avec leur profondeur, leurs dates, et les barres nécessaires pour atteindre le creux et pour récupérer, car un seul chiffre de drawdown max cache le temps qu'il a fallu pour combler le trou.
- **Statistics** : quel genre de série c'est.
  - Distribution face à une normale de même moyenne et volatilité : asymétrie, excès de kurtosis, un graphique QQ.
  - Dépendance sérielle : autocorrélation des rendements et des rendements absolus, avec p-values de Ljung-Box. Les rendements en montrent rarement, les rendements absolus généralement : c'est le regroupement de volatilité.
  - Tendance ou retour à la moyenne : Hurst (R/S et DFA), ratios de variance par horizon, et demi-vie du prix.
  - Stationnarité : ADF et KPSS, lus ensemble.
  - Si le ratio de Sharpe se distingue de la chance : t-stat, Sharpe probabiliste, longueur minimale d'historique.
- **Volatility** :
  - Cinq estimateurs sur les mêmes barres. Close-to-close n'utilise que les clôtures ; Parkinson, Garman-Klass, Rogers-Satchell et Yang-Zhang lisent aussi l'amplitude de la barre.
  - Leurs trajectoires glissantes.
  - Un **cône de volatilité** qui dit si la lecture d'aujourd'hui est haute ou basse pour son horizon.
  - Une prévision **GARCH(1,1)** avec sa persistance et la demi-vie des chocs.
- **Regimes** :
  - Un modèle de Markov caché gaussien découpe les rendements en 2 à 4 états, le plus calme d'abord, et ombre le graphique de prix selon l'état le plus probable.
  - Rendement, volatilité, temps passé et séjour typique de chaque état.
  - Les probabilités de transition, et l'état dans lequel le marché est le plus probablement maintenant.
- **Events** : choisissez une condition (gap, grosse clôture, croisement SMA ou RSI, nouveau plus haut ou plus bas sur N barres, série, pic de volume) et voyez ce que le marché a fait ensuite.
  - Rendements futurs à plusieurs horizons face à la référence inconditionnelle sur les mêmes barres, avec une p-value par horizon.
  - Le chemin moyen autour de l'événement.
- **Seasonality** :
  - Une heatmap mois × jour de semaine du rendement moyen, de la volatilité, de l'amplitude de barre ou du volume, plus des bandes par mois, jour de semaine et (intraday seulement) heure.
  - Chaque cellule montre sa taille d'échantillon et son taux de réussite. L'horloge horaire est en **UTC**.

### Multi-asset

Deux jeux de données ou plus avec la même unité de temps.

- **Portfolio** : matrice de corrélation, **frontière efficiente** (un nuage d'allocations aléatoires ; cliquez sur le point Sharpe max ou volatilité min pour lire ses poids) et **risk parity**.
- **Pairs** :
  - Cointégration (Engle-Granger, et Johansen dans les deux sens) et le spread avec son ratio de couverture, z-score et demi-vie.
  - Corrélation et bêta glissants.
  - Corrélation lead-lag et causalité de Granger, pour voir si une série bouge en premier.
- **Basket** :
  - **PCA** : combien de paris indépendants le panier contient réellement.
  - Un **dendrogramme** de corrélation : qui bouge ensemble.
  - Une allocation **hierarchical risk parity**.
  - Un tableau de force relative sur 1, 3, 6 et 12 mois.
  - Un stress test qui maintient une pondération à travers chaque crise passée que couvrent les données (2008, 2020, 2022 et d'autres).
- **Regression** :
  - Les rendements d'un actif sur un ou plusieurs jeux de données de facteurs (un indice, des obligations, l'or, un secteur).
  - Alpha avec son t-stat, bêta de chaque facteur, R², tracking error et ratio d'information.
  - Capture à la hausse/à la baisse et bêta glissant.

Mélanger les classes d'actifs est possible, y compris des fournisseurs différents : les barres sont appariées par la **période** à laquelle elles appartiennent, pas par l'horodatage que le fournisseur leur a donné. Une bougie journalière crypto s'ouvre à 00:00 UTC et une d'action US au début de la séance de New York, et les deux sont le même jour. Deux choses en découlent, et le panneau dit laquelle s'est appliquée :

- Un panier qui mélange un marché 24h/24 7j/7 avec un marché à horaires de bourse est mesuré **à la semaine**. Aligné au jour, le mouvement de week-end de l'actif continu tomberait sur la même ligne que le lundi de l'autre et sous-estimerait à quel point ils bougent réellement ensemble.
- L'annualisation est **comptée sur l'horloge** plutôt que supposée : les mêmes jeux de données journaliers font 252 périodes par an sur une bourse et 365 sur un marché 24h/24 7j/7.

Les jeux de données intraday font exception : des barres 4h ancrées sur une séance de trading et des barres 4h ancrées sur l'horloge sont à 90 minutes d'écart, donc un panier intraday multi-fournisseurs est refusé plutôt qu'approximé. Utilisez des jeux de données journaliers, ou un seul fournisseur pour tout le panier.

### Strategy

Exécutions de backtest enregistrées. Chaque exécution est rejouée sur le serveur pour régénérer ses trades exacts.

- **Monte Carlo** : rééchantillonne les trades d'une exécution des milliers de fois (un par un, ou par blocs pour garder les séries ensemble).
  - **Bandes de percentiles** sur le chemin d'équité, l'équité finale et le drawdown max.
  - La probabilité de finir en perte.
  - Un **risque de ruine** : la part des chemins dont l'équité est un jour tombée à un seuil que vous fixez.
  - La vraie courbe d'équité tracée par-dessus.
- **Trades** : ce que valent les trades par unité de risque.
  - Espérance en devise et en **R**, la distribution des multiples de R, et **SQN** (sur 100 trades au plus, avec la notation de Van Tharp).
  - Le nuage **MAE/MFE** : combien de chaleur les gagnants ont encaissé, jusqu'où les perdants ont couru d'abord.
  - 1R est le stop quand l'exécution a un stop en pourcentage, sinon la perte moyenne, et la page dit lequel. Les exécutions grille et DCA n'enregistrent ni MAE ni MFE, donc le nuage est omis pour elles.
- **Compare** : 2 à 20 exécutions sur leurs dates communes.
  - Courbes d'équité rebasées, un tableau de rendement, volatilité, Sharpe et drawdown, et la corrélation de leurs rendements.
  - Le **Sharpe dégonflé** de la meilleure exécution, les autres comptant comme les essais parmi lesquels elle a été choisie.
  - La **probabilité de surajustement du backtest** (PBO, par validation croisée combinatoirement symétrique sur 8 à 16 blocs). Une PBO supérieure à 50 % signifie que le gagnant in-sample atterrit généralement dans la moitié basse en out-of-sample.

### Sizing

- **Taille de position** : à partir de votre capital, entrée, stop et risque (pourcentage ou fixe), la **taille, le notionnel, la marge, l'exposition et le reward:risk**. Il peut **suggérer des stops** à partir d'un jeu de données (volatilité, ATR, swing) et remplir l'entrée depuis la dernière clôture.
- **Kelly** : la fraction de Kelly à partir du taux de réussite et du payoff, avec demi et quart de Kelly. Le Kelly complet maximise la croissance à long terme mais oscille fortement ; la plupart des traders dimensionnent au demi ou au quart.
- **Vol targeting** :
  - Maintenez volatilité cible ÷ volatilité estimée de l'actif, l'estimation étant glissante ou EWMA, plafonnée à un levier maximum.
  - Chaque barre est dimensionnée sur l'estimation connue avant elle, donc il n'y a pas de look-ahead.
  - Montre le poids et les unités à détenir maintenant pour votre équité, et la trajectoire mise à l'échelle face à la détention plate de l'actif.
- **Risque de ruine** : la probabilité qu'un taux de réussite, un payoff et un risque par trade atteignent un drawdown donné, avec un montant fixe ou une fraction fixe risquée par trade. Trois réponses :
  - Les formes fermées : Vince, pour un montant fixe ; la borne de Cramér-Lundberg, pour l'un ou l'autre dimensionnement.
  - Une simulation sur le nombre de trades que vous fixez, avec son erreur standard et la courbe de ruine par nombre de trades.

### Calculators

- **Options** : prix et grecques Black-Scholes-Merton (vega et rho par point, theta par jour), un arbre binomial pour l'exercice américain avec la prime d'exercice anticipé, et la **volatilité implicite** d'un prix coté.
- **Base des futures** : à partir d'un prix spot et d'un prix de future, la base, le portage qu'elle implique par an, le repo implicite, la juste valeur à votre taux et rendement, et le roll yield jusqu'au contrat suivant.
- **Capitalisation** :
  - Où mènent un capital et un rendement par période, avec apports.
  - Le rendement nécessaire pour atteindre un objectif, et combien de périodes cela prend.
  - Le gain nécessaire pour remonter d'un drawdown.
- **Test de Sharpe** : pour un Sharpe cité sans ses données.
  - Se distingue-t-il de zéro, ou d'un benchmark ?
  - De quel historique a-t-il besoin ?
  - Que reste-t-il une fois le nombre de stratégies essayées pris en compte (Sharpe dégonflé, avec asymétrie et kurtosis) ?

### Derivatives

Ceux-ci lisent directement le fournisseur au lieu d'un jeu de données stocké, ils exigent donc un connector **Interactive Brokers** ou **Massive** accordé à Quant.

Une exécution représente des dizaines de requêtes au fournisseur, cadencées par le fournisseur. La page montre les requêtes effectuées sur les prévues et ce qui est en cours de récupération. Ce qui a été récupéré est conservé six heures, donc changer un taux ou une règle de roll recalcule sans redemander au fournisseur.

- **Futures curve** : les contrats à échéance d'un produit (`ES@CME` chez Interactive Brokers, `ES` chez Massive), expirés compris.
  - La **structure par terme** sur la dernière séance terminée.
  - Le **roll yield** entre le contrat proche et le suivant dans le temps.
  - Une série continue qui consiste à détenir le contrat proche et à rouler, rétro-ajustée par ratio pour finir sur le prix d'aujourd'hui, à côté de celle raccordée qui saute à chaque roll.
  - Le roll est une règle de calendrier : le contrat proche est le plus proche avec plus de *N* jours restants.
  - Avec un ticker spot (par exemple `SPX` comme indice), il ajoute la base, le portage `ln(F/S)` par an, le repo implicite, et le mispricing face à la juste valeur au taux et rendement que vous saisissez.
  - Les courbes Massive utilisent le prix de règlement de chaque séance.
- **IV surface** : la chaîne d'options d'un sous-jacent.
  - Quelques échéances réparties entre le nombre minimum et maximum de jours que vous fixez, des strikes out-of-the-money de chaque côté, chaque prix transformé en volatilité implicite Black-Scholes-Merton.
  - Sourires par échéance, **structure par terme ATM**, **risk reversal** et **butterfly** 25-delta, et un contrôle que la variance totale ATM ne diminue jamais d'une échéance à la suivante.
  - Interactive Brokers cote chaque option au dernier point médian horaire, pris à la même heure que le sous-jacent, donc aucun abonnement aux données de marché d'options n'est nécessaire. Massive cote chacune à la clôture de la séance.
  - La page vous indique le nombre de requêtes avant de commencer : sur une clé Massive gratuite (5 par minute) une chaîne prend plusieurs minutes.
- **Implied vs realized** (Interactive Brokers uniquement) : la volatilité implicite à 30 jours du sous-jacent, jusqu'à dix ans en arrière, face à la volatilité close-to-close avant et après chaque jour.
  - La **prime de volatilité** : IV moins la volatilité qui a suivi.
  - **IV rank** et **percentile** sur un recul que vous choisissez.
  - À quel point l'IV a prévu la volatilité réalisée (une régression de la réalisée qui a suivi sur l'IV).
  - La corrélation des variations d'IV avec les mouvements de prix.

## Options {#options}

*Lisez la chaîne d'options d'un sous-jacent, construisez une stratégie, voyez ce qu'elle peut rapporter et ce qu'elle immobilise.* Pour l'analyse uniquement : OpenTraderWorld n'envoie aucun ordre sur options et les refuse sur tous les comptes. Une position optionnelle ouverte peut toujours être clôturée depuis le carnet du courtier.

### Sources

Les chaînes viennent d'un connecteur de données autorisé pour Options : **Interactive Brokers**, **Massive** ou **Alpaca**. Une clé Alpaca gratuite lit le flux indicatif : les trades ont 15 minutes de retard et les bid et ask sont des cotations modifiées, ce que la page indique. Réglez le Market data feed du connecteur sur `sip` avec une offre payante pour obtenir les cotations OPRA. Alpaca n'a pas d'options sur indice et classe les ETF sous Action.

### Chaîne

Choisissez une source et un sous-jacent, puis les échéances et strikes à charger. Un appel lit au plus 8 échéances et 400 contrats. Cliquez sur un contrat pour voir sa cotation, sa valeur, ses grecques à côté de celles du fournisseur, et son payoff. **Colonnes** (la roue dentée) choisit et ordonne les colonnes de la chaîne. À côté du sous-jacent, *Ouvrir sur le graphique*, *Ajouter à une watchlist* et *Télécharger* (son historique, dans Historical Data) agissent dessus sans quitter la page.

Les options sur actions et ETF sont valorisées comme **américaines**, avec exercice anticipé ; les options sur indice comme **européennes**. Une IV vide n'est pas une donnée manquante : la cotation est au niveau ou sous ce que rapporterait l'exercice maintenant, aucune volatilité ne peut donc l'expliquer.

### Dividendes

La chaîne est valorisée avec les **dividendes en cash** de votre fournisseur de dividendes Fundamentals : ceux annoncés, puis le rythme du titre prolongé et marqué comme projeté. Décochez *Valoriser avec les dividendes en cash* pour saisir un rendement à la place.

### Constructeur

Partez d'un modèle du guide, de la chaîne ou de zéro. **Stratégies enregistrées** garde les jambes sous un nom avec des notes : rechargez-en une, dupliquez-la, supprimez-la, ou ajoutez-la à la comparaison (*Comparer*) pour tracer son payoff par-dessus l'actuel. Le payoff montre la position à l'échéance, à une date de votre choix, et tout au long du chemin vers l'échéance. Les jambes d'échéances différentes sont lues à la première échéance, les plus lointaines étant valorisées par le modèle : leurs extrêmes sont donc des estimations.

- **Décalage d'IV** déplace la volatilité de chaque jambe du même montant.
- **Sticky strike** garde la volatilité de chaque strike quand le spot bouge. **Sticky delta** la déplace le long du smile de la chaîne chargée.
- **Pouvoir d'achat** est une estimation Reg T par stratégie. Votre courtier peut demander davantage, et la marge de portefeuille fonctionne différemment.
- **Assignation anticipée** : une option américaine vendue peut être assignée n'importe quel jour. Le Constructeur signale un Call vendu dont la valeur temps est inférieure au prochain dividende, un Put vendu dont la valeur temps est inférieure aux intérêts sur son strike, et toute option vendue dans la monnaie à moins d'une semaine de l'échéance. Le contrôle lit le prix de chaque jambe : l'absence d'alerte ne signifie donc pas l'absence de risque.
- **Probabilité de gain** est une estimation du modèle, pas de vraies chances. Les résultats réels sont souvent inférieurs.
- **Commissions, frais et slippage ne sont pas comptés** : aucun connecteur ne les publie.

### Volatilité

Les panneaux surface d'IV et historique d'IV de Quant Tools. Ils utilisent Black-Scholes : leurs IV peuvent donc différer légèrement de celles de la chaîne.

## Scanner {#scanner}

Le Scanner surveille une liste d'instruments à chaque bougie clôturée et vous prévient quand vos conditions sont réunies. Il ne passe jamais d'ordre : une touche renvoie vers le graphique. Il demande Historical Data, lit à travers les [data connectors](/fr/config/connectors) accordés au Scanner et notifie sur les [canaux](/fr/config/settings#notifications) qui lui sont accordés.

### Items et ruches

- Un **item** est un instrument sur un connecteur à une unité de temps. Ajoutez des items depuis la recherche de symboles, ou importez une liste du graphique ou une watchlist.
- Un symbole de watchlist n'est ajouté que sur une correspondance exacte sur exactement un connecteur accordé au Scanner. Les autres sont listés avec la raison, à ajouter depuis la recherche.
- Une **ruche** regroupe des items, et un item peut être dans plusieurs. Un item prend la couleur de sa première ruche, sauf s'il a la sienne.
- Une ruche contient jusqu'à 200 items par défaut (de 1 à 2000, réglable dans l'onglet Ruches). Chaque item est lu une fois par bougie, donc une grosse ruche, c'est beaucoup de lectures.

### Signaux

Un signal est une condition réutilisable, construite de l'une de quatre façons :

- **Signal** : des conditions sur les prix et les indicateurs, les mêmes que les backtests et les alertes du graphique, plots Pine Script de votre bibliothèque compris. Un signal qui lit un script est jugé sur les 400 dernières bougies clôturées.
- **Événement** : mouvement depuis l'ouverture (de la séance, ou du jour dans un fuseau horaire), mouvement sur un nombre de bougies, nouveau plus haut, nouveau plus bas, gap, pic de volume, expansion du range. Un seuil se déclenche sur la bougie qui le franchit, pas sur chaque bougie au delà. Une fenêtre qui commence en milieu de séance ne connaît pas l'ouverture, elle reste donc muette.
- **Figure** : avalement, pin bar, inside bar, outside bar, doji, marteau, étoile filante, retournement en trois bougies, cassure, consolidation, plus hauts et plus bas croissants, plus hauts et plus bas décroissants. La règle exacte de chacune est affichée à côté.
- **Horaire** : séances de marché, jours de la semaine, une fenêtre de/à ou une heure précise, dans un fuseau horaire. Seul, c'est un horaire ; avec d'autres signaux, il les conditionne. Une bougie compte à l'heure où elle a clôturé.

**Tester** lance un signal sur les bougies stockées d'un item et dit sur combien il était vrai.

### Alertes

Une alerte scanne un item ou une ruche avec un ou plusieurs signaux, et chaque signal doit être vrai sur la même bougie clôturée. Pour un OU, créez deux alertes.

- **Prévenir** : un résumé par passage, ou un message par touche. Un **délai** bloque une seconde touche sur le même item pendant ce nombre de minutes.
- **Canaux** : aucun choisi veut dire tous les canaux accordés au Scanner. La notification dans l'application arrive toujours.
- **Lancer maintenant** scanne tout de suite la dernière bougie clôturée de chaque item. Les nouvelles touches sont enregistrées et envoyées sur les canaux de l'alerte, même si elle est désactivée. Le délai s'applique, et le scan planifié ne les répète pas.
- Une touche est enregistrée une fois par alerte, item et bougie, gardée 90 jours, et listée dans **Touches** avec ses valeurs et un lien vers le graphique.
- Un problème (ruche supprimée, ruche au delà de son plafond, item illisible) est affiché sur l'alerte et notifié une fois, puis une fois de plus quand il disparaît.

Le scan tourne chaque minute. Un item n'est lu que si une nouvelle bougie a clôturé depuis la dernière vue : depuis son jeu de données stocké quand il est à jour, sinon avec une petite requête à travers son connecteur.

### Tableau

Le **Tableau** contient des tableaux nommés, affichés en onglets, et seul celui ouvert se charge. Un tableau est un ensemble de vues, et une vue montre une ruche en **grille**, en **alvéoles** ou en petites **courbes** (les 48 premiers items).

- **Couleur selon** : variation sur la bougie, variation depuis l'ouverture, volume face à sa moyenne, fraîcheur de la dernière touche, ou signal allumé ou non.
- **Trier par** ordonne les items, et **Touches seulement** masque ceux qui n'ont pas touché.
- **Direct** suit le prix en direct tant que la page est ouverte, jusqu'à 100 items par tableau. Au delà, et pour les items dont le connecteur ne diffuse pas en direct, les valeurs restent sur la dernière bougie clôturée et le tableau le dit.

En [mode démo](/fr/guide/demo), les alertes et les réglages sont en lecture seule, le direct est coupé et les items sont limités aux jeux de données stockés.

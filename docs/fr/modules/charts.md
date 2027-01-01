# Charts {#histviz}

Affichez le graphique de n'importe quel instrument servi par vos [connectors](/fr/config/connectors), téléchargé ou non. Les barres déjà stockées sont lues dans votre base, seules les manquantes sont récupérées. Rien n'est stocké sans votre demande.

Charts exige que le module [Historical Data](/fr/modules/market-data#histdata) soit installé.

## Trouver un instrument

Cliquez sur le **symbole en haut à gauche d'un graphique**. Une seule recherche couvre tous les connectors accordés à Charts, et chaque résultat indique le sien. Vous pouvez filtrer par type d'actif et cocher ou décocher des connectors dans la même fenêtre. Sans recherche, elle liste vos instruments récents et stockés.

- **Ouvrir un fichier sur le graphique** (le bouton d'import) affiche un fichier de barres via le formulaire d'[import](/fr/modules/market-data#import). Il dure le temps de la session, sauf si vous cochez *Conserver dans Données Historiques*.
- **Futures chez Interactive Brokers** : la **série continue** (`MNQ@CME`) est listée avant les échéances datées. Sur un contrat daté, les barres antérieures à son passage en échéance principale viennent de la série continue, décalées de l'écart de prix entre les deux. Le graphique marque où elles s'arrêtent (*Continu*).

## Espaces de travail {#workspaces}

Un espace de travail est une grille de graphiques, de 1x1 à 3x4. Choisissez les lignes et les colonnes dans la barre d'outils, glissez les séparateurs pour redimensionner, agrandissez un graphique, ou utilisez **Organiser** pour en échanger deux. Chaque graphique a son instrument, son unité de temps, son type et ses indicateurs.

- **L'enregistrement** est manuel : *Enregistrer* (<kbd>Ctrl/⌘+S</kbd>), *Enregistrer comme nouveau workspace* et *Revenir au dernier enregistrement*. Vous êtes averti avant de quitter des modifications non enregistrées.
- **Synchro du réticule** : *Aucune*, *Verticale* (le temps), *Horizontale* (le prix) ou *Les deux*.
- **Groupes liés** : donnez la même couleur à des graphiques avec leur bouton de liaison et ils partagent le symbole et le réticule, ainsi que la période visible s'ils sont sur la même unité de temps.
- **Horloges** : *Ajouter un fuseau horaire*, depuis l'horloge de la barre du bas.

## La liste d'instruments {#rail}

La liste de gauche contient deux sortes de listes. Cliquez sur une ligne pour l'afficher dans le graphique actif, ou glissez-la sur un autre.

- **Listes du graphique**, créées avec `+`, et vos instruments **Récents**.
- **Les listes du module Watchlists**, en lecture seule ici. En modifier une crée une copie dans les listes du graphique. *Copier cette liste dans les listes de suivi* fait l'inverse. Une ligne cotée par un connector s'affiche uniquement sur ce même connector.

## Charger l'historique

Un graphique s'ouvre sur les **1500 dernières barres**. Le bouton au bord gauche charge les plus anciennes, et rien de plus ancien n'est demandé tant que vous ne cliquez pas.

- **Unités de temps** : le menu liste toutes celles du connector. Tapez-en une autre (`7m`, `3D`) pour créer une unité personnalisée. Clic droit sur une unité, ou <kbd>F</kbd> au survol, pour l'ajouter à vos **Favoris**.
- **Marché fermé** : un graphique intraday montre la dernière séance.
- **Cache** : les barres chargées restent dans votre navigateur, voir [Cache des graphiques](/fr/config/settings#chart-cache).

## Diffusion en direct {#live}

Le graphique passe en direct tout seul quand le connector le permet. Le contrôle du direct affiche l'état de la connexion et le retard, et démarre ou arrête le flux. Les barres en direct ne sont pas stockées, sauf si l'instrument est enregistré : les barres closes sont alors ajoutées à son jeu de données.

- Les graphiques d'un même compte partagent une seule connexion au fournisseur.
- Si un fournisseur a plusieurs connectors, choisissez lequel utiliser dans le contrôle du direct.
- Ce que chaque fournisseur diffuse est dans [Diffusion en direct](/fr/config/connectors#live-streaming).

### Flux live interrogé {#polled-live}

Les fournisseurs sans flux en direct (Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com, sources HTTP personnalisées) sont interrogés à intervalle fixe pour leurs dernières barres. Le contrôle du direct affiche alors *interrogé toutes les 15 s*.

L'intervalle est le réglage du connector *Live poll interval (s)* : 15 par défaut, de 5 à 3600. Chaque interrogation est une requête par instrument affiché et compte dans la limite de requêtes du connector ; une fois cette limite atteinte, l'interrogation est en pause jusqu'à sa réinitialisation. La clé gratuite d'Alpha Vantage permet 25 requêtes par jour : elle tient donc quelques minutes.

### Quand le direct ne démarre pas

| Message | Cause | Que faire |
|---|---|---|
| *Identifiants* / *Formule* | Identifiants faux, ou formule sans données en direct (une clé Massive gratuite ne fait que télécharger l'historique) | Corrigez le connector, puis *Réessayer* |
| *Abonnement* | Votre compte n'a pas les données en direct de cet instrument (Alpaca gratuit couvre IEX, pas SIP ni OPRA) | Ajoutez l'abonnement chez le fournisseur, ou choisissez un autre instrument |
| *Symbole* | Le flux en direct ne connaît pas ce symbole | Vérifiez le ticker |
| *Place occupée* | Un autre programme utilise la seule connexion en direct du compte | Fermez-le ; le graphique réessaie tout seul |
| *Non pris en charge* | Cette unité de temps ou ce type d'actif n'est pas diffusé | Choisissez une unité de temps listée par le contrôle |
| *Connecteur non autorisé pour le graphique* | Charts n'a pas le droit d'utiliser ce connector | Accordez-le depuis le lien du message |
| *Lignes de données* presque toutes utilisées | Interactive Brokers limite le nombre de symboles diffusés en même temps | Fermez un graphique ou arrêtez un flux en direct |
| *Connexion* | La connexion est tombée | Rien, elle revient toute seule |

## Types de graphique et réglages

- **Types** : chandeliers, chandeliers creux, chandeliers à volume, barres OHLC, haut-bas, colonnes, ligne, ligne avec marqueurs, ligne en escalier, aire, aire HLC, ligne de base, Heikin Ashi, Renko, range, line break, Kagi, point & figure.
- **Indicateurs** : sur le prix ou dans leur propre panneau. Masquez, réglez ou retirez-en un depuis sa ligne dans l'en-tête du graphique, qui montre aussi sa valeur sous le curseur.
- **Se déplacer** : glissez pour déplacer, molette pour zoomer. La barre de périodes sous le graphique va de `1D` à `All`.
- **Panneaux** : glissez une limite pour redimensionner, double-cliquez dessus pour la réinitialiser, réordonnez avec *Monter le panneau* et *Descendre le panneau*.
- **Les modèles de graphique** enregistrent indicateurs et disposition sous un nom, à appliquer à d'autres graphiques.
- **Les très petits prix** s'écrivent `0.0₅4549` : le petit chiffre est le nombre de zéros.

La roue dentée de chaque graphique ouvre ses réglages, avec *Appliquer à tous les graphiques* :

| Onglet | Ce que vous réglez |
|---|---|
| *Symbole*, *Échelles*, *Fond* | Couleurs, échelle linéaire ou log, côté de l'échelle, grille, séparateurs de jours, clôture précédente, réticule, infobulle, ligne et étiquette du dernier prix, compte à rebours de clôture, lignes bid et ask (graphiques en direct, si le fournisseur les diffuse) |
| *Trading* | L'affichage des positions, des ordres et des exécutions, voir [Sur le graphique](/fr/config/trading#sur-le-graphique) |
| *Données* | **Sauvegarde auto des données** : stocke chaque instrument la première fois que vous l'affichez. Désactivé par défaut |

## Comparer deux instruments

Ajoutez un second instrument à un graphique et choisissez comment lire les deux :

- **Variation en pourcentage** : les deux partent de zéro à gauche de la fenêtre.
- **Ratio** : le premier divisé par le second, à partir de 100. Il monte quand le premier fait mieux.

## Enregistrer le graphique

- **En image** : un PNG du graphique tel qu'affiché.
- **En page** : un fichier HTML avec l'image, les barres, l'instrument, la période et les indicateurs. Il s'ouvre hors ligne. Rien n'est envoyé.

Le type, les indicateurs et les dessins sont enregistrés par instrument sur le serveur peu après chaque modification. Vous les retrouvez dans tout graphique, espace de travail ou navigateur.

## Indicateurs personnalisés sur le graphique {#custom-indicators-on-the-chart}

La fenêtre des indicateurs a quatre onglets : **Catalogue**, **Personnalisé**, **Pine Script** et **Série de données**.

Les indicateurs de l'onglet **Personnalisé** partagent une bibliothèque avec [Backtest](/fr/modules/market-data#strategies-and-custom-indicators). Construisez-en un ici ou choisissez-en un existant, puis décidez s'il va sur le prix ou dans son propre panneau. Sa source peut être un prix, un autre indicateur, une formule ou une [série de données](#data-series) (par exemple `@close / @cpi`). Pour une variation ou une volatilité calculée sur une série de données, réglez **Entre deux valeurs** sur *Nouvelles valeurs seulement*. Supprimer un indicateur de la bibliothèque le retire de tous les graphiques et modèles.

**Pine Script** : collez un indicateur v5 ou v6.

- Il lui faut `//@version=5` ou `6` et `indicator()`. `strategy()` et `library()` sont refusés.
- Non pris en charge : `request.*`, `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*`, `strategy.*`. Un tracé qui en a besoin est une erreur ; ailleurs, c'est ignoré avec un avertissement.
- `alert()` et `alertcondition()` sont ignorés : créez plutôt une [alerte](#alerts) sur le tracé.
- Tout tracé peut servir de condition dans un [backtest](/fr/modules/market-data#backtest).

**Futures** : le pas de cotation, la valeur du point et la devise sont remplis depuis la base [QuantConnect Lean](https://github.com/QuantConnect/Lean) (Apache 2.0) quand vous les laissez vides. Si un contrat est coté sur plusieurs bourses, mettez la bourse dans le ticker (`ES@CME`). Les marges ne sont pas remplies.

## Séries de données sur le graphique {#data-series}

L'onglet **Série de données** liste les séries stockées dans [Fondamentaux](/fr/modules/fundamentals#macro) : FRED, la BCE, une [source de valeurs](/fr/modules/market-data#value-series) ou un fichier importé. Une série est tracée en escalier, dans son propre panneau ou sur les bougies : chaque valeur tient jusqu'à la suivante.

**Placée à** fixe où commence une valeur :

- **Publication** (par défaut) : le jour où elle a été publiée, ou la fin de sa période si la source ne donne pas de date de publication. Le CPI de janvier apparaît en février.
- **Début de période** : le premier jour de sa période, donc avant d'être connue.

## Outils de dessin

Le rail à gauche du graphique contient : ligne de tendance, ligne horizontale et verticale, rayon horizontal, canal parallèle, rectangle, retracement et extension de Fibonacci, texte, bulle, position long et short (entrée, objectif, stop et R:R), et une mesure (prix, pourcentage, barres, temps).

- Glissez les poignées pour modifier. L'**aimant** les accroche à l'open, au high, au low ou à la clôture d'une barre.
- **Les modèles de style** enregistrent un style à réutiliser. L'un d'eux peut être celui des nouveaux dessins.
- <kbd>Ctrl/⌘+C</kbd> et <kbd>Ctrl/⌘+V</kbd> copient un dessin, vers un autre instrument aussi. <kbd>Ctrl/⌘+D</kbd> le duplique. <kbd>Ctrl/⌘+Z</kbd> annule le dernier dessin ou le dernier ordre du backtest rapide.
- Un dessin appartient à l'instrument : il apparaît sur toutes les unités de temps et tous les graphiques de ce symbole.

### La liste d'objets

Elle liste tous les dessins de l'instrument, avec leur prix. Vous pouvez y masquer, verrouiller, supprimer ou réordonner ; l'ordre décide lequel est au-dessus.

## Raccourcis IA {#ai-shortcuts}

Un raccourci est un prompt que vous enregistrez une fois et lancez sur n'importe quel graphique. La réponse du modèle est dessinée sur le graphique au lieu d'être écrite en texte. Il faut un fournisseur configuré dans le [module Agent](/fr/modules/agent#ajouter-un-fournisseur).

Cliquez sur le bouton étincelles à côté d'**Indicateurs** dans la barre du graphique, puis **Gérer…** → **Nouveau raccourci**.

| Champ | Rôle |
|---|---|
| **Prompt** | Ce qu'il faut chercher, p. ex. *les supports et résistances clés des 200 dernières barres*. |
| **Sortie** | **Niveaux** : des prix, en lignes ou rayons horizontaux. **Points** : des points à une date et un prix. **Prévision** : des bougies après la dernière barre, qui sont une supposition du modèle. **Dessins** : uniquement les outils que vous cochez (ligne de tendance, canal, rectangle, Fibonacci, texte…). |
| **Barres envoyées** | De 10 à 5000, 200 par défaut. Si le graphique en contient moins, le jeu de données stocké complète. Plus de barres coûtent plus de tokens, et le fournisseur renvoie une erreur si elles dépassent la limite du modèle. |
| **Envoyer les indicateurs** | Envoie aussi les valeurs des indicateurs visibles sur le graphique. Désactivé par défaut. |
| **Fournisseur**, **Modèle** | Sans changement, le fournisseur de l'agent et son modèle par défaut. |
| **Compétence** | Une des compétences de l'agent, ou votre propre texte, ajoutée aux instructions. |
| **Raisonnement**, **Tokens max** | La durée de réflexion du modèle, et le maximum qu'il peut écrire. Le raisonnement compte dans les tokens de sortie. |

Pour lancer un raccourci, ouvrez le menu et cliquez dessus. Le menu affiche le temps écoulé et un bouton **Annuler** ; une exécution s'arrête d'elle-même après 10 minutes. Il affiche ensuite la durée, les tokens et, si le fournisseur l'indique, le coût.

- Le résultat est fait de dessins ordinaires : masquez, verrouillez ou supprimez-les un par un dans la [liste d'objets](#la-liste-d-objets). **Retirer les dessins IA** supprime ceux de cet instrument et laisse les vôtres.
- Une deuxième exécution s'ajoute à la première, elle ne la remplace pas.
- Une réponse dessine au plus 50 objets, ou 500 bougies pour une prévision.
- Le modèle reçoit votre prompt, la compétence, l'instrument, les barres et les indicateurs si vous les envoyez. Il n'a aucun outil : il ne peut ni lire vos autres modules ni passer un ordre.
- *Answer cut at max tokens* : augmentez **Tokens max** ou baissez **Raisonnement**. Les tokens déjà consommés restent facturés.
- Les appels sont comptés dans **Paramètres → Débit API**, pas dans la **Consommation** de l'agent.

## Alertes {#alerts}

Une alerte surveille l'instrument et vous prévient quand sa condition est remplie, dans l'application et sur les [canaux](/fr/config/settings#notifications) de votre choix (tous par défaut).

Créez-en une depuis la fenêtre des alertes, depuis une ligne horizontale, ou depuis le `+` de l'échelle de prix. Le `+` de l'échelle de temps crée une alerte *à l'heure*, qui se déclenche une fois à cette heure.

**Condition** : deux valeurs et la façon dont elles se rencontrent. Une valeur est un prix, un volume, un indicateur, un tracé Pine Script, une métrique ou un nombre fixe.

| Condition | Se déclenche quand |
|---|---|
| *Croise à la hausse*, *croise à la baisse*, *croise* | la première valeur traverse la seconde. Elle ne se déclenche pas si elle l'a déjà dépassée |
| *Clôture au-dessus de*, *clôture en dessous de* | une barre clôture au-delà du niveau, puis à chaque barre qui le fait |

Exemples : *SMA 9 croise à la hausse SMA 21*, *variation sur 5 barres au-dessus de 3 %*, *volume relatif (20) au-dessus de 2*.

**Où elle est surveillée** :

| Mode | Marche application fermée | Lit |
|---|---|---|
| *Live, app ouverte* (par défaut quand le fournisseur diffuse l'instrument) | Non | le flux en direct |
| *Arrière-plan live* | Oui | le flux en direct. Utilise un des flux du fournisseur |
| *Arrière-plan* | Oui | les barres closes, donc jusqu'à une barre de retard |

- Un Pine Script est toujours lu à la clôture de la barre. Un tracé qui lit au-delà de sa barre est refusé.
- Les indicateurs sont lus sur l'unité de temps du graphique.
- **Fréquence** : une fois, à chaque fois, une fois par clôture de barre, par délai ou par séance. Une date d'expiration est possible.

**Toutes les alertes** les liste pour tous les instruments, avec la date du dernier déclenchement et la raison quand l'une ne peut pas tourner. Vous pouvez les y modifier, mettre en pause, réarmer ou supprimer. Les alertes actives sont aussi marquées sur les échelles ; cliquez sur une marque pour l'ouvrir.

### Trade sur alerte {#trade-on-alert}

Cochez *Envoyer un ordre à un compte de courtage quand cette alerte se déclenche* pour entrer en position, ou sortir de celle que vous tenez. La taille est en *Unités*, *Montant* ou *Risque*. L'entrée, le stop loss et le take profit sont des distances : *Montant*, *% du prix*, *Ticks* ou *ATR 14*.

Faites un **Aperçu** de l'ordre, puis **armez**-le. Il part une fois, puis attend d'être réarmé. Les conditions sur le compte et les refus sont dans [Trade sur alerte](/fr/config/trading#trade-on-alert).

## Broker book {#broker-book}

Synchronisez un [compte broker](/fr/config/brokers) et le graphique affiche une ligne pour chaque position ouverte, à son prix moyen, et pour chaque ordre en attente. Une position sans prix moyen n'a pas de ligne.

C'est en lecture seule et mis à jour quand vous appuyez sur *Synchroniser*. Avec le trading activé sur le compte, vous pouvez aussi déplacer, annuler et clôturer depuis le graphique : voir [Trader depuis le graphique](/fr/config/trading), qui couvre le panneau d'ordres, le [coupe-circuit](/fr/config/trading#risk-limits) et les [garde-fous](/fr/config/trading#guards).

**Marqueurs d'entrée et de sortie** (réglages du graphique, onglet *Trading*, désactivé par défaut) affiche vos exécutions des 30 derniers jours, 7 chez Interactive Brokers.

## Backtest rapide

Tradez un graphique à la main, sans envoyer d'ordre. Activez-le avec le bouton éclair, puis **cliquez sur le graphique pour ouvrir une position et cliquez à nouveau pour la fermer**. Un appui long choisit le sens et la taille, et un clic sur la flèche d'un marqueur l'inverse.

- La session couvre tous les graphiques de l'espace de travail, et ses chiffres sont leur total.
- La taille est en unités, en contrats (fois la valeur du point) ou en notionnel.
- La barre sous l'espace de travail affiche le résultat, **Annuler** et **Remise à zéro**. Dépliez-la pour les onglets **Trades**, **Statistiques** et **Performance**.
- Le R est mesuré sur la pire perte latente de chaque trade, puisqu'il n'y a pas de stop.
- La session dure jusqu'à ce que vous la fermiez ou quittiez la page. Elle n'est jamais ajoutée au [Journal de trading](/fr/modules/journal).

Le bouton **Backtest** ouvre l'instrument dans [Backtest](/fr/modules/market-data#backtest), et le stocke d'abord si besoin.

## Quand des données manquent

Un avis au-dessus du graphique donne la raison. Les barres arrivées restent à l'écran.

| Raison | Ce qui s'est passé |
|---|---|
| **auth** | L'identifiant du connector manque ou est refusé. |
| **quota** | Le connector a atteint sa propre [limite de requêtes](/fr/config/connectors#request-limits). |
| **rate_limit** | Le fournisseur a freiné la requête. |
| **symbol** | Le fournisseur ne connaît pas ce ticker. |
| **depth** | Le fournisseur ne sert pas d'historique aussi ancien sur cette unité de temps. |
| **empty** | Aucune barre dans cette fenêtre. |
| **history_start** | Pas de barres plus anciennes : l'historique du fournisseur commence ici. |
| **provider** | Toute autre réponse du fournisseur. |

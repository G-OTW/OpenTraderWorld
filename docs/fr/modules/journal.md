# Trading Journal

Consignez chaque trade, dans n'importe quelle devise, et obtenez des statistiques de performance honnêtes : courbe d'équité, taux de réussite, espérance, profit factor, drawdown, Sharpe et plus. Le journal est organisé en onze onglets : **Breakdown**, **Analytics**, **PnL Calendar**, **Trades**, **What-if lab**, **Strategies & capital**, **Tags**, **Templates**, **Fees & currency**, **Import**, **Pending tasks**.

## Catégories

Les trades vivent dans des **catégories** : des dossiers comme *Scalping crypto* ou *Actions long terme*, chacun avec sa couleur, son capital et ses statistiques. Créez-les avec **+** à côté de **Catégories** dans la barre latérale, affichée sur Bilan, Analyse, Calendrier PnL, Trades et Labo et si ; glissez pour réordonner. Supprimer une catégorie supprime ses trades. La catégorie **par défaut** ne peut pas être supprimée.

## Définir le capital

Dans **Strategies & capital**, donnez à chaque catégorie un **capital de départ** et enregistrez au fil du temps les **recharges** et les **retraits**. C'est par rapport à cela que sont calculés le rendement, la courbe d'équité et le drawdown ; sans cela vous obtenez le PnL, mais pas les rendements.

Vous pouvez aussi nommer des **stratégies** avec leurs noms de signaux (p. ex. *Breakout, Pullback*). Étiquetez les trades avec une stratégie/un signal et l'onglet Breakdown peut filtrer dessus : c'est ainsi que vous découvrez quels setups paient vraiment.

## Modèles

Les modèles pilotent le formulaire de trade. Un **trade standard** prédéfini existe ; créez les vôtres par marché ou par style :

- Les **champs réservés** (sens, prix, quantité, frais, levier, multiplicateur, devise, type d'unité…) alimentent les statistiques de performance.
- Les **champs personnalisés** (texte, nombres, listes de choix…) sont libres : note du setup, condition de marché, tout ce que vous suivez.
- Un modèle peut définir un **barème de frais par défaut**, présélectionné quand on consigne depuis lui (modifiable par trade).

## Consigner des trades

Depuis l'onglet Trades, choisissez un modèle (ou le modèle *Quick*, qui montre tous les champs) et remplissez le formulaire. Deux niveaux :

- **Simple** : une entrée, une sortie (ou laissez la sortie vide pour une position ouverte).
- **Avancé** : renforcement/allègement avec plusieurs **jambes d'entrée et de sortie** (chacune avec son prix, sa quantité, ses frais, son signal), plus des **ordres SL/TP liés**. Quand un ordre lié se déclenche, cochez-le et il se replie en jambe de sortie.

Le formulaire prévisualise l'entrée moyenne, le PnL net et la quantité ouverte pendant que vous tapez. Vous pouvez joindre jusqu'à deux images (captures de graphique), choisir le levier et le multiplicateur de contrat pour les dérivés, et écrire votre propre retour sur le trade.

**Le PnL est calculé à la lecture** et gère les positions partiellement ouvertes. Le prix de revient se choisit par trade dans le formulaire Avancé, **coût moyen pondéré** (par défaut) ou **FIFO** (utile pour l'export fiscal), et le choix est appliqué pour de vrai, dans les statistiques comme dans l'aperçu du PnL en direct du formulaire.

## Frais

Dans **Fees & currency**, enregistrez des **barèmes de frais** : fixes ou en pourcentage, facturés par lot, unité, contrat ou trade (p. ex. *Actions IBKR : 0,05 % par trade*). Sélectionner un barème sur un trade calcule automatiquement les frais ; des frais saisis manuellement l'emportent toujours.

## Multi-devises et change

Les trades gardent la devise dans laquelle vous les avez saisis. Le sélecteur **Affichage**, dans l'en-tête de page de Breakdown, Analytics, PnL Calendar, Trades et What-if lab, choisit la devise dans laquelle ils sont convertis, avec un flux de change quotidien qui rattrape automatiquement les taux chaque jour ouvré, en reportant les taux sur les week-ends et jours fériés. **Devise d'affichage**, dans **Frais & devise**, règle le même choix.

Un taux est cherché dans cet ordre :

1. La source en ligne (taux de référence de la BCE, avec une source de secours des derniers taux pour aujourd'hui et hier), qui couvre les principales devises.
2. Une série journalière stockée dans [Historical Data](/fr/modules/market-data#histdata), pour les devises que la source en ligne ne cote pas (USDT, USDC). Les paires usuelles sont essayées par défaut. Quand elles échouent, **Désigner le marché** dans **Pending tasks** prend une série déjà téléchargée, ou un connector et la paire telle que l'écrit cette place (Binance : `USDTUSD`), et ce marché est alors utilisé à toutes les dates. **Télécharger une série** en récupère une quand rien n'est encore stocké.
3. Un taux que vous saisissez à la main.

Si aucune source ne peut valoriser une date, ces trades sont **exclus des totaux convertis** et apparaissent dans **Pending tasks**, où vous saisissez à la main les taux manquants en base USD (1 USD = … de cette devise) et les trades comptent de nouveau. Un taux saisi à la main l'emporte toujours.

**Pending tasks** liste aussi les instruments qu'une [synchronisation broker](#pull-from-a-broker) a mis en attente, pour que vous y répondiez.

## Breakdown (vos statistiques)

Par catégorie ou pour toutes, filtrable par plage de dates, ticker, sens, classe d'actifs, stratégie, signal et tag. La barre de filtres est partagée avec Analytics, donc une portée définie sur un écran est la portée de l'autre, et la liste des tickers propose les symboles que le journal contient réellement :

- **Détails** : sur une catégorie, un bandeau repliable en haut contient une description modifiable (sa thèse, ses règles, son périmètre).
- **Courbe d'équité** dans la devise d'affichage ou en pourcentage du capital, avec les boutons de période **7J**, **1M**, **6M** et **1A** (cliquez de nouveau sur le bouton actif pour tout l'historique).
- Capital investi · Capital actuel · PnL réalisé · Rendement · Taux de réussite · Trades (clôturés/ouverts) · Espérance · Profit factor · Gain moyen / Perte moyenne · Meilleur / Pire trade · Drawdown max · Sharpe et Sortino · Frais totaux · Marge max déployée · Rendement sur marge.
- **Sharpe et Sortino** sont calculés sur les rendements quotidiens par rapport à l'équité portée à chaque jour, annualisés, selon la même définition qu'Analytics, donc les deux écrans concordent.

## Analytics (lire le book)

Tout le book en dix onglets, sur les mêmes filtres que Breakdown :

- **Overview** : espérance en **R** et R total (sur les trades qui portent un stop planifié), risque par trade, Sharpe avec Sortino à côté, drawdown max avec les jours passés sous le sommet, jours de trading gagnés et perdus, jour moyen, série actuelle et meilleure, puis la **distribution des R** et le coût de vos erreurs étiquetées.
- **Distributions** : PnL net par durée de détention, heure d'entrée, jour de semaine d'entrée et taille de position, et le nombre de trades par tranche de profit. Quelle heure de votre journée paie vraiment.
- **Behavior** : ce que vous faites autour de l'avantage, et ce que cela coûte. Concentration du profit, taille après une série perdante, rythme après une perte, comment la journée se dégrade, et le trade après un gain contre le trade après une perte. Voir [Analyse du comportement](#behavior).
- **Market data** : les bougies derrière vos trades. MAE et MFE, efficacité de sortie, ce qui a été laissé sur la table, distance du stop en ATR, et résultats ventilés par régime de volatilité et par tendance à l'entrée. Voir [Enrichissement par données de marché](#market-data).
- **Open risk** : le seul onglet sur le présent. Ce qui est encore en jeu, où ce risque est concentré, et si cinq lignes ouvertes sont cinq paris ou un seul. Voir [Risque ouvert](#open-risk).
- **Scatter** : deux valeurs de trade quelconques tracées l'une contre l'autre (date, numéro de trade, net, PnL cumulé, rendement sur notionnel, R, durée de détention, taille...), colorées par résultat, sens, stratégie, ticker ou classe d'actifs, avec une droite de tendance et un zoom.
- **Nuage 3D** : trois valeurs de trade sur trois axes, plus la session de marché de l'entrée, dans un cube que vous tournez et zoomez à la main. Il montre si deux variables ne comptent qu'ensemble.
- **Séries 3D** : chaque série gagnante et perdante tracée trade par trade, en argent ou en R, depuis zéro, pour comparer directement leurs formes.
- **Breakdown** : performance groupée par stratégie, symbole, tag, classe d'actifs ou sens, avec trades, taux de réussite, net, espérance, R moyen et profit factor par ligne.
- **Compare** : ce jour, cette semaine, ce mois, ce trimestre, cette année ou une plage personnalisée face à la précédente, ligne par ligne (net, trades, taux de réussite, espérance, R moyen, profit factor, drawdown max, frais, jours de trading), au-dessus d'une bande des douze dernières périodes.

Les trades clôturés sans taux de change pour leur date sont comptés à voix haute plutôt qu'ignorés silencieusement.

## Analyse du comportement {#behavior}

Les statistiques de performance disent ce que le book a rapporté. **Behavior** dit comment vous y êtes arrivé, et laquelle de vos habitudes l'a payé. Mêmes trades clôturés que le reste d'Analytics, même barre de filtres, aucune configuration supplémentaire et aucune donnée de marché : il lit les trades que vous avez déjà consignés.

Cinq cartes, chacune répondant à une question.

### D'où vient le profit

La part du profit brut faite par vos cinq meilleurs trades, combien de gagnants il faut pour en faire la moitié, et à quoi ressemble le compte sans ces cinq. À côté, un indice de concentration : 0 signifie que chaque gagnant paie à peu près pareil, 1 signifie qu'un seul trade paie l'année. Gain moyen contre gain médian montre la même asymétrie sous un autre angle, et une courbe cumulée la dessine.

Le chiffre à regarder est le net sans les cinq meilleurs. S'il est négatif, l'avantage repose sur des cas extrêmes que vous ne pouvez pas planifier.

### Taille après une série perdante

Notionnel d'entrée médian groupé selon ce qui a précédé le trade : après un gain, après une perte, après deux, après trois ou plus. Chaque ligne porte son nombre de trades, son taux de réussite, son espérance, son R moyen et son net, donc l'escalade est chiffrée, pas seulement remarquée.

Augmenter la taille après deux pertes est l'habitude la plus coûteuse qu'un journal attrape. Une ligne plate ici est la discipline que la plupart des books perdent en premier.

### Rythme après une perte

L'écart médian entre une sortie et l'entrée suivante, comparé après un gain et après une perte. Un trade ouvert en bien moins que **votre propre** écart habituel juste après une perte est compté comme un revenge trade, puisqu'un scalpeur et un swing trader ne partagent pas la même horloge. Ces trades ont leur propre ligne : combien, ce qu'ils ont rapporté, et leur moyenne face au reste.

Les jours sont aussi comparés, un jour portant une perte contre un jour propre, sur le nombre de trades.

### Comment se passe la journée

Résultat moyen par rang du trade dans sa journée locale : premier, deuxième, troisième, quatrième et suivants, avec le R moyen par rang et ce que vaut chaque trade supplémentaire de la journée. Beaucoup de books gagnent leur argent avant le déjeuner et le rendent après. C'est ici que cela apparaît.

### Après un gain, après une perte

Le trade qui **suit** un résultat, jamais le résultat lui-même. Trades, taux de réussite, espérance, R moyen, taille médiane, risque moyen, détention médiane et écart médian, côte à côte, avec les trois écarts qui comptent (espérance, taille, détention) soulignés en dessous.

::: tip Les affirmations ont un plancher
La phrase en haut d'une carte n'est écrite qu'au-dessus d'un **plancher d'échantillon** (vingt trades clôturés dans la portée, huit de chaque côté d'une comparaison) **et** d'un seuil d'effet. En dessous de l'un ou l'autre, les cartes se dessinent quand même et sont étiquetées premier aperçu. Trois trades ne peuvent pas montrer une habitude.
:::

## Enrichissement par données de marché {#market-data}

Le journal de trades connaît votre entrée, votre sortie et votre stop. Il ne sait pas où est allé le prix pendant que vous étiez dedans, et c'est là que se trouvent la plupart des réponses utiles : vos stops sont-ils dans le bruit, quelle part de chaque mouvement vous avez réellement gardée, et dans quelles conditions de marché la stratégie fonctionne.

L'onglet **Market data** charge les bougies derrière vos propres trades et les mesure.

### À configurer une fois

Ouvrez **Sources** sur l'onglet :

- **Taille de bougie** : *Automatique* choisit l'unité de temps la plus grossière qui laisse encore environ vingt bougies dans une position typique, lue à partir de votre durée de détention médiane. Fixez-en une si vous préférez décider.
- **Récupération** : *Désactivée* ne mesure que ce qui est déjà stocké, *À la demande* télécharge quand vous cliquez, *Automatique* met en file la fenêtre manquante d'un nouveau trade de lui-même et vous notifie à l'arrivée.
- **Source par type d'actif** : actions, ETF, crypto, forex et futures choisissent chacun un [data connector](/fr/config/connectors) accordé au journal, ou *Automatique*, qui prend le premier connector accordé servant ce type.

Rien n'est téléchargé dans votre dos, et les téléchargements sont des tâches [Historical Data](/fr/modules/market-data#histdata) ordinaires : même file, même décompte de quota, même liste de tâches.

### Découvrir, télécharger, mesurer

Trois boutons, dans cet ordre.

- **Découvrir** lit ce dont les trades filtrés ont besoin face à ce que vous stockez déjà, et n'écrit rien. Par instrument vous obtenez les trades dans la portée, les barres en stock, les fenêtres manquantes et un statut : *prêt*, *partiel*, *manquant*, *pas de source*, *non pris en charge*, *contrat requis*, *sans dates*.
- **Télécharger les manquants** met ces fenêtres en file et suit le lot. Seuls les trous sont demandés, et un trou est demandé aux barres plutôt que deviné à partir d'un écart : une série d'actions journalière manque chaque week-end, une série crypto 24h/24 jamais, donc aucune largeur d'écart ne fonctionne pour les deux.
- **Mesurer** parcourt chaque trade face à ses barres et stocke le résultat.

La mesure est **incrémentale**. Une mesure stockée est refaite quand le trade a été modifié, que de nouvelles bougies sont arrivées, ou que le grain a changé. *Tout re-mesurer* force toute la portée, pour quand vous changez la taille de bougie et voulez tous les trades sur le même pied.

### Nommer un contrat de futures

Une action porte le même nom partout. Un contrat de futures non, et votre ticker de journal nomme généralement la racine que vous tradez plutôt que le contrat que sert votre fournisseur de données.

Le journal demande donc une fois, au lieu de deviner. Un instrument qui en a besoin affiche *contrat requis*, et **Nommer le contrat** prend le symbole tel que votre source l'écrit : `MNQU6` (ce que montre TWS et que vous copiez), ou la racine avec son mois de contrat, `MNQ.202609`, ou `MNQ.202609@CME` quand la racine est cotée sur plusieurs places. Tout ce qui suit utilise ce symbole.

Les options sont signalées **non prises en charge** plutôt que rapprochées de leur sous-jacent. Mesurer un trade d'option contre les bougies de l'action produirait des chiffres qui ont l'air justes et ne veulent rien dire.

### Ce que vous obtenez

- **Excursions** : MAE et MFE moyens, en argent et en unités du risque planifié, avec le temps médian de l'entrée à chacun.
- **Efficacité de sortie** : la part du meilleur mouvement que vous avez réellement gardée, et ce qui a été laissé sur la table sur tous les trades mesurés.
- **Les stops sont-ils trop serrés** : distance médiane du stop en ATR à l'entrée, combien de stops sont sous un ATR, et combien de *gagnants* ont d'abord dépassé 80 % de leur risque. Un stop dans le bruit est un stop que le marché prend sur son chemin vers votre objectif.
- **Les objectifs sont-ils trop proches** : gagnants qui ont gardé moins de la moitié du mouvement offert, et ce qui s'affichait au meilleur point face à ce qui est rentré.
- **Quelle profondeur avant que ça marche** : le pire point de chaque trade réparti en R, de 0 à 0,25R jusqu'à plus de 1,5R. C'est ce qui vous dit où un stop doit se placer.
- **Par régime de volatilité** et **par tendance à l'entrée** : les mêmes statistiques ventilées calme / normal / volatil, et haussier / plat / baissier.

Les régimes sont des **terciles de votre propre book**, pas des seuils absolus. Un seuil absolu qualifierait chaque trade crypto de volatil et ne vous dirait rien sur le moment où votre stratégie fonctionne. En dessous de douze trades mesurés, aucun régime n'est étiqueté.

L'onglet Scatter les lit aussi : MAE contre R, efficacité contre durée de détention, le nuage coloré par régime.

## Risque ouvert {#open-risk}

Tous les autres onglets mesurent le passé. **Open risk** mesure ce qui est encore en jeu maintenant.

Une position est ouverte quand il reste de la quantité, et elle est comptée à ce **reste** : un trade allégé aux trois quarts porte un quart du risque, pas le risque avec lequel il s'est ouvert.

### Le titre

- **Exposition brute et nette**, en argent et en part du compte, longs et shorts additionnés puis compensés.
- **En jeu** : ce que vous perdez si chaque stop planifié est touché. Les positions sans stop consigné sont comptées séparément et nommées, puisque ce qu'elles risquent est inconnu, pas nul.
- **Résultat ouvert**, valorisé au dernier cours de clôture stocké, en disant combien de positions ont pu être valorisées.
- **Paris effectifs** : combien de positions indépendantes vos lignes représentent, par taille, et de nouveau à leurs corrélations mesurées.

Le tableau des positions les liste de la plus grosse à la plus petite, avec sens, taille ouverte, entrée, stop, dernier prix, valeur, ce qui est en jeu, sa part du total, résultat ouvert et jours de détention.

### Où se trouve le risque

Concentration par instrument, classe d'actifs, sens ou stratégie, calculée sur le **risque** quand des stops sont consignés et retombant sur la taille quand ils ne le sont pas (le panneau dit lequel). Un instrument qui porte la moitié de ce qui est en jeu est un fait sur votre book qu'aucune courbe d'équité ne montre.

### Sont-ce des paris séparés

Cinq lignes qui bougent ensemble sont une seule position à cinq fois la taille. Pour y répondre, l'onglet mesure la corrélation sur les **bougies journalières déjà en stock**, quel que soit le grain utilisé par l'enrichissement, et ne récupère jamais rien.

Trois nombres, et seul le troisième décrit votre book :

- **Additionné** : chaque stop touché à la fois, sommé.
- **Si indépendants** : ce que serait le risque si rien ne bougeait ensemble.
- **À ces corrélations** : ce que le book risque réellement.

Leur ratio est le facteur d'**empilement** : 1,0 signifie des paris véritablement séparés, plus haut signifie le même pari plusieurs fois. Les instruments sans bougies stockées sont nommés et exclus de la matrice plutôt que supposés.

Les avertissements se lisent comme des phrases : une paire qui bouge à 0,9, un instrument unique qui en porte trop, des positions sans stop, un book plus mince qu'il n'y paraît. Quand rien ne va mal, c'est dit aussi.

## Labo et si {#lab}

Le **Labo et si** rejoue les trades clôturés de la catégorie ouverte sous un seul changement et met le résultat à côté de ce que vous avez réellement fait : les mêmes chiffres avant et après (trades, net, frais, taux de réussite, par trade, profit factor, drawdown max, pire jour), les deux courbes cumulées sur un même axe, et chaque trade avec son écart. Là où le changement écarte un trade, la courbe reste plate.

Un onglet par changement :

- **Sorties** : d'autres stops, objectifs et signaux de sortie, voir [plus bas](#exit-lab).
- **Taille** : chaque trade à 0,5 à 3 fois sa taille, frais ajustés d'autant. Un **plafond de perte journalière**, optionnel, bloque les nouvelles entrées pour le reste de la journée dès que la perte réalisée l'atteint.
- **Filtre** : garder ou écarter les trades ouverts dans une fenêtre horaire d'entrée (heures, jours de la semaine), et ne garder que ceux où une condition d'indicateur était vraie sur la dernière bougie clôturée à l'entrée. Indicateurs intégrés seulement, avec les mêmes calculs que les backtests et les alertes du graphique.
- **Inverse** : les mêmes entrées et sorties avec le sens inversé, sur chaque trade ou seulement sur ceux qui passent un filtre. Les frais restent ceux payés.
- **Frais** : les frais payés face à l'un de vos propres [barèmes de frais](#frais), comptés comme le formulaire de trade les compte. Avec une famille de contrats (futures micro et standard), les trades passent sur l'autre contrat, et les contrats qui ne font pas un contrat entier gardent leurs propres frais.

Rien n'est deviné. Un trade sans taux de change, sans heure d'entrée pour une fenêtre, ou sans bougie stockée pour une condition est listé comme **non mesuré**, avec la raison, et laissé hors des deux côtés. Le verdict en une phrase apparaît à partir de 20 trades clôturés. En dessous, lisez les chiffres comme une ébauche.

### Sorties {#exit-lab}

L'onglet **Sorties**, aussi ouvert depuis **Signaux SL/TP** dans l'onglet Trades, rejoue vos trades clôturés sous des règles simples de stop, d'objectif et de sortie (stops en pourcentage, en ATR et suiveurs, objectifs en R, sorties RSI, Bollinger, moyenne mobile et MACD, sorties au temps...). L'entrée, la taille et les frais restent les vôtres, seule la sortie bouge, donc chaque chiffre est le prix de la sortie. Il lit les bougies stockées par l'onglet [Market data](#market-data), 500 trades au plus par analyse.

- **Ce qui est testé** : chaque règle prédéfinie du catalogue en une seule exécution (28 au total), plus tout signal apporté avec **Ouvrir dans le labo**.
- **Application du signal** : *S'ajoute à ma sortie* ne laisse un signal clôturer un trade qu'avant votre sortie réelle. *Remplace ma sortie* fait du signal la sortie, et **Bougies après sortie** fixe sur combien de bougies après votre sortie réelle il peut encore clôturer le trade (20 par défaut, 500 au plus).
- Les signaux sont classés par PnL net, drawdown le plus bas, taux de réussite, R moyen ou profit factor face à **Mes sorties réelles**, avec le meilleur stop, le meilleur objectif et le meilleur stop + objectif mis en avant, les courbes cumulées et les trades derrière chaque ligne.

### Bilan de stratégie

**Bilan**, sur une stratégie dans **Stratégies & capital**, résume les trades clôturés qui la portent : trades, net, par trade, taux de réussite, R moyen, profit factor et drawdown max, puis la répartition en R et le résultat par heure d'entrée, jour de la semaine, régime de volatilité et instrument.

En dessous, quatre et si standards tournent sur les mêmes trades : un stop au mouvement adverse médian des gagnants, un objectif au 75e centile du mouvement favorable, la pire heure d'entrée retirée, et 1,5 fois la taille, sous le plafond de perte journalière saisi sur le bilan (aucun par défaut). Le stop et l'objectif ont besoin des excursions mesurées par [Market data](#market-data). **Ouvrir dans le labo** ouvre n'importe lequel dans le labo avec ses réglages remplis.

## Analyses {#insights}

Le bouton **Analyses**, dans l'en-tête du journal, sur une exécution de backtest enregistrée et sur le tableau de bord d'un [bot de trading](/fr/modules/robots), ouvre une page où un ensemble fixe de chercheurs lit les trades clôturés. Chaque constat tient en une phrase, avec ses preuves : combien de trades, et ce qu'il change au résultat, au drawdown ou au risque par trade.

Ce qu'ils cherchent :

- **Heures et jours** : la pire heure ou le pire jour d'entrée, et le meilleur, avec une taille de 1,5 fois.
- **Durée de détention** : des perdants gardés plus longtemps que les gagnants, ou des gagnants laissés courir.
- **Placement du stop** : des stops plus serrés que les mouvements adverses des gagnants ne le demandent, ou plus larges.
- **Concentration** : un ticker ou une classe d'actifs qui plombe le book ou porte la plupart des trades. Le secteur n'est utilisé que si un code industriel SEC est stocké pour l'entreprise.
- **Frais** : ce que l'un de vos barèmes aurait facturé, y compris sur l'autre contrat d'une famille. Sans barème, la page le dit et renvoie vers Frais.
- **Taille après des pertes** (exécutions de backtest et bots seulement, l'[analyse du comportement](#behavior) du journal le couvre déjà) : la taille de position après deux pertes d'affilée face à la taille après un gain.
- **Long face à short** : un sens qui perd pendant que l'autre gagne.

Jusqu'où s'y fier :

- Rien n'est affirmé sous 20 trades clôturés. En dessous, la page propose l'étape suivante : importer ou consigner des trades, lancer un backtest plus long, ou laisser le bot trader plus longtemps. Un constat doit aussi déplacer au moins 5 % du volume (la somme des résultats nets en valeur absolue), avec assez de trades de chaque côté de la comparaison. *Rien ne ressort* est une vraie réponse.
- Sur le journal, les constats du comportement et du risque ouvert sont listés à côté, inchangés.
- **Ouvrir dans le labo** ouvre le labo et si du journal avec le changement rempli, pour vérifier le constat trade par trade. Sur une exécution ou un bot, un constat sur une heure ou un jour propose **Ajouter comme filtre** : la stratégie s'ouvre avec cette fenêtre de trading en brouillon non enregistré. Elle ne fait que réduire la fenêtre.
- Sur une exécution ou un bot, les montants sont dans la devise de son compte, et les barèmes à montant fixe ne sont pas comptés.
- Une exécution de backtest doit d'abord être enregistrée. La source journal demande le module Trading Journal, les exécutions demandent Backtest et les bots demandent Trading Bots.

## Tags de discipline

Un **tag** est une règle que vous avez enfreinte ou respectée : *déplacé mon stop*, *pas de setup*, *augmenté la taille après une perte*. Cochez-les sur les trades concernés et Analytics les chiffre : combien de trades clôturés ont enfreint une règle, ce que ces trades rapportent en moyenne face aux trades propres, et l'écart entre les deux. C'est le **coût des erreurs**, en argent.

## PnL Calendar

Une grille mensuelle du PnL réalisé quotidien, vert pour les jours en hausse et rouge pour les jours en baisse, à l'échelle du plus gros jour du mois, avec les totaux hebdomadaires sur le côté. Le sélecteur d'unité l'affiche dans la devise d'affichage ou en pourcentage du capital, chaque jour lu par rapport au capital porté jusqu'à lui (capital investi plus ce qui a été réalisé avant). Cliquez sur un jour pour ouvrir son [rapport du jour](#day-report).

Il lit aussi vos **routines de trading**. Rattachez les routines que suit une catégorie, sur une période, et chaque jour tradé porte un point : vert quand chaque routine due ce jour-là a été cochée, rouge quand aucune ne l'a été, ambre entre les deux. Un jour sans trade reste gris quoi que disent les routines, et un jour sans routine due n'a aucun point. Le survol nomme chaque routine avec sa propre marque.

Les routines elles-mêmes vivent dans [Trading Routines](/fr/modules/productivity#routines) et y sont cochées : le journal enregistre seulement lesquelles un book suit, donc la même habitude n'est jamais écrite ni cochée deux fois.

Il lit vos bilans [Mindset](/fr/modules/productivity#mindset) de la même façon. **Mindset**, sur le calendrier d'une catégorie, choisit les bilans que ce book suit. Chaque jour porte alors leur score, et un jour tradé sans bilan rempli est signalé **manqué**. Un bilan sauté un jour où vous n'avez pas tradé n'est pas un manque. Cliquez sur le badge pour ouvrir le bilan de ce jour dans Mindset.

Les routines et Mindset sont aussi à un clic dans la barre latérale du journal.

### Rapport du jour {#day-report}

Un jour du calendrier ouvre son rapport, avec des flèches vers le jour de trading précédent et suivant :

- **Tuiles** : P&L net avec le brut et les frais, taux de réussite, profit factor et espérance, ratio gain/perte, drawdown intraday, R total et durée moyenne.
- **P&L intraday** : le résultat réalisé de la journée, trade après trade, chaque trade au survol.
- **Détails du jour** : meilleur et pire trade, exécutions, positions encore ouvertes, première à dernière exécution et trades marqués erreur, puis la journée par instrument.
- **Positions** de la journée et les **Ordres exécutés** ce jour-là.
- **Routine** et **Mindset** : les routines dues ce jour-là et les bilans remplis, chacun ouvrant sa propre fiche.

**Modifier dans la liste des trades** ouvre les trades du jour pour les modifier. La page de bilan Mindset renvoie ici avec **Journée du journal**.

## Importer un livre de trades {#import-a-trade-book}

La vue **Import** prend un livre de trades que vous tenez ailleurs (un export de broker, un autre journal, un tableur) et le transforme en trades du journal. Pas de parseur par broker : CSV, TSV, JSON et Parquet passent tous par la même détection.

**Comment ça marche.** Déposez le fichier, le serveur propose un mappage, vous le vérifiez face à un aperçu de vrais trades, puis vous importez.

- La **détection** lit les en-têtes (en, fr, es, de, it, pt, plus le vocabulaire courant des brokers) *et* les valeurs elles-mêmes. Le délimiteur, le séparateur décimal et le jour-d'abord vs mois-d'abord des dates sont décidés par colonne. Une colonne qu'elle ne peut pas identifier avec confiance reste **non mappée** plutôt que devinée, et vous l'assignez vous-même.
- **Fuseau horaire.** **Heures en** choisit le fuseau dans lequel les heures du fichier ont été écrites : un fuseau nommé qui suit l'heure d'été, ou un décalage fixe. Par défaut, le fuseau de votre navigateur.
- **Aperçu avant écriture.** L'étape d'analyse n'écrit rien : elle renvoie les trades construits, les totaux et les erreurs par ligne, et elle se relance à chaque modification du mappage, donc ce que vous voyez est exactement ce qui sera enregistré. Le P&L propre du fichier est recoupé avec celui calculé.
- **Forme des lignes.** Une ligne est soit un **aller-retour** (une ligne = un trade), soit une **exécution** (une ligne = une exécution). Les exécutions sont groupées par instrument en positions avec jambes d'entrée et de sortie ; ce qui est encore ouvert à la fin est importé comme trade ouvert.
- **Relevés empilés.** Un export qui range plusieurs tables dans un fichier (le style IBKR) est lu section par section, avec un sélecteur pour changer de table ou lire le fichier à plat.
- **Valeur du point.** Aucun export ne dit ce que vaut un point d'un instrument. Cochez **Définir une valeur du point par ticker** pour la saisir pour chaque ticker trouvé dans le fichier (futures, CFD) ; décochée, chaque ticker compte 1, ce qui est juste pour les actions et la crypto. Elle est enregistrée avec le mappage.
- **Mappages.** Enregistrez un mappage et le fichier suivant de la même source est reconnu par l'empreinte de ses en-têtes et se mappe tout seul. Les colonnes que vous corrigez à la main sont aussi mémorisées.

::: tip Un mappage n'est pas un modèle
Un **modèle** de journal est le formulaire avec lequel vous consignez un trade à la main. Un **mappage** d'import dit quelle colonne d'un fichier étranger correspond à quel champ de trade. Ils sont listés séparément et jamais mélangés.
:::

### Récupérer depuis un broker {#pull-from-a-broker}

Avec un [compte broker](/fr/config/brokers) accordé au journal, **Récupérer depuis un broker** fait le même import sans fichier : choisissez le compte et une période, et les exécutions reviennent intégrées en positions, prévisualisées avant toute écriture. Il n'y a pas de mappage à vérifier, une API répond avec des champs typés. Relancer une période plus large actualise les positions déjà importées au lieu de les doubler. Cochez **Synchroniser automatiquement** et la synchro se rejoue seule à la fréquence choisie, depuis là où la dernière s'est arrêtée ; la planification se met en pause, se recale ou se supprime dans **Automator → Jobs**. **Planifier la synchro** dans l'onglet Trades ouvre le même panneau.

- **Vers** choisit la catégorie où arrivent les trades. La période se saisit, ou se règle en un clic : **7 jours**, **30 jours**, **90 jours**, **1 an**.
- **Instruments** est optionnel pour la plupart des brokers (vide prend tous les instruments de la période) et requis pour un broker qui répond un instrument à la fois. **Proposer depuis le compte** le remplit.
- **Ce compte peut vendre à découvert** : coché par défaut, sauf si le compte est spot uniquement. Décoché, une vente sans rien d'ouvert est lue comme un instrument acheté avant la période, pas comme un short que vous n'avez jamais pris.
- **Instruments mis en attente.** Une exécution dit achat ou vente, jamais ouverture ou clôture. Un instrument dont les exécutions ne s'additionnent pas est mis en attente pendant que tout le reste s'importe, et il est listé dans la boîte de dialogue et dans **Pending tasks**. Répondez avec le prix d'ouverture d'une position ouverte avant la période, prenez les exécutions telles quelles, ou laissez l'instrument de côté. Vos réponses sont rejouées par chaque synchronisation suivante.

**Annuler un import.** Chaque import est un **lot**, listé avec sa date, son fichier et son nombre de trades. *Annuler* supprime exactement les trades qu'il a créés. Les imports sont aussi dédoublonnés **par catégorie**, donc réimporter le même fichier ne change rien (le même relevé peut quand même alimenter deux catégories, puisqu'une catégorie est un book). *Garder, détacher* un lot supprime cette protection et rend ses trades ordinaires de nouveau.

## Export et rapports

**Exporter**, dans l'en-tête de page de Breakdown, Analytics, PnL Calendar (et son rapport du jour) et Trades, exporte vos données ou génère un rapport de performance. La **Portée** est la catégorie ouverte sur la page, ou **Toutes les catégories**. La **Période** est **Hebdomadaire** ou **Mensuel**, avec des flèches pour passer à la période précédente ou suivante :

- **CSV des trades** : les trades bruts, pour les tableurs ou les logiciels fiscaux. Il propose aussi **Tout l'historique**.
- **Rapport de performance** : taux de réussite, espérance, frais, répartition par stratégie et catégorie, courbe d'équité, rendu en **Markdown ou PDF**.

## Fonctionne avec

- **Tax Calculator** : charge votre PnL de journal réalisé pour une année fiscale, réparti en gains en capital / dérivés / crypto.
- **Charts** : le sélecteur **Journal** du ticket d'ordre du graphique relie l'instrument à une catégorie du journal, ou en crée une avec **Nouveau journal**. À chaque réconciliation du compte de trading, les exécutions du broker sur cet instrument y sont consignées comme positions, quel que soit l'auteur de la sortie. Une position reste dans le journal où elle a été ouverte, et ce que le compte détenait avant le lien n'est jamais consigné.
- **Historical Data** : les onglets Market data et Open risk lisent les bougies via les [data connectors](/fr/config/connectors) accordés au journal, et téléchargent ce qui leur manque comme des tâches ordinaires.
- **Trading Routines** : le PnL calendar montre, par jour tradé, si les routines suivies par la catégorie ont été cochées.
- **Mindset** : le PnL calendar montre le score du bilan de chaque jour et signale les jours tradés qui n'en ont pas.
- **Dashboard** : un widget de trade rapide consigne un trade depuis la page d'accueil, et les widgets **Journal analytics**, sur une catégorie ou toutes, affichent le PnL net, le taux de réussite, la courbe d'equity, les positions ouvertes, les constats de comportement et plus encore.
- **RemindMe** : ajoutez un rappel depuis la page du journal (p. ex. revue hebdomadaire).

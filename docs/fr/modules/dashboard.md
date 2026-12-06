# Dashboard et navigation

L'écran d'accueil de l'application, plus les deux éléments qui se trouvent au-dessus de chaque module : la zone de recherche et la boîte de notifications.

La barre du haut contient aussi le raccourci Agent, le micro du [contrôle vocal](/fr/config/voice), les minuteurs épinglés depuis le [Time Tracker](/fr/modules/productivity#time), et une horloge avec l'état de votre place boursière de référence et l'heure locale.

## Premiers pas {#get-started}

Sur une nouvelle installation, une carte **Premiers pas** vous guide en trois étapes : **Connecter une source de données**, **Connecter un courtier** (un compte paper compte) et **Personnaliser votre tableau de bord**. Chaque étape se coche d'elle-même une fois réellement faite. Si la disposition livrée vous convient, **Fait** clôt la dernière étape sans rien modifier. Une fois toutes les étapes faites, la carte se retire pour de bon ; **Masquer ce guide** l'écarte plus tôt.

## Pages du dashboard

Le dashboard fournit six pages prédéfinies, une par façon de travailler : **Investor** (avoirs à long terme), **Trader** (exécution et séance de marché), **Quant** (recherche, backtests et travail algo), **Portfolio** (avoirs), **Utilities** (automatisation, notes et outils) et **Scanner** (ruches, signaux et résultats). Chacune démarre avec un jeu de widgets prêt à l'emploi. Elles sont créées une fois, puis deviennent des pages ordinaires : réorganisez-les à votre guise. Seules vos propres pages peuvent être supprimées.

Vous créez aussi **vos propres pages** avec **Custom +** dans la section **Espace de travail** de la barre latérale, qui liste vos dashboards. Chacune a un nom, une description optionnelle, et un court **tag** affiché dans la barre des favoris. La **barre des favoris** en haut contient une à cinq pages, ajoutées ou retirées avec l'étoile à côté ; sa première entrée est la page sur laquelle s'ouvre le dashboard. Quand la barre est pleine, une nouvelle étoile demande quel favori remplacer.

Utilisez-les comme se découpe une journée de trading : une page *Matin* avec le flux d'actualités, le calendrier économique et la checklist de routine ; une page *Positions* avec le portefeuille et la watchlist ; une page *Admin* avec les tâches et les minuteurs.

## Modifier une disposition

**Personnaliser** ouvre le mode **Modifier la disposition**. Une page est une grille libre de 12 colonnes : les tuiles s'enchaînent de gauche à droite et passent à la ligne suivante, et aucune ligne n'est enregistrée. En mode édition vous pouvez :

- ajouter des **tuiles de module** (un lien vers un module, et le même module peut apparaître sur autant de pages que vous voulez) ou des **widgets** avec la tuile **Ajouter** ; **Ajouter un widget** dans l'en-tête fonctionne aussi hors du mode édition ;
- faire glisser une tuile n'importe où : les tuiles suivantes se décalent et la grille se réorganise ; **redimensionner** toute tuile par étendue de colonnes ;
- définir la hauteur d'une ligne (**Compact**, **Standard**, **Grand** ou **Haut**) et ouvrir la **config** d'un widget (l'engrenage sur la tuile), où la hauteur **Titre** fait du widget un bandeau d'en-tête pleine largeur, pour un titre de section en Free text, et où **Thème** garde la carte en **Clair** ou **Sombre** quel que soit le thème de l'application (**Par défaut (app)** le suit ; changer de **Widget type** le conserve) ;
- insérer un **Espaceur** : un espace pleine largeur de hauteur réglable.

Les tuiles sont des liens, pas des copies : en retirer une d'une page ne touche jamais le module ni ses données.

## Widgets

Un widget est un aperçu vivant et interactif d'un module : il lit et écrit via l'API propre à ce module, donc ce que vous faites dans le widget est réel. Les widgets dont le module n'est pas installé ne sont simplement pas proposés.

La plupart des widgets existent en plusieurs **variantes**, chacune une vue différente des mêmes données : Net worth, par exemple, propose la valeur actuelle, sa variation, une tendance, actifs face aux passifs, une répartition par catégorie, les actifs à revoir et les principaux actifs. **Ajouter un widget** présente chaque variante comme sa propre carte, et **Widget type** dans la config du widget la change ensuite. Le tableau indique ce que couvre chaque widget sur l'ensemble de ses variantes.

| Widget | Ce qu'il fait |
|---|---|
| **Free text** | Une note ou un titre que vous écrivez vous-même, en markdown allégé. |
| **Notes** | Les docs Editor modifiés récemment, combien vous en avez, et un créateur de note en une ligne. |
| **News feed** | Derniers éléments d'un flux choisi, en liste ou en grille. |
| **Mailbox** | Les derniers messages non lus, le nombre de non lus, l'état de synchronisation des comptes et les messages par expéditeur. |
| **Time tracker** | Démarrer/arrêter un minuteur de projet sans quitter la page, plus le temps suivi, la valeur du temps, l'usage du budget, les projets proches de l'échéance, les projets principaux et les entrées récentes. |
| **Quick trade** | Choisir une catégorie + un modèle et ouvrir le formulaire d'ajout de trade. |
| **Journal analytics** | Pour une catégorie du journal ou toutes, en démarrant sur celle par défaut : PnL net, taux de réussite, profit factor, espérance, courbe d'équité, meilleur/pire trade, série de gains/pertes, trades et PnL par groupe, positions ouvertes, exposition, alerte de corrélation, analyses de comportement, heatmap du PnL quotidien et trades récents. |
| **Goals** | Les objectifs ouverts avec progression, à ajouter directement ; objectifs par statut et par catégorie, progression moyenne, échéances proches, objectifs en retard et la progression d'un objectif. |
| **ToDo** | Tâches à venir, cochables sur place ; taux d'achèvement, tranches d'échéance, tâches en retard, tâches par catégorie et le backlog sans date. |
| **Trading routine** | La checklist du jour, cochable sur place ; série de régularité, taux d'achèvement, modèles et tâches rapides. |
| **Mindset** | Le bilan du jour, la série de bilans, l'historique des entrées et la répartition des réponses. |
| **Reminder** | Un formulaire rapide d'ajout de rappel, avec les mêmes champs que RemindMe. |
| **Reminder stats** | Notifications non lues, rappels à venir, actifs ou inactifs et en retard, notifications récentes, et celui qui se déclenche le plus. |
| **Calendar** | Cette semaine, les événements à venir, le compte du jour, les événements par catégorie, un mini mois, et ce qui arrive à échéance parmi rappels, tâches et objectifs. |
| **Economic calendar** | Événements macro à venir, condensés. |
| **Portfolio** | Un résumé de portefeuille avec valeur en direct, PnL, liquidités vs investi, revenus et revenus à venir, son évolution, plus fortes variations, meilleure et pire position, allocation par classe d'actifs, comparaison de plusieurs portefeuilles et positions. |
| **Subscriptions** | Dépense récurrente mensuelle et annuelle, prévision du mois prochain, actifs vs inactifs, dépense par catégorie, historique et prévision de dépense, prochains prélèvements et les plus chers. |
| **Net worth** | Valeur nette actuelle, sa variation sur une fenêtre que vous définissez, sa tendance, actifs vs passifs, une répartition par catégorie, les actifs à revoir et les plus gros actifs. |
| **Watchlist** | Cotations en direct d'une liste choisie (prix, variation 24h et 7j), plus fortes variations, meilleur/pire du jour, l'aperçu d'un symbole, l'état de synchronisation, les alertes de prix proches du déclenchement et les symboles par type d'actif. |
| **Scanner** | Une ruche en nid d'abeilles coloré selon la mesure choisie (**Hive Honeycomb**), en petits graphiques linéaires des clôtures récentes (**Hive Lines**), ou en tableau avec les colonnes de votre choix (**Hive Table**). |
| **Fundamentals** | Séries et tableaux macro, un aperçu de société, une ligne d'état financier par trimestre, année ou TTM, sociétés triables, dépôts filtrés, résultats à venir et valorisation face aux pairs stockés. Lu depuis les données stockées sans consommer de quota fournisseur. |
| **Automator** | Workflows en cours, prochaines exécutions planifiées, statut des exécutions, taux de réussite par workflow, échecs récents et exécutions rapides favorites. |
| **Webhooks** | Événements reçus, événements récents, taux d'erreur par endpoint, et endpoints devenus silencieux. |
| **Historical data** | Jeux de données stockés, taille de stockage, file de téléchargement, incidents de téléchargement, trous de couverture, fraîcheur et téléchargements échoués. |
| **Backtest** | Meilleure exécution enregistrée, classement, bibliothèque de stratégies et exécutions rapides favorites. |
| **Finance database** | Favoris par classification et par dossier, mise à jour du catalogue et favoris obsolètes. |
| **Charts** | Dispositions et listes enregistrées, alertes de graphique actives et activité récente des alertes. |
| **Managers' portfolios** | Gérants suivis, plus gros portefeuilles, dérive des positions et principales positions par variation. |
| **Community Docs** | La bibliothèque de références, références enregistrées par catégorie, ajouts récents, accès rapide et la répartition des références. |
| **Quant tools** | Jeux de données et backtests disponibles, risque et drawdown d'un actif, corrélation, saisonnalité, volatilité réalisée face à sa plage historique, et régime de marché estimé. |
| **Tax calculator** | Impôt estimé de l'année, taux effectif et tableau d'une année sur l'autre. |
| **Prompt store** | Vos prompts par tag, cliquez sur l'un pour le copier ; prompts mis à jour récemment et les plus itérés. |
| **Resources** | Favoris d'une catégorie choisie, total des ressources, ressources par catégorie, ajouts récents, entrées à enrichir et domaines les plus enregistrés. |
| **Agent** | Interroger l'assistant : choisir le modèle et les outils, envoyer, arriver dans la conversation. |
| **Agent activity** | Conversations récentes et consommation de tokens. |

Les widgets Fundamentals et Quant s'actualisent toutes les cinq minutes tant que la page est visible. Ils conservent leur résultat précédent pendant l'actualisation et expliquent une mise à jour échouée. Fundamentals ne lit que des instantanés stockés ; chargez ou mettez à jour les données manquantes sur la page du module correspondant.

Dans les **réglages du widget**, choisissez un jeu de données Quant ou un panier de deux à vingt jeux de données compatibles. Les membres d'un panier doivent partager une unité de temps ; les membres intraday doivent aussi partager un fournisseur. Le risque propose une confiance de VaR historique de 90 %, 95 % ou 99 %, la saisonnalité propose rendements, volatilité, volume ou amplitude de barre, et les cartes de volatilité et de régime exposent leur fenêtre ou leur nombre d'états. Chaque analyse affiche son historique réel et la taille de son échantillon.

Les réglages de Fundamentals permettent de choisir et d'ordonner les séries d'un tableau macro, de choisir jusqu'à quatre métriques de société ou colonnes de tableau, de sélectionner des sociétés pairs, et de filtrer les dépôts et résultats sur les sociétés suivies. Le TTM d'un état financier additionne quatre trimestres consécutifs et est disponible pour les lignes de compte de résultat et de flux de trésorerie ; les valeurs du bilan restent des observations de fin de période. Une comparaison d'une année sur l'autre exige la même période fiscale l'année précédente et une base de comparaison positive.

Survolez, mettez en focus ou touchez une cellule de heatmap pour inspecter la valeur et sa taille d'échantillon. Les cellules manquantes sont hachurées, distinctes d'un zéro mesuré. Les cartes étroites montrent des résumés de saisonnalité mensuelle ou les plus fortes corrélations de paires. Les liens des widgets ouvrent l'onglet du module concerné avec la série, le jeu de données ou le panier sélectionné.

Sur les écrans jusqu'à 767 px de large, les cartes du dashboard s'empilent en une seule colonne, et en mode édition des boutons **Monter** / **Descendre** remplacent le glisser-déposer. La disposition enregistrée reste disponible sur les écrans plus larges.

## Recherche globale

La zone de recherche de la barre du haut, accessible de partout avec <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd>, ou simplement <kbd>/</kbd> quand vous ne tapez pas dans un champ.

Par défaut elle cherche parmi les **noms de modules**, les **sections des Paramètres** et les entrées de **Resources**. Le **bouton de couches** à côté de la zone l'élargit à votre contenu : pages Editor, Goals, événements Calendar, ToDos, Routines, Reminders, Prompts, sujets de mails, Community Docs, et sociétés, séries et documents de Fundamentals.

Deux choses qu'elle ne fait volontairement pas : elle ne cherche que dans les **titres et noms, jamais dans les contenus**, et elle ne cherche que dans les modules que vous avez installés. Les résultats reviennent groupés par type, correspondances de préfixe d'abord ; <kbd>↑</kbd>/<kbd>↓</kbd> et <kbd>Entrée</kbd> permettent de naviguer.

## Notifications

La cloche de la barre du haut porte un compteur de non lus et ouvre la **boîte de notifications**, où arrivent les rappels [RemindMe](/fr/modules/productivity#remindme) quand ils se déclenchent, ainsi que les notifications des autres modules : workflows Automator, [webhooks](/fr/modules/productivity#webhooks) entrants, alertes de watchlist, de graphique et du Scanner, Trading Bots, le Journal, Portfolio Tracker, Fundamentals, Tax Calculator, Subscriptions et MyWealth, jobs en arrière-plan comme les relèves de la boîte mail, les téléchargements de données et les synchronisations de courtier, et événements de sécurité comme une connexion depuis une adresse que ce compte n'a jamais utilisée. Une notification qui se déclenche pendant que vous êtes dans l'application glisse aussi en bannière.

La livraison par **e-mail, Telegram, Slack ou Discord** passe par les [canaux de notification](/fr/config/settings#notifications) partagés dans les Paramètres, où vous décidez aussi quels modules peuvent pousser vers chacun. La boîte elle-même est toujours active et n'exige aucune configuration.

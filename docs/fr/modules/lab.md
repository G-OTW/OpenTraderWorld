# Lab

Un **atelier de recherche**. Une étude contient une question, les actifs sur lesquels elle est posée, chaque run lancé pour y répondre, les tableaux, les fichiers téléchargés et le rapport. Vous lancez les analyses vous-même, ou vous confiez un objectif à un agent qui utilise les mêmes.

Le Lab n'ajoute pas de moteur pour ce que l'app fait déjà : les statistiques viennent de Quant Tools, les signaux du Scanner, les stratégies de Backtest, les données de société de Fundamentals, les tableaux de l'Editor. Il demande que **Historical Data** et l'**Editor** soient installés.

Le Lab sert à la recherche. Il n'envoie aucun ordre et ne touche pas aux bots de trading.

## Études

**Lab → Nouvelle étude** part d'une étude vide ou d'un modèle :

| Modèle | Demande | Question posée |
|---|---|---|
| Tester une idée | un dataset | Ce motif ou cette règle a-t-il tenu dans l'historique de l'actif ? |
| Découvrir un actif | un dataset | Quelles sont les caractéristiques de cet actif ? |
| Trouver des actifs qui se ressemblent | un dataset | Quels actifs bougent avec lui ou partagent son profil ? |
| Recherche fondamentale | une société | Que disent ses ratios, son chiffre d'affaires, ses marges et sa croissance ? |
| Scanner un ensemble d'actifs | un univers | Quels actifs de l'ensemble se démarquent ? |

Un modèle remplit la question, attache les actifs, place ses actions suggérées en tête du catalogue et rédige un objectif d'agent que vous pouvez modifier. Rien ne démarre tout seul.

Les études se rangent dans des **dossiers** (imbriqués), portent des **tags**, et se recherchent, se déplacent, se dupliquent et s'archivent. Une étude archivée est en lecture seule. Supprimer une étude supprime ses runs, ses pièces et ses notes ; deux cases décident si ses tableaux (son dossier Editor) et ses objets temporaires dans les autres modules partent avec elle.

## Univers

Un **univers** est une liste nommée d'instruments (symbole, fournisseur, timeframe) avec une plage de dates. La bibliothèque (**Lab → Univers**) est partagée : un univers peut être attaché à plusieurs études, et une étude peut en contenir plusieurs.

**Ajouter des instruments** ouvre le même sélecteur que Charts : cherchez dans toutes les sources depuis lesquelles Historical Data peut télécharger, ou prenez un instrument récent, favori ou stocké, puis cochez un ou plusieurs timeframes pour chacun. Les lignes peuvent être réordonnées ou retirées, et **Dupliquer** copie un univers.

**Début** et **Fin** fixent la plage la plus large que l'univers contient ; une fin vide signifie jusqu'à maintenant. Sans date de début, rien n'est téléchargé, et les runs lisent ce qui est déjà stocké.

Le tableau affiche, pour chaque instrument, la plage et le nombre de barres stockées, ainsi que son état : prêt, à télécharger, téléchargement, ou téléchargement échoué avec la raison.

Vous n'avez pas à préparer les données au préalable : un run lancé depuis le Lab télécharge les barres manquantes via Historical Data, les attend, puis démarre. **Télécharger** le fait à l'avance. Seule la partie de la plage qui n'est pas stockée est récupérée. Supprimer un univers conserve les barres dans Historical Data.

Le Lab ne lit aucun fichier par lui-même. Importez d'abord un CSV dans Historical Data, puis choisissez-le sous **Stockés**.

### Portée des runs

En bas de l'onglet **Univers** d'une étude, **Portée des runs** resserre chaque run de cette étude, lancé à la main ou par l'agent :

- une plage de dates à l'intérieur de celle de l'univers. Une date vide reprend celle de l'univers ;
- des jours de semaine et des sessions intraday. Les sessions ne s'appliquent pas aux barres d'un jour ou plus ;
- des dates à garder seules, ou à écarter.

Un backtest n'ouvre des trades qu'à l'intérieur de la portée. Toute autre action ne lit que les barres à l'intérieur. Le résultat d'un run indique la portée qu'il a utilisée.

## Actions

L'onglet **Actions** liste le catalogue. Choisissez une action, cochez les datasets, remplissez le formulaire, lancez.

| Famille | Actions |
|---|---|
| Découvrir | Profil d'actif (rendement, risque, distribution, régime de volatilité, tendance, saisonnalité, liquidité), Actifs similaires |
| Quant et statistiques | Risque, Statistiques, Volatilité, Régimes, Paires, Panier, Portefeuille, Régression, Ciblage de vol |
| Probabilités et événements | Événements (ce qui a suivi une condition), Kelly, Risque de ruine |
| Signaux | Scan de signal : où un signal du Scanner a tenu dans l'historique de chaque actif, et ce qui a suivi |
| Idées | Backtest : une stratégie sur chaque actif |
| Fondamentaux | Fondamentaux d'une société, Sociétés côte à côte, Série macro |
| Code | Script Python, voir [Bac à sable de code](#bac-a-sable-de-code) |

Les champs en pourcentage attendent des pourcentages : tapez `2` pour 2 %, `95` pour une confiance de 95 %.

### Signaux et stratégies sans quitter le formulaire

**Scan de signal** prend un signal enregistré dans le Scanner, ou un signal construit dans le formulaire : un événement (mouvement, gap, nouveau plus haut ou plus bas, pic de volume, expansion de range), une figure de chandeliers (engulfing, pin bar, inside bar, breakout, consolidation et d'autres) ou un moment de la journée ou de la semaine. **Le créer aussi dans le Scanner** crée une ruche de ces actifs et une alerte activée, qui notifie ensuite à chaque déclenchement.

**Backtest** prend une stratégie enregistrée dans le module Backtest, exécutée par son moteur, ou une règle construite dans le formulaire : entrer quand une condition se déclenche, tenir N barres, avec un stop et un objectif facultatifs. Cette règle tourne dans le Lab sur les barres stockées. La condition est jugée à la clôture d'une barre, l'entrée se fait à l'ouverture de la suivante, et le résultat indique les hypothèses de coûts utilisées.

### Lire un résultat

Un résultat s'ouvre sur ses chiffres clés, puis ses graphiques et ses tableaux. Événements, Scan de signal, Backtest, Paires et Actifs similaires ajoutent **une phrase de verdict** par rapport à une référence (une barre quelconque, le buy and hold, un test de cointégration), avec la règle qui l'a produite. Avec trop peu de cas, le verdict le dit au lieu de conclure.

Des actifs qui ne cotent pas sur le même calendrier sont comparés sur une horloge plus large, et le résultat la nomme.

### Tous les actifs d'un coup

Une action qui prend un seul dataset peut tourner sur **chaque actif** d'un univers, jusqu'à 100. La comparaison aligne les actifs dans un tableau : triez-le, choisissez les colonnes, exportez-le en CSV ou enregistrez-le comme tableau de l'étude. Un actif en échec est listé avec sa raison et n'arrête pas les autres.

Depuis un classement d'Actifs similaires, cochez des lignes pour en apparier une avec la cible, les profiler ou les enregistrer comme nouvel univers.

## Tableaux

Un tableau d'étude est une **base de données de l'Editor**, rangée dans le dossier Editor `Lab/<étude>`. L'onglet Tableaux les liste et **Ouvrir dans l'Editor** donne les vues, tris et filtres de l'Editor. Il n'existe qu'une copie : une modification d'un côté est la même de l'autre.

## Pièces et liens

Les **pièces** sont les fichiers d'une étude : fichiers envoyés, pages récupérées depuis une URL, exports, scripts et ce qu'ils ont produit. Le lecteur affiche PDF, HTML, Markdown, CSV, JSON, images et texte. Une page HTML récupérée s'affiche sans script et sans accès réseau. Cochez plusieurs pièces pour les supprimer en une fois.

Les **objets liés** sont les objets d'autres modules sur lesquels l'étude s'appuie : un document, un dataset, un backtest enregistré, une stratégie, un indicateur, un signal, une alerte ou une ruche du Scanner, une liste de charts. Délier ne supprime jamais l'objet. Un objet supprimé dans son module s'affiche « introuvable ».

Les **objets temporaires** sont ceux qu'un run a créés dans un autre module pour cette étude. Ils y sont nommés `lab:<code de l'étude>/...`, ce qui permet de les reconnaître. **Garder** en rend un permanent et retire le préfixe. Ils se suppriment un par un, par run ou tous ensemble ; rien n'est supprimé sans demande.

## Agent

L'onglet **Agent** prend un objectif de recherche. Le run travaille sur le serveur : fermez la page et revenez, le fil se rejoue depuis le début. Vous pouvez envoyer une instruction pendant qu'il travaille (elle est lue à la fin du tour en cours), mettre en pause, reprendre, arrêter, et poursuivre un run terminé avec une relance. Un run interrompu par un redémarrage du serveur peut être repris.

L'agent utilise les fournisseurs, modèles, personas, mémoire et serveurs MCP externes du [module Agent](/fr/modules/agent). Aucun fournisseur n'est présélectionné, et le Lab ne fonctionne pas en mode agent tant qu'aucun n'y est configuré. La partie manuelle du Lab n'en demande aucun.

Ce qu'il fait pendant un run :

- il lance les actions du catalogue, seules ou en lot, et lit leurs résultats ;
- il crée et remplit des tableaux ;
- il récupère des pages web dans des pièces et les lit ;
- il exécute du Python dans le bac à sable quand celui-ci est démarré ;
- il tient une page **Plan et notes** dans le dossier Editor de l'étude (objectif, plan, décisions, avancement, constats, questions ouvertes), relue à chaque reprise ;
- il lance des **sous-agents** pour des tâches bornées. Chacun travaille dans son propre contexte et rend un résultat court ;
- il rédige le rapport, avec une source sur chaque chiffre.

Un résultat d'outil trop long pour le contexte est stocké comme pièce et lu par tranches. Les longs runs sont compactés en un résumé.

### Accès

**Accès au-delà du Lab** fixe ce qu'un run peut atteindre hors de l'étude :

- **Recherche Lab** (par défaut) : lit tous les modules sauf ceux de trading (brokers, ordres, bots), crée dans Lab, Editor, Scanner, Backtest, Charts, Quant Tools, Fundamentals et Historical Data, ne supprime rien hors de l'étude. Ses niveaux se changent dans **Paramètres → MCP**, sur le jeton nommé « Lab research ».
- **Un de mes jetons** : les modules et les niveaux d'un jeton MCP que vous choisissez.
- **Lab seulement** : l'étude, ses actions, ses tableaux, ses pièces et ses notes.

**Mode automatique** désactivé : chaque écriture hors de l'étude vous demande d'abord, quoi que permette la persona. Activé : les créations passent. Une suppression demande dans les deux cas.

### Réglages d'un run

Par étude : le modèle de l'agent principal, des sous-agents et des résumés, le niveau de raisonnement, la fenêtre de contexte et le seuil de compaction, le maximum de tokens de sortie, les tours d'outils par run et par sous-agent, le nombre de sous-agents en parallèle, le cache du prompt, et une limite par run en tokens de sortie ou en dollars. **Consommation de l'agent** affiche les tokens, les lectures et écritures de cache, les requêtes et le coût par run, par rôle et par modèle.

## Graphe

L'onglet **Graphe** dessine le chemin d'une étude en couloirs : entrées (datasets, sources web), runs, ce que les agents ont lancé, sorties (tableaux, pièces, objets dans d'autres modules), rapport. Il est construit à partir des runs et des liens, et se met à jour pendant qu'un run travaille. Cliquez un nœud pour ouvrir le run, le tableau, la pièce ou l'objet dans son module.

## Rapport

L'onglet **Rapport** contient un rapport Markdown par étude. Il y a trois façons de le remplir, et elles se combinent :

- **Rédiger avec l'IA** démarre l'agent de l'étude. Il lit le rapport actuel, les notes et tous les résultats, puis écrit le rapport complet, ou complète celui qui existe déjà. La page affiche le texte au fil de l'écriture. Il faut un agent configuré, voir [Agent](#agent).
- **Insérer les résultats bruts** en fait un premier jet à partir des runs, tableaux et pièces. Il demande confirmation avant de remplacer un rapport qui a du contenu.
- Modifiez-le à la main.

Une source se cite avec `[run:<id>]`, `[group:<id>]` (un lot), `[piece:<id>]` ou `[table:<id>]` et se lit comme un lien numéroté vers elle. Export en Markdown, texte ou PDF.

### Graphiques dans un rapport

Un bloc de code délimité de langage `chart` trace un graphique. Il nomme une source de l'étude, jamais les chiffres : un graphique montre donc toujours ce que contient sa source :

````md
```chart
{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"], "title": "Sharpe by asset"}
```
````

| Source | Bloc |
|---|---|
| Un graphique d'un run | `{"run": "<id>", "chart": "equity"}` |
| Un chiffre clé d'un lot, une barre par actif | `{"group": "<id>", "y": "max_drawdown"}` |
| Des colonnes d'un tableau | `{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"]}` |
| Des colonnes d'une pièce CSV | `{"piece": "<id>", "kind": "line", "x": "time", "y": ["rsi"]}` |
| Une image, par exemple produite par un script | `{"piece": "<id>"}` |

L'agent écrit ces blocs lui-même. Les graphiques s'affichent sur la page et dans le PDF ; celui qui ne peut pas être tracé dit pourquoi.

## Bac à sable de code

Pour ce que le catalogue ne couvre pas, une étude peut exécuter un **script Python**. Le bac à sable est un conteneur séparé et facultatif. Sans lui, le reste du Lab fonctionne.

Démarrez-le sur l'hôte (la commande est aussi affichée dans **Réglages du Lab**, avec un bouton de copie) :

```bash
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core
```

- Le script reçoit les datasets, tableaux et pièces que vous cochez, dans `data/`, `tables/` et `pieces/`, listés dans `inputs.json`. Il écrit sous `out/`. Les fichiers écrits là deviennent des pièces, et les fichiers CSV peuvent devenir des tableaux.
- Le conteneur n'a ni réseau, ni accès à la base de données, ni secret. Il ne peut pas non plus appeler l'app.
- Limite de temps par run : 120 s par défaut, 1800 s au plus. La mémoire et le CPU sont plafonnés par `OTW_LAB_SANDBOX_MEM` (2 Go) et `OTW_LAB_SANDBOX_CPUS` (2).
- Installés : pandas, numpy, scipy, statsmodels, scikit-learn, matplotlib, pyarrow. Ajoutez des paquets dans **Réglages du Lab → Paquets supplémentaires**, puis relancez la commande pour reconstruire l'image. Le réseau ne sert qu'à la construction.

Le script et sa sortie sont conservés comme pièces du run : un calcul peut être relu et rejoué.

Le code ne démarre que depuis l'app : l'exécution de scripts n'est pas dans le catalogue MCP.

## Depuis un agent externe

Les études, univers, actions, runs, tableaux, pièces, liens, graphe et rapport du Lab sont dans le [catalogue MCP](/fr/config/ai-agents), sous le module `lab` d'un jeton. Un agent externe peut piloter une étude comme le fait l'agent intégré. L'exécution de code et le téléchargement de fichiers binaires restent en dehors.

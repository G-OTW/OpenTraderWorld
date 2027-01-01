# Référence des paramètres

Tout ce qui se trouve sous l'entrée **Paramètres** du sélecteur de modules, dans les groupes de la barre des paramètres.

## Général {#general}

### Compte

Changez votre nom d'utilisateur ou votre mot de passe. Votre mot de passe actuel est requis pour enregistrer les modifications, et changer le mot de passe vous **déconnecte de toutes les sessions**.

Un nouveau mot de passe doit comporter au moins 12 caractères et est refusé s'il figure dans les listes publiques de fuites. Voir [Règles de mot de passe](/fr/config/security#password).

**Se déconnecter** déconnecte ce navigateur.

### Valeurs par défaut

- **Langue** : s'applique immédiatement à toute l'application (en, fr, de, es, it, pt, zh).
- **Devise par défaut** et **fuseau horaire** : les valeurs de départ que les modules utilisent pour les nouveaux éléments et l'affichage.
- **Place dans la barre du haut** : affiche le code de cette place dans la barre du haut et si elle cote en ce moment. *Aucune* n'affiche rien.
- **Afficher le bouton flottant de l’Agent** : le bouton [Agent](/fr/modules/agent#the-floating-assistant) dans le coin de chaque page.

### Modules

Installez et détachez des modules. Tout est livré avec l'application : installer ne fait que rendre un module disponible dans le sélecteur et sur le dashboard ; rien n'est téléchargé. Détacher le masque et le rend inaccessible ; cochez *supprimer aussi les données* pour effacer ses données stockées (définitif).

## Sécurité et accès {#security-access}

### Sécurité

Authentification à deux facteurs, verrou de trading, social login, navigateurs actuellement connectés à votre compte, et durée maximale d'une requête. Détaillé dans [Sécurité du compte](/fr/config/security).

### Réseau {#network}

Qui peut joindre l'application : localhost, réseau local, LAN + HTTPS ou public. Détaillé dans [Réseau et accès à distance](/fr/config/network).

### Coffre {#vault}

Un endroit unique pour les clés API et secrets que l'application utilise en votre nom, au lieu de coller la même clé dans chaque module qui en a besoin.

Un **coffre** représente un service externe (p. ex. *Binance*) et contient des **clés** nommées : `apikey`, `secretkey`, etc. Créez autant de coffres et de clés que nécessaire ; les modules **branchent ensuite une clé par référence** via un sélecteur partagé, partout où un secret est demandé (connectors de fournisseurs, identifiants de flux…).

- **Valeurs en écriture seule.** Un secret est scellé à l'enregistrement et ne peut plus jamais être consulté, seulement remplacé ou supprimé. Les *noms* des clés restent visibles. Tout est chiffré au repos avec la clé maître de l'application.
- **Débrancher avant de supprimer.** Supprimer un coffre ou une clé encore branché à un module est bloqué ; retirez d'abord la référence là-bas. Chaque coffre indique combien de connexions l'utilisent.
- **Le suivi des requêtes** est optionnel et **par coffre, pas par clé** : toutes les clés d'un coffre comptent dans le même compteur. La limite est purement informative (observer et afficher) ; rien n'est jamais bridé. Il alimente la même vue que [Débit API](#api-rate).

Les secrets des flux d'actualités acceptent aussi des marqueurs en ligne <code v-pre>{{vault.item}}</code>, résolus par le planificateur au moment de l'interrogation. Voir [Actualités](/fr/modules/news-research#news).

## Connexions {#connections}

### Connecteurs de données {#data-connectors}

La liste partagée des comptes de fournisseurs de données de marché utilisés par Historical Data, Charts, Watchlists, le Journal de trading, Portfolio Tracker, Quant Tools, Fundamentals, Scanner, Options et Trading Bots : identifiants, limites de requêtes, et quels modules peuvent utiliser chacun. Détaillé dans [Connecteurs de données](/fr/config/connectors). Le même écran s'ouvre depuis le bouton de connector dans chaque module de données, et l'ancienne page **/connectors** mène désormais ici.

### Brokers {#brokers}

La liste partagée des **comptes broker** utilisés par le Journal de trading, Portfolio Tracker, Charts, Trading Bots, MyWealth et le Calculateur fiscal : identifiants, réglages par broker, et quels modules peuvent utiliser chacun. Détaillé dans [Comptes broker](/fr/config/brokers). Un compte ne fait que lire tant que vous n'activez pas son autorisation **trading** ; le graphique peut alors y passer, modifier et annuler des ordres et clôturer des positions. Le trading réel, les limites de risque et les [comptes de paper trading](/fr/config/paper-trading) se règlent ici aussi. Voir [Trader depuis le graphique](/fr/config/trading).

### Sessions de marché {#sessions}

Des fenêtres de trading nommées (début, fin, jours) dans le fuseau horaire propre à la place, de sorte qu'elles suivent l'heure d'été. Une alerte de graphique peut se déclencher une fois par session.

### Places boursières {#exchanges}

Les horaires réguliers de chaque place dans son propre fuseau horaire, pauses de midi, jours fériés et demi-journées, et si elle est ouverte en ce moment. Le calendrier est rafraîchi depuis le projet une fois par semaine ; **Vérifier maintenant** le récupère à la demande.

### Notifications {#notifications}

La liste partagée des **canaux de notification** : où l'application a le droit de pousser, créés une fois et réutilisés par chaque module qui notifie.

Un canal est une destination **qui vous appartient**. Chacun contient un secret, saisi ici ou branché depuis le [Coffre](#vault), scellé à l'enregistrement et jamais réaffiché.

| Canal | Ce que vous apportez | Secret | Autres champs |
|---|---|---|---|
| **E-mail** | votre propre serveur SMTP | mot de passe | hôte, port (587 STARTTLS, 465 TLS), expéditeur, destinataire, nom d'utilisateur |
| **Telegram** | un bot BotFather | token du bot | identifiant du chat |
| **Slack** | un Incoming Webhook | l'URL du webhook | aucun |
| **Discord** | un Webhook de salon | l'URL du webhook | aucun |

Les quatre sont gratuits pour l'hôte : vous apportez le compte, l'application n'impose aucune inscription. Certains champs **non secrets** acceptent aussi un élément du coffre, l'**identifiant du chat** Telegram par exemple, afin qu'un canal puisse être configuré sans que cet identifiant soit en clair dans la configuration.

Les modules auxquels un canal peut être accordé :

| Module | Ce qu'il pousse |
|---|---|
| **RemindMe** | un rappel déclenché |
| **Watchlists** | une alerte de prix, le résumé quotidien des plus fortes variations |
| **Mailbox** | un compte mail qui demande de l'attention |
| **Webhooks** | une charge entrante redirigée vers un module |
| **Historical Data** | une longue pause, la fin d'un lot de téléchargements, un flux live coupé depuis deux minutes puis rétabli |
| **Charts** | une alerte de graphique déclenchée, un compte arrêté à sa limite de perte, une position qui a divergé ou un ordre resté non réglé chez le broker |
| **Journal** | l'enrichissement par données de marché d'un nouveau trade, une synchronisation broker qui a apporté des trades, une synchronisation en échec, un import broker en arrière-plan terminé |
| **Trading Bots** | une exécution ou une action de garde-fou d'un bot, ou son résumé groupé |
| **Portfolio Tracker** | les alertes de dérive, de concentration et de trades planifiés, le résumé, une synchronisation broker qui a écrit ou mis en attente des opérations, une synchronisation en échec, un import broker en arrière-plan terminé |
| **Fundamentals** | une nouvelle période pour une série, de nouveaux dépôts réglementaires pour une société |
| **Scanner** | les résultats d'une alerte (un résumé par passage, ou un par résultat), une alerte qui ne peut pas s'exécuter |
| **Subscriptions** | un renouvellement ou une fin d'essai, une catégorie au-dessus de son budget mensuel |
| **MyWealth** | la liste hebdomadaire des évaluations à mettre à jour |
| **Tax Calculator** | une récupération broker en arrière-plan pour une année fiscale, terminée ou en échec |
| **Automator** | tout ce qu'un bloc `notify` envoie |
| **Sécurité (connexions, jetons, exposition)** | pas un module : une connexion depuis une nouvelle adresse, des mots de passe ou codes erronés, les tokens et passerelles des agents, le contrôle externe, l'exposition réseau, les méthodes de connexion, le verrou de trading, une sauvegarde prise avec les identifiants. Voir [Sécurité du compte](/fr/config/security#sessions) |

- **Autorisations, par module.** Chaque canal nomme les modules autorisés à lui envoyer, ou *tous*. La vérification s'exécute côté serveur : un module à qui aucun canal n'a été accordé ne peut pas l'atteindre, et le secret de ce canal n'est même jamais déchiffré pour lui.
- **Un interrupteur par canal.** Désactiver un canal le fait taire partout sans le supprimer ni supprimer ses identifiants.
- **Envoi de test** avant de vous y fier.

**Son d'alerte.** Choisissez l'un de sept sons courts (ou *Aucun*, le défaut) et appuyez sur *Écouter* pour l'entendre. Il joue dans l'app ouverte quand une alerte de graphique, de watchlist ou de scanner se déclenche ; les alertes simultanées sonnent une seule fois. Le navigateur garde le son bloqué jusqu'à votre premier clic ou appui de touche dans l'onglet. Le choix est enregistré dans votre compte, donc il vous suit sur un autre navigateur.

**Son des rappels** fonctionne de la même façon, pour un rappel RemindMe qui se déclenche pendant que l'app est ouverte.

Le même écran s'ouvre depuis chaque module qui notifie, afin qu'un canal puisse être ajouté sur le moment sans quitter la page où vous êtes. Il est volontairement absent du catalogue [MCP](#mcp) : aucun agent ne peut créer un canal ni élargir une autorisation.

### MCP {#mcp}

Laissez des agents IA utiliser l'application via une passerelle contrôlée. Détaillé dans [Agents IA (MCP)](/fr/config/ai-agents).

### Contrôle externe {#external-control}

Pilotez l'application depuis un canal de chat (Telegram, Slack, Discord). Détaillé dans [Contrôle externe (chat)](/fr/config/external-control).

## Voix {#voice}

Commandes push-to-talk et dictée. Détaillé dans [Commande vocale](/fr/config/voice). Le microphone ne fonctionne qu'en HTTPS ou sur localhost.

### Parole et raccourci

Le moteur de reconnaissance vocale et les deux raccourcis.

### Commandes vocales

Vos commandes vocales.

## Données {#data}

### Gérer les données

Utilisation du stockage par module (tables, lignes, taille) avec le total de la base, et une action **Effacer** pour supprimer définitivement les données d'un module (saisissez son nom pour confirmer). L'effacement est irréversible.

Les modules qui gardent des enregistrements datés (mails, actualités, événements de calendrier, notifications, événements webhook, historique d'exécutions, conversations de l'agent, événements des bots, résultats du scanner, tâches de téléchargement, documents de fundamentals) ont aussi **Nettoyer** : cette action supprime uniquement ce qui est plus ancien qu'un âge choisi en jours, semaines, mois ou ans. La boîte de dialogue indique ce que chacun conserve (mails étoilés, rappels, workflows, bougies…). Le nettoyage est irréversible lui aussi.

### Cache des graphiques {#chart-cache}

Les barres qu'un graphique a chargées restent dans ce navigateur : revenir sur un symbole ou recharger la page redessine aussitôt et ne récupère que les barres les plus récentes. Deux réglages, gardés par navigateur comme le cache lui-même :

- **Garder les barres chargées** : jusqu'à la fermeture de l'onglet, 1 heure, 6 heures, 1 jour (le défaut), 3 jours ou 7 jours, à compter de la dernière fois qu'un graphique a écrit la série.
- **Vider à la déconnexion** (activé par défaut) : se déconnecter vide le cache dans ce navigateur.

### Versions {#versioning}

Deux interrupteurs : **Fichiers de l'éditeur** et **Stratégies**, chacun avec le nombre de versions stockées et leur taille. En activer un avertit que chaque version est une copie complète et que la base grossit à chaque fois (les images et vidéos ne sont jamais dupliquées). En désactiver un demande s'il faut conserver les versions (masquées jusqu'à la réactivation) ou toutes les supprimer. Une fois un domaine activé, le versionnage s'active par fichier ou par stratégie depuis son menu d'historique : voir [Éditeur](/fr/modules/productivity#editor) et [Backtest](/fr/modules/market-data#strategies-and-custom-indicators).

### Sauvegarde et restauration

Deux onglets, chacun avec un côté **Sauvegarde** et un côté **Restauration** :

- **Complète** : commandes `pg_dump` et `psql` prêtes à copier pour votre déploiement, y compris les variantes chiffrées, plus l'état de la sauvegarde automatique sur les instances qui en exécutent une.
- **Partielle** : choisissez les modules voulus, téléchargez-les dans un seul zip, et rechargez ce zip ici ou sur une autre instance. Les deux côtés sont comptés d'abord : ce que vous prenez, par module et par table, et ce que contient un fichier que vous chargez face à ce qui est déjà là.

Voir [Sauvegarde et restauration](/fr/guide/backup-restore).

## Système {#system}

### Mettre à jour l'app

Affiche la version actuelle, vérifie sur GitHub s'il en existe une plus récente, et liste les commandes de mise à jour à exécuter sur l'hôte. Voir [Mise à jour](/fr/guide/updating).

### Journaux

Le stockage de logs propre à l'application, avec recherche par message/cible. Le **niveau de capture** définit la gravité minimale écrite dans le stockage (effet immédiat). Les niveaux plus bas capturent plus de détails et utilisent plus d'espace. Vous pouvez effacer les logs stockés ici.

### Débit API {#api-rate}

Un dashboard des appels sortants vers les fournisseurs de données externes (données de marché, change, cotations, flux), comptés par jour UTC : nombre de requêtes par fournisseur, erreurs, réponses de limitation de débit, limites publiées quand elles sont connues, et une liste des dernières limitations atteintes. Il existe pour que vous voyiez à quel point vous approchez des limites des offres gratuites d'un fournisseur.

**Cette page ne bride jamais rien** : elle observe seulement. La [limite de requêtes propre à un connector](/fr/config/connectors#request-limits) est la seule limite que l'application respecte, et seulement à quelques endroits : les récupérations à la demande du graphique s'y arrêtent, les téléchargements Historical Data se mettent en attente jusqu'au renouvellement de sa fenêtre, les flux live interrogés se mettent en pause et les actualisations Fundamentals attendent. Partout ailleurs une limite informe et avertit, et c'est le fournisseur qui reste celui qui dit non.

### Crédits

Les sources de données et projets amont que chaque module peut utiliser, y compris les fournisseurs que vous n'avez pas configurés.

### À propos

Version, liens du projet et boutons de partage.

## Juridique et risques {#legal-risk}

Trois pages de lecture.

### Conditions et responsabilité

Les conditions d'utilisation.

### Licence

La licence FSL-1.1-MIT en langage clair ; le fichier `LICENSE` fait foi.

### Risques trading et données

Risques de trading, tiers et cyber.

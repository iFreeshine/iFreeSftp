# Journal des modifications

English | [简体中文](CHANGELOG.zh-CN.md) | [繁體中文](CHANGELOG.zh-TW.md) | [Русский](CHANGELOG.ru.md) | [Español](CHANGELOG.es.md) | [日本語](CHANGELOG.ja.md) | [Deutsch](CHANGELOG.de.md) | [한국어](CHANGELOG.ko.md) | Français | [Português (Brasil)](CHANGELOG.pt-BR.md)

## [0.9.6] - 2026-12-28

### Ajouté

- Négociation prioritaire d'échange de clés post-quantique : `mlkem768x25519-sha256` placé en tête de l'ordre de négociation
- Métadonnées de l'exécutable Windows complétées ; manifeste `asInvoker` amélioré ; icône actuelle de l'application conservée

### Modifié

- Mises à jour des dépendances
- Améliorations de l'interface

## [0.9.5] - 2026-12-21

### Ajouté

- Coloration syntaxique dans l'éditeur intégré (syntect + two-face, plus de 100 langages ; palettes Nord sombre / InspiredGitHub claire ; les fichiers de plus de 1 Mio ou 20 000 lignes reviennent au texte brut)

### Corrigé

- Ajustements de l'interface

## [0.9.4] - 2026-12-07

### Modifié

- Mises à jour des dépendances : egui 0.38, russh 0.66.1 (avec deux correctifs de sécurité), russh-sftp 4.0, wgpu 30.0.2 ; chaîne d'outils Rust 1.100.1

### Corrigé

- Les messages de l'interface sont désormais entièrement couverts par le dictionnaire de langue dans les six langues
- Fermer le dernier onglet du volet gauche se comporte maintenant comme à droite (retour à la page-guide de l'état vide)

## [0.9.3] - 2026-12-02

### Ajouté

- Quatre langues d'interface supplémentaires : Traditional Chinese, Русский, Español, 日本語 ; l'application suit la langue du système au premier lancement
- Les packs de langues communautaires externes (`locales\*.toml` à côté de l'exécutable) peuvent ajouter une langue ou affiner les traductions intégrées
- Invite de confirmation avant la suppression d'un hôte
- Une boîte de dialogue apparaît désormais en cas d'échec du lancement de l'éditeur externe

### Modifié

- Affinements de l'interface

### Corrigé

- Les éléments de l'interface conservent la langue sélectionnée après un changement
- Menus contextuels des zones de texte inopérants dans le panneau des hôtes et les pages de paramètres

## [0.9.2] - 2026-11-24

### Ajouté

- Serveur MCP intégré (`ifreesftp mcp`, stdio) : les clients MCP peuvent parcourir les répertoires distants et transférer des fichiers via les hôtes existants ; les outils basés sur les chemins sont protégés par la liste d'autorisation `mcp_daemon.json` (une liste vide refuse tout par défaut), les suppressions sont confirmées en deux phases et les écritures utilisent un verrou optimiste — voir [docs/mcp.md](docs/mcp.md)
- Nouvelle catégorie « MCP » dans les paramètres : aperçu, accès au fichier de configuration et lien vers la documentation
- Divers affinements de la logique des paramètres

### Modifié

- Peaufinage du thème clair/sombre

### Corrigé

- Corrections de l'interface

## [0.9.1] - 2026-11-18

### Ajouté

- Glisser des fichiers de l'Explorateur vers un volet distant les téléverse immédiatement ; Maj+relâcher met simplement le lot en attente pour vérification, à mettre en file manuellement
- Deux nouveaux modes de sélection au lasso : Maj+glisser depuis une ligne, et lasso au bouton droit

### Modifié

- La connexion à un hôte s'ouvre désormais directement dans un onglet, sans l'écran d'état vide initial
- Petits ajustements de l'interface

### Corrigé

- Petites corrections de l'interface

## [0.9.0] - 2026-11-07

Première version de l'édition Rust native : une réécriture du client C#/WinUI 3 en un seul exécutable, sans runtime embarqué (eframe 0.37 / egui, russh 0.65).

### Ajouté
- Fenêtre principale à double volet et onglets multiples : onglets indépendants des deux côtés (local ou distant), panneau de cartes d'hôtes, sessions par onglet.
- Vraies connexions SSH/SFTP (russh, backend ring) : authentification par mot de passe et clé privée (OpenSSH/PEM), keep-alive, délais d'expiration de connexion/opération, nouvelles tentatives avec délai.
- Sécurité des connexions : confirmation de l'empreinte de l'hôte à la première connexion (SHA256) avec archives épinglées, barrière silencieuse fail-closed pour les connexions de transfert et d'exécution, rejet pur et simple des clés de serveur modifiées.
- File d'attente de transfert : transferts par glisser-déposer et menu contextuel, progression par fichier, onglets en attente/en échec, relance par lot ; transferts de répertoires accélérés par tar au-delà d'un seuil de nombre de fichiers (empaquetage côté serveur, flux unique) avec repli par fichier ; transferts reprenables à partir d'offsets d'octets.
- Vérification après transfert (désactivée par défaut) : hachage côté serveur via le canal d'exécution (SHA-256/512 ; SM3 via openssl côté serveur), fichiers non concordants marqués en échec.
- Outils serveur : grille chmod avec récupération en direct, boîte de dialogue de sommes de contrôle SHA-256/SHA-512/SM3, console de commandes hôtes avec journal de session complet, suppression de répertoires côté serveur via `rm -rf` avec repli sur la récursion SFTP.
- Éditeur intégré avec édition distante et réenregistrement : téléchargement d'une copie temporaire, détection de conflit mtime, nettoyage des fichiers temporaires par hôte ; prise en charge des éditeurs externes.
- Assistant d'import de sessions : analyse après consentement de WinSCP (INI/registre), du gestionnaire de sites FileZilla, de PuTTY, d'OpenSSH `~/.ssh/config` et des archives iFreeSftp ; aperçu tenant compte des doublons ; mots de passe et commandes post-connexion jamais importés.
- Comparaison de fichiers en navigation synchronisée, sélection multiple au lasso, thèmes clair/sombre, bascule chinois/anglais à l'exécution.
- Enregistrement (builds de publication uniquement) : vérification hors ligne des codes d'enregistrement par ECDsa P-256, badge de soutien, annonces distantes ; les builds compilés depuis ce dépôt n'ont pas d'entrée d'activation.
- Durcissement de la sécurité : détection des boucles de répertoires et limite de profondeur de 128 niveaux dans les parcours locaux, délai d'expiration de la confirmation d'empreinte, file d'attente en veille sans boucle active.

### Notes
- Voir la matrice de capacités du README pour les différences délibérées avec l'édition C# (préservation du mtime par fichier, décisions de conflit au niveau du lot, pas de repli de vérification locale, SM3 côté serveur uniquement).
- Transfert direct distant→distant côté serveur (un seul `cp` côté serveur) prévu mais pas encore livré ; les copies sur le même hôte passent actuellement par la machine locale.

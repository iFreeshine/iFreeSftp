# iFreeSftp

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Русский](README.ru.md) | [Español](README.es.md) | [日本語](README.ja.md) | [Deutsch](README.de.md) | [한국어](README.ko.md) | Français | [Português (Brasil)](README.pt-BR.md)

Un client SFTP pour Windows et Linux avec deux panneaux et des onglets multiples — rapide, sécurisé et totalement gratuit. Implémentation native en Rust + egui, binaire en un seul fichier, aucun runtime embarqué.

![Version](https://img.shields.io/badge/version-0.9.6-4C8BF5) ![License](https://img.shields.io/badge/license-AGPL--3.0-4C8BF5) ![Platform](https://img.shields.io/badge/platform-Windows_%7C_Linux-4C8BF5)

Site web <https://ifrees.top> · Releases <https://github.com/iFreeshine/iFreeSftp/releases> · Obtenir un code d'enregistrement <https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115>

> **Gratuit pour toujours** : toutes les fonctions sont gratuites pour tous les utilisateurs, pour toujours. Le badge de soutien est une simple marque honorifique volontaire — l'enregistrement ne débloque ni ne restreint quoi que ce soit.
>
> **Licence** : publié sous [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html). Ce dépôt est un **instantané du code source publié** — certaines fonctionnalités (comme l'enregistrement et la recherche de mises à jour) ne sont disponibles que dans les versions officielles publiées. Compiler depuis cette source fonctionne tel quel (voir « Compiler » plus bas). Il est publié pour démonstration et pour le fork, et **ne correspond pas forcément à l'application publiée**.

---

## Captures d'écran

| | |
|---|---|
| ![Deux panneaux, thème sombre](docs/screenshots/1.png) | ![Deux panneaux, thème clair](docs/screenshots/2.png) |
| ![Import de sessions](docs/screenshots/3.png) | ![Sommes de contrôle](docs/screenshots/4.png) |

## Pourquoi iFreeSftp

- **Transferts multi-dossiers ultra-rapides** — les répertoires au-delà du seuil sont empaquetés en tar côté serveur dans un flux unique et dépaquetés à l'arrivée : un arbre de 10 000 fichiers passe en un seul aller-retour au lieu d'échanges fichier par fichier ; uploads, téléchargements et distant→distant sur le même hôte reçoivent le même traitement, avec repli automatique par fichier, reprise par offset d'octet et hachage facultatif après transfert (SHA-256/512/SM3, calculé en local et sur le serveur) pour détecter tôt toute corruption
- **Décisions de conflit fichier par fichier** — la boîte de dialogue d'écrasement est une liste à cocher : cochez exactement les fichiers à écraser et décochez le reste, avec tout-sélectionner pour le lot ; les éléments dont la cible est plus récente que la source démarrent décochés, donc un seul fichier modifié n'impose jamais un choix tout-ou-rien
- **Deux panneaux, onglets multiples façon IDE** — les deux fenêtres de dossiers hébergent des onglets indépendants (locaux ou distants), pour travailler sur plusieurs hôtes à la fois sans jongler avec les fenêtres
- **Serveur MCP intégré** — branchez votre assistant IA sur vos serveurs : les clients MCP comme Claude Desktop et Cursor parcourent les répertoires distants et déplacent des fichiers via vos hôtes existants, avec liste blanche de chemins, confirmation de suppression en deux phases et journal d'audit complet (voir [docs/mcp.md](docs/mcp.md))
- **Import d'hôtes en un clic** — vous quittez WinSCP, FileZilla, PuTTY ou la config OpenSSH ? Vos hôtes vous suivent : scan local après consentement, aperçu avec détection des doublons, cochez ce qu'il faut importer ; seules les métadonnées de connexion voyagent, les mots de passe ne sont jamais lus
- **Sécurisé par défaut** — les empreintes des hôtes sont confirmées à la première connexion (SHA256) puis épinglées ; une clé de serveur modifiée est rejetée sans appel pour contrer les attaques de l'homme du milieu ; les mots de passe sont stockés chiffrés ; chaque lien émis par le serveur (annonces, mise à jour, achat) passe une garde stricte http(s)-only avant d'être ouvert
- **Éditeur intégré avec édition distante et renvoi automatique** — téléchargez une copie temporaire, modifiez, enregistrez, upload automatique ; la détection de conflit mtime vous avertit si le fichier a changé entre-temps
- **Ergonomie d'un vrai gestionnaire de fichiers** — transfert par glisser-déposer, sélection au lasso, comparaison de fichiers en navigation synchronisée, file de transfert avec progression par fichier et relance
- **Outils serveur à portée de main** — grille chmod avec lecture en direct, sommes de contrôle côté serveur, console de commandes hôte avec journal de session complet ; `rm -rf` côté serveur pour supprimer rapidement des répertoires, avec repli sur la récursion SFTP
- **Gestion de connexion soignée** — délais d'attente connexion/opération, relance avec temporisation, keep-alive ; les erreurs s'affichent dans la barre d'état et le panneau de journal au lieu de bloquer indéfiniment
- **Un seul fichier, sans installation** — un fichier portable, aucun runtime à installer : un exe Windows dont la table d'importation ne contient que des DLL système, ou un tar.gz Linux ; thèmes sombre/clair, interface anglaise et chinoise commutable en cours d'exécution

## La comparaison

Comment iFreeSftp se positionne face aux clients SFTP les plus répandus sous Windows (compilé à partir de la documentation publique des éditeurs, octobre 2026 — corrections bienvenues via une issue) :

| | iFreeSftp | WinSCP | FileZilla | MobaXterm |
|---|---|---|---|---|
| Licence | AGPL-3.0, gratuit | GPL, gratuit | GPL, gratuit | Freemium (édition Home limitée, Pro payant) |
| Deux panneaux, onglets indépendants des **deux** côtés | ✓ | onglets de sessions, panneaux fixes | panneaux fixes, sans onglets | onglets terminal + navigateur SFTP latéral |
| Distant→distant direct côté serveur | △ prévu — les copies sur le même hôte transitent actuellement par votre machine sous forme d'un flux empaqueté unique (tar) | retransfère fichier par fichier via votre PC | ✗ non pris en charge | ✗ non pris en charge |
| Édition distante avec renvoi automatique | ✓ | ✓ | △ invite à l'enregistrement | △ via le navigateur SFTP |
| Comparaison de deux dossiers en navigation synchronisée | ✓ | ✓ (synchronize) | ✗ | ✗ |
| Sommes de contrôle côté serveur (SHA-256/512, SM3) | ✓ (SM3 uniquement via openssl côté serveur) | ✓ | ✗ | ✗ |
| Exe unique portable, sans installation | ✓ | ✓ | △ | ✓ |
| Serveur MCP intégré (intégration IA) | ✓ | ✗ non intégré | ✗ | ✗ |

## Téléchargement

Récupérez la dernière `iFreeSftp-vX.Y.Z-win-x64.zip` depuis la page [GitHub Releases](https://github.com/iFreeshine/iFreeSftp/releases) ou [ifrees.top](https://ifrees.top) :

```
ifreeSftp.exe           # single exe — that's all (no runtime, no DLLs to bundle)
```

Décompressez où vous voulez et lancez `ifreeSftp.exe`. Ou compilez depuis les sources (plus bas).

> Ne téléchargez que depuis les liens ci-dessus ; les copies reconditionnées par des tiers n'offrent aucune garantie d'intégrité.

## Captures d'écran

<!-- TODO: Rust UI screenshots pending — see MIGRATION.md §7. Do not reuse the C#/WinUI 3 screenshots. -->

## Compiler depuis les sources

Prérequis : Windows et [Rust](https://rustup.rs) (toolchain épinglée par `rust-toolchain.toml`).

```powershell
.\build.ps1 build      # Debug build (compiles out of the box)
.\build.ps1 test       # cargo test
.\build.ps1 run        # Build and run
.\build.ps1 release    # Build Release -> release\ifreeSftp-<ver>-win64.exe (exécute d'abord les vérifications de version ; les artefacts de publication officiels sont compilés séparément)
.\build.ps1 clean      # Clean
```

Remarque : certaines fonctionnalités (comme l'enregistrement et la recherche de mises à jour) ne sont disponibles que dans les versions officielles publiées ; un binaire compilé depuis cette source n'inclut pas ces accès, mais compile et fonctionne entièrement. **L'application publiée (Windows 64 bits, Microsoft Store, Linux) inclut l'ensemble des fonctionnalités** — cet instantané de démonstration n'est pas garanti identique.

## Structure du dépôt

```
ifreeSftp/                     # Rust workspace (src/ + build.rs + Cargo.toml + toolchain pins)
tools/
└── check-version.ps1          # Version consistency gate (Cargo.toml <-> README badge <-> CHANGELOG)
.github/workflows/build.yml    # CI: source build + test on push/PR
docs/screenshots/              # Screenshots
build.ps1                      # Build script
MIGRATION.md                   # Update & release rules for this repository (read before changing)
```

## Fonctionnalités

| Module | Points clés |
|---|---|
| Fenêtre principale | **Deux panneaux + onglets multiples** : chaque côté héberge des onglets indépendants (barre d'onglets façon IDE) ; par onglet, navigation locale ou connexion distante ; file de transfert, panneau commandes/journal de l'hôte |
| Connexion | connexions russh (backend ring), authentification par mot de passe ou clé privée (OpenSSH/PEM), keep-alive |
| Gestionnaire d'hôtes | cartes d'hôtes : ajouter/modifier/dupliquer/supprimer, clic pour connecter, hôte actif mis en évidence |
| Import de sessions | import en un clic depuis WinSCP (INI/registre), le gestionnaire de sites de FileZilla, PuTTY, `~/.ssh/config` d'OpenSSH et l'archive propre d'iFreeSftp ; assistant demandant d'abord le consentement, avec aperçu et déduplication ; mots de passe et commandes de connexion jamais importés — seules les métadonnées de connexion |
| Sécurité de connexion | confirmation de l'empreinte de l'hôte (SHA256) à la première connexion, mémorisée ensuite ; clé de serveur modifiée rejetée sans appel (protection MITM) |
| Délais et relances | délai de connexion, délai par opération (erreurs affichées dans la barre d'état et le panneau de journal), nombre max de relances, temporisation entre relances, intervalle keep-alive |
| Transfert | glisser-déposer et menu contextuel ; les transferts de répertoires sont empaquetés en un flux tar au-delà du seuil de fichiers (repli par fichier) ; transferts reprenables ; file de transfert avec onglets en attente/échoués et relance complète ; protection contre les boucles de répertoires et les profondeurs de 128 niveaux |
| Vérification après transfert | hachage facultatif des deux côtés (SHA-256/512/SM3) : toujours calculé en local, plus commandes côté serveur via le canal exec si disponible ; les fichiers divergents sont marqués échoués ; ignoré si l'un des côtés ne peut produire de hash (voir matrice des capacités) |
| Paramètres | catégories (apparence/connexion/éditeur/transfert/enregistrement), application en direct, persistés en JSON sous `%LOCALAPPDATA%\iFreeSftp\` |
| Badge de soutien | activation par code d'enregistrement dans la version provenant d'ifrees.top (vérification ECDsa P-256 hors ligne), badge doré « Supporter », annonces distantes (l'activation n'est pas incluse dans un binaire compilé depuis les sources de ce dépôt) ; l'enregistrement ne change jamais les fonctionnalités |
| Localisation | Français/English/简体中文/繁體中文/Русский/Español/日本語/Deutsch/한국어/Português (Brasil) commutables à l'exécution, plus packs de langue communautaires via `locales\*.toml` à côté de l'exe ; toutes les chaînes traduites |
| Thèmes | sombre / clair |
| Édition de fichiers | éditeur intégré : menu « Éditer » détecté par le contenu (sonde des premiers 8 Ko, pas de listes d'extensions), coloration syntaxique (syntect, plus de 100 langages), numéros de ligne, recherche, annulation ; éditeur externe pris en charge |
| Édition distante | copie temporaire téléchargée + upload automatique à l'enregistrement ; détection de conflit mtime avec boîte de confirmation ; nettoyage des temporaires par hôte |
| Menus contextuels | menu local complet (transférer vers l'autre côté, éditer, renommer, supprimer, nouveau dossier/fichier, actualiser) ; le menu distant ajoute la grille chmod avec lecture en direct et sommes SHA-256/SHA-512/SM3 |
| Comparaison de fichiers | sous réserve de la navigation synchronisée ; aligne les deux listes par nom et met en évidence les lignes présentes d'un seul côté (attention) et celles différant par taille/mtime (critique) |
| Sélection au lasso | sélection par glissement de plusieurs entrées dans les deux listes, Ctrl pour ajouter |
| Serveur MCP | serveur MCP (Model Context Protocol) intégré dans les binaires publiés : 18 outils couvrant sessions, navigation, transfert et suppression ; liste blanche de chemins (`allow_roots`), limites de débit, suppression en deux phases avec jeton de confirmation, journal d'audit — voir [docs/mcp.md](docs/mcp.md) |

## Architecture

Application de bureau sans backend serveur ; un crate de workspace unique :

- **UI** : egui 0.37 / eframe — `src/ui/` (panneaux, boîtes de dialogue, panneau d'hôtes, paramètres, fenêtre de l'éditeur, assistant d'import)
- **SSH/SFTP** : russh 0.65 (backend ring) + russh-sftp 3.0 ; un thread de travail dédié exécute un runtime tokio current-thread, le thread UI échange commandes/événements par canaux sans jamais bloquer la frame
- **Transfert** : worker de file avec mode répertoire accéléré par tar, reprise, vérification après transfert, parcours de répertoires par pile explicite avec gardes de boucle/profondeur
- **Enregistrement** : disponible uniquement dans les versions officielles publiées (voir la note ci-dessus)
- **Runtime** : Rust `x86_64-pc-windows-gnu`, liaison CRT autonome — la table d'importation ne contient que des DLL système Windows

## Matrice des capacités (formulation publique)

Là où le comportement diffère de l'édition C# ou des attentes naïves, ce tableau fait foi :

| Capacité | Statut | Remarques |
|---|---|---|
| Préservation du mtime par fichier | **Pris en charge** | les uploads définissent le mtime distant (SFTP SETSTAT) ; les téléchargements restaurent le mtime local ; les transferts tar transportent le mtime nativement ; interrupteur dans les paramètres de transfert (« Conserver la date de modification après le transfert ») |
| Préservation du mtime dans les transferts tar | Pris en charge | les archives tar transportent mtime/permissions nativement, dans les deux sens |
| Décisions de conflit de transfert | Par élément | la boîte d'écrasement est une liste à cocher par fichier — cocher pour écraser, décocher pour ignorer, tout-sélectionner pour le lot ; les éléments dont la cible est plus récente sont décochés par défaut ; annuler abandonne tout le lot en attente |
| Structure de vérification après transfert | Double côté | le côté local est toujours calculé (M-11, SM3 inclus) ; le côté serveur dépend du canal exec — si l'un des côtés ne peut produire de hash, la vérification est ignorée pour ce fichier |
| SM3 | **Pris en charge en local** | implémentation en flux intégrée de GB/T 32905-2016 (`src/sm3.rs`, zéro nouvelle dépendance, épinglée aux vecteurs de test de l'annexe A de la norme) ; le SM3 côté serveur fonctionne via `openssl dgst -sm3` si disponible |
| Hachage côté serveur sur serveurs Windows | Non pris en charge | shell non POSIX ; le menu des sommes de contrôle est désactivé |
| Clés privées `.ppk` | Non pris en charge | russh ne lit que les clés OpenSSH/PEM |
| hosts.json corrompu | Sauvegarde horodatée | l'archive illisible est copiée telle quelle vers `hosts.json.corrupt-{timestamp}.bak`, un avis rouge dans le panneau d'hôtes indique où sont passées les données, et la partie lisible se charge quand même |

## Enregistrement / badge de soutien

Paramètres → Enregistrement (binaires publiés) : code d'enregistrement vérifié hors ligne, badge doré « Supporter », annonces distantes. **L'enregistrement ne change jamais les fonctionnalités** — le badge est pur honneur. La vérification s'exécute entièrement hors ligne (ECDsa P-256). Un binaire compilé depuis ce dépôt n'a pas d'entrée d'activation.

## Sponsoring

Si iFreeSftp vous fait gagner du temps, un petit parrainage fait avancer le développement — et s'accompagne d'un badge doré **Supporter** dans l'application :

- International : [Ko-fi Commissions](https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115) — commandez directement un code d'enregistrement
- Chine continentale : [爱发电 · article code d'enregistrement](https://afdian.com/item/3a69f926c4ac11f1878052540025c377) (WeChat / Alipay ; les détails complets peuvent nécessiter une connexion)

Après le parrainage, ouvrez une demande sur Ko-fi Commissions ou 爱发电 avec le nom que vous souhaitez voir sur le badge ; l'auteur renvoie un code d'enregistrement signé (voir Paramètres → Enregistrement).

## Licence

[GNU AGPL-3.0](LICENSE) — Copyright © 2026 [ifrees.top](https://ifrees.top)

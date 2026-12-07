# iFreeSftp

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Русский](README.ru.md) | [Español](README.es.md) | [日本語](README.ja.md) | Deutsch | [한국어](README.ko.md) | [Français](README.fr.md) | [Português (Brasil)](README.pt-BR.md)

Ein SFTP-Client für Windows und Linux mit zwei Fenstern und mehreren Tabs — schnell, sicher und vollständig kostenlos. Native Implementierung in Rust + egui, einzelne Binärdatei, keine mitgelieferte Laufzeitumgebung.

![Version](https://img.shields.io/badge/version-0.9.4-4C8BF5) ![License](https://img.shields.io/badge/license-AGPL--3.0-4C8BF5) ![Platform](https://img.shields.io/badge/platform-Windows_%7C_Linux-4C8BF5)

Website <https://ifrees.top> · Releases <https://github.com/iFreeshine/iFreeSftp/releases> · Registrierungscode erhalten <https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115>

> **Dauerhaft kostenlos**: Alle Funktionen sind für alle Nutzer dauerhaft gratis. Die Unterstützer-Badge ist eine rein freiwillige Ehrenauszeichnung — die Registrierung schaltet nichts frei und schränkt nichts ein.
>
> **Lizenz**: veröffentlicht unter der [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html). Dieses Repository ist ein **veröffentlichter Quellcode-Snapshot** — der Code für Registrierung/Update und andere private Module ist bewusst ausgeschlossen. Ein Build aus diesem Quellcode funktioniert ohne weitere Schritte (kein Aktivierungseintrag vorhanden; siehe „Build“ unten). Er wird zur Vorstellung und zum Forken veröffentlicht und **entspricht nicht garantiert der veröffentlichten Anwendung**.

---

## Screenshots

| | |
|---|---|
| ![Zwei Fenster, dunkles Design](docs/screenshots/1.png) | ![Zwei Fenster, helles Design](docs/screenshots/2.png) |
| ![Sitzungsimport](docs/screenshots/3.png) | ![Prüfsummen](docs/screenshots/4.png) |

## Warum iFreeSftp

- **Blitzschnelle Multi-Ordner-Übertragungen** — Verzeichnisse oberhalb des Schwellenwerts werden auf dem Server als ein einziger tar-Strom gepackt und am Ziel entpackt: ein Baum mit 10.000 Dateien bewegt sich in einem einzigen Durchgang statt in Kommunikation pro Datei; Uploads, Downloads und Remote→Remote auf demselben Host erhalten dieselbe Behandlung, mit automatischem Fallback auf einzelne Dateien, Fortsetzung ab Byte-Offset und optionaler Hash-Prüfung nach der Übertragung (SHA-256/512/SM3, lokal und auf dem Server berechnet), um Beschädigung früh zu erkennen
- **Entscheidungen pro Datei bei Konflikten** — der Überschreiben-Dialog ist eine Checkliste: genau ankreuzen, welche Dateien überschrieben werden, den Rest abwählen, mit Alles-Auswählen für den ganzen Stapel; Einträge, deren Ziel neuer als die Quelle ist, starten abgewählt — eine einzige geänderte Datei erzwingt nie ein Alles-oder-Nichts
- **Zwei Fenster, Multi-Tab wie in einer IDE** — beide Ordnerfenster haben eigene Tabs (lokal oder remote), sodass Sie auf mehreren Hosts gleichzeitig arbeiten, ohne Fenster zu jonglieren
- **Eingebauter MCP-Server** — bringen Sie Ihren KI-Assistenten an Ihre Server: MCP-Clients wie Claude Desktop und Cursor durchsuchen entfernte Verzeichnisse und verschieben Dateien über Ihre vorhandenen Hosts, mit Pfad-Whitelist, Löschbestätigung in zwei Phasen und vollständigem Audit-Log (siehe [docs/mcp.md](docs/mcp.md))
- **Host-Import mit einem Klick** — Wechsel von WinSCP, FileZilla, PuTTY oder der OpenSSH-Konfiguration? Ihre Hosts kommen mit: lokaler Scan erst nach Zustimmung, Vorschau mit Duplikaterkennung, ankreuzen, was importiert wird; es wandern nur Verbindungsdaten, Passwörter werden nie gelesen
- **Standardmäßig sicher** — Host-Fingerabdrücke werden beim ersten Verbindungsaufbau bestätigt (SHA256) und danach fixiert; ein geänderter Server-Schlüssel wird grundsätzlich abgelehnt, um Man-in-the-Middle-Angriffe zu verhindern; Passwörter werden verschlüsselt gespeichert; jeder vom Server gelieferte Link (Ankündigungen, Update, Kauf) durchläuft vor dem Öffnen eine strenge http(s)-only-Prüfung
- **Eingebauter Editor mit Remote-Bearbeitung und Zurückspeichern** — temporäre Kopie herunterladen, bearbeiten, speichern, automatischer Upload; die mtime-Konflikterkennung warnt, wenn sich die Datei unterdessen geändert hat
- **Ergonomie eines echten Dateimanagers** — Drag & Drop-Übertragung, Gummiband-Mehrfachauswahl, Dateivergleich beim synchronen Navigieren, Übertragungswarteschlange mit Fortschritt pro Datei und Wiederholung
- **Server-Werkzeuge inklusive** — chmod-Raster mit Live-Abfrage, serverseitige Prüfsummen, Host-Befehlskonsole mit vollständigem Sitzungsprotokoll; serverseitiges `rm -rf` zum schnellen Löschen von Verzeichnissen mit SFTP-Rekursions-Fallback
- **Durchdachte Verbindungsbehandlung** — Zeitüberschreitungen für Verbindung und Vorgänge, Wiederholung mit Verzögerung, Keep-alive; Fehler erscheinen in Statusleiste und Log-Panel statt ewig zu hängen
- **Eine Datei, keine Installation** — eine portable Datei, keine zu installierende Laufzeitumgebung: eine Windows-exe, deren Importtabelle nur System-DLLs enthält, oder ein Linux-tar.gz; dunkle/helle Designs, Oberfläche auf Englisch und Chinesisch, umschaltbar zur Laufzeit

## Der Vergleich

Wie iFreeSftp im Vergleich zu den gängigen SFTP-Clients unter Windows abschneidet (zusammengestellt aus der öffentlichen Dokumentation der Hersteller, Oktober 2026 — Korrekturen gerne als Issue):

| | iFreeSftp | WinSCP | FileZilla | MobaXterm |
|---|---|---|---|---|
| Lizenz | AGPL-3.0, kostenlos | GPL, kostenlos | GPL, kostenlos | Freemium (Home-Edition eingeschränkt, Pro kostenpflichtig) |
| Zwei Fenster, eigene Tabs auf **beiden** Seiten | ✓ | Tabs nur für Sitzungen, Fenster fest | Fenster fest, keine Tabs | Terminal-Tabs + SFTP-Browser in der Seitenleiste |
| Serverseitiges Remote→Remote direkt | △ geplant — Kopien auf demselben Host laufen derzeit über Ihren Rechner als ein gepackter Strom (tar) | überträgt Datei für Datei über Ihren PC neu | ✗ nicht unterstützt | ✗ nicht unterstützt |
| Remote-Bearbeitung mit automatischem Rück-Upload | ✓ | ✓ | △ Nachfrage beim Speichern | △ über den SFTP-Browser |
| Vergleich zweier Ordner mit synchronem Navigieren | ✓ | ✓ (synchronize) | ✗ | ✗ |
| Serverseitige Prüfsummen (SHA-256/512, SM3) | ✓ (SM3 nur über serverseitiges openssl) | ✓ | ✗ | ✗ |
| Portable Einzel-exe, keine Installation | ✓ | ✓ | △ | ✓ |
| Eingebauter MCP-Server (KI-Integration) | ✓ | ✗ nicht eingebaut | ✗ | ✗ |

## Download

Die neueste `iFreeSftp-vX.Y.Z-win-x64.zip` von der Seite [GitHub Releases](https://github.com/iFreeshine/iFreeSftp/releases) oder von [ifrees.top](https://ifrees.top) laden:

```
ifreeSftp.exe           # single exe — that's all (no runtime, no DLLs to bundle)
```

Zip an beliebiger Stelle entpacken und `ifreeSftp.exe` ausführen. Oder aus dem Quellcode bauen (unten).

> Bitte nur über die obigen Links laden; neu gepackte Kopien von Drittanbietern garantieren keine Integrität.

## Screenshots

<!-- TODO: Rust UI screenshots pending — see MIGRATION.md §7. Do not reuse the C#/WinUI 3 screenshots. -->

## Build aus dem Quellcode

Voraussetzungen: Windows und [Rust](https://rustup.rs) (Toolchain durch `rust-toolchain.toml` festgelegt).

```powershell
.\build.ps1 build      # Debug build (compiles out of the box)
.\build.ps1 test       # cargo test
.\build.ps1 run        # Build and run
.\build.ps1 release    # Release source-verification build -> release\ifreeSftp-<ver>-win64.exe (runs version checks first; NOT a release artifact - release builds come from the private repo)
.\build.ps1 clean      # Clean
```

Hinweis: Die Offline-Verifizierung der Registrierung erfordert ein privates Closed-Source-Modul und ist in diesem Repository **nicht** verfügbar; ein aus dieser Quelle kompilierter Build hat schlicht keinen Aktivierungseintrag. **Die veröffentlichte Anwendung (Windows 64-bit, Microsoft Store, Linux) wird aus dem privaten Entwicklungs-Repository gebaut und enthält stets die Registrierung** — dieser Showcase-Snapshot entspricht ihr nicht garantiert.

## Repository-Struktur

```
ifreeSftp/                     # Rust workspace (src/ + build.rs + Cargo.toml + toolchain pins)
tools/
└── check-version.ps1          # Version consistency gate (Cargo.toml <-> README badge <-> CHANGELOG)
.github/workflows/build.yml    # CI: source build + test on push/PR
docs/screenshots/              # Screenshots
build.ps1                      # Build script
MIGRATION.md                   # Update & release rules for this repository (read before changing)
```

## Funktionen

| Modul | Highlights |
|---|---|
| Hauptfenster | **Zwei Fenster + Multi-Tab**: jede Seite hat eigene Tabs (Tab-Leiste im IDE-Stil); je Tab lokale Navigation oder Remote-Verbindung; Übertragungswarteschlange, Host-Befehls-/Log-Panel |
| Verbindung | russh (ring-Backend)-Verbindungen, Authentifizierung per Passwort oder privatem Schlüssel (OpenSSH/PEM), Keep-alive |
| Host-Verwaltung | Host-Karten: hinzufügen/bearbeiten/duplizieren/löschen, Klick zum Verbinden, aktiver Host hervorgehoben |
| Sitzungsimport | Import mit einem Klick aus WinSCP (INI/Registrierung), dem Site-Manager von FileZilla, PuTTY, der OpenSSH-`~/.ssh/config` und dem eigenen Archiv von iFreeSftp; Assistent erst mit Zustimmung, mit Vorschau und Duplikaterkennung; Passwörter und Login-Befehle werden nie importiert — nur Verbindungsdaten |
| Verbindungssicherheit | Bestätigung des Host-Fingerabdrucks (SHA256) bei der ersten Verbindung, danach gemerkt; geänderter Server-Schlüssel wird grundsätzlich abgelehnt (MITM-Schutz) |
| Zeitlimits & Wiederholungen | Verbindungs-Zeitlimit, Zeitlimit pro Vorgang (Fehler in Statusleiste und Log-Panel sichtbar), maximale Wiederholungen, Wiederholungsverzögerung, Keep-alive-Intervall |
| Übertragung | Drag & Drop und Kontextmenü; Verzeichnisübertragungen werden ab dem Schwellenwert als ein tar-Strom gepackt (Fallback pro Datei); fortsetzbare Übertragungen; Warteschlange mit Tabs für wartend/fehlgeschlagen und vollständigem Neustart; Schutz vor Verzeichnisschleifen und 128 Ebenen Tiefe |
| Prüfung nach der Übertragung | Optionales Hashing auf beiden Seiten (SHA-256/512/SM3): immer lokal berechnet, plus serverseitige Befehle über den exec-Kanal, wenn verfügbar; abweichende Dateien werden als fehlgeschlagen markiert; übersprungen, wenn eine Seite keinen Hash liefern kann (siehe Funktionsmatrix) |
| Einstellungen | Kategorien (Erscheinungsbild/Verbindung/Editor/Übertragung/Registrierung), Live-Anwendung, gespeichert als JSON unter `%LOCALAPPDATA%\iFreeSftp\` |
| Unterstützer-Badge | Aktivierung per Registrierungscode in der Version von ifrees.top (offline ECDsa-P-256-Verifizierung), goldene „Supporter“-Badge, entfernte Ankündigungen (die Aktivierung ist in einem Build aus diesem Quellcode nicht enthalten); die Registrierung ändert nie Funktionen |
| Lokalisierung | Deutsch/English/简体中文/繁體中文/Русский/Español/日本語/한국어/Français/Português (Brasil) zur Laufzeit umschaltbar, zusätzlich Community-Sprachpakete über `locales\*.toml` neben der exe; alle Texte übersetzt |
| Designs | Dunkel / hell |
| Dateibearbeitung | Eingebauter Editor: inhaltsbasiertes „Bearbeiten“-Menü (Erkennung der ersten 8 KB, keine Erweiterungslisten), Zeilennummern, Suche, Undo; externer Editor unterstützt |
| Remote-Bearbeitung | Temporäre Kopie herunterladen + automatischer Upload beim Speichern; mtime-Konflikterkennung mit Bestätigungsdialog; temporäre Bereinigung pro Host |
| Kontextmenüs | Volles lokales Menü (auf die andere Seite übertragen, bearbeiten, umbenennen, löschen, neuer Ordner/Datei, aktualisieren); das Remote-Menü ergänzt ein chmod-Raster mit Live-Abfrage und SHA-256/SHA-512/SM3-Prüfsummen |
| Dateivergleich | Nur bei aktiviertem synchronem Navigieren; richtet beide Listen nach Namen aus und hebt Einträge hervor, die nur auf einer Seite existieren (Vorsicht) bzw. in Größe/mtime abweichen (Kritisch) |
| Gummiband-Auswahl | Mehrere Einträge in beiden Listen per Rahmen ziehen, mit Strg ergänzen |
| MCP-Server | Eingebauter MCP-Server (Model Context Protocol) in Release-Builds: 18 Werkzeuge für Sitzungen, Navigation, Übertragung und Löschung; Pfad-Whitelist (`allow_roots`), Ratenlimits, Löschung in zwei Phasen mit Bestätigungs-Token, Audit-Log — siehe [docs/mcp.md](docs/mcp.md) |

## Architektur

Desktop-Anwendung ohne Server-Backend; ein einzelnes Workspace-Crate:

- **UI**: egui 0.37 / eframe — `src/ui/` (Fensterbereiche, Dialoge, Host-Panel, Einstellungen, Editor-Fenster, Import-Assistent)
- **SSH/SFTP**: russh 0.65 (ring-Backend) + russh-sftp 3.0; ein dedizierter Worker-Thread betreibt eine Current-Thread-tokio-Runtime, der UI-Thread tauscht Befehle/Ereignisse über Kanäle aus und blockiert nie den Frame
- **Übertragung**: Warteschlangen-Worker mit tar-beschleunigtem Verzeichnismodus, Fortsetzung, Prüfung nach der Übertragung, Verzeichnisdurchlauf mit explizitem Stack und Schleifen-/Tiefen-Schutz
- **Registrierung**: die Offline-Verifizierung per ECDsa P-256 liegt in einem Closed-Source-Modul, das nicht Teil dieses Repositorys ist (siehe Funktionshinweis oben)
- **Laufzeit**: Rust `x86_64-pc-windows-gnu`, selbstständige CRT-Verknüpfung — die Importtabelle enthält nur Windows-System-DLLs

## Funktionsmatrix (öffentliche Formulierung)

Wo sich das Verhalten von der C#-Edition oder naiven Erwartungen unterscheidet, gilt diese Tabelle:

| Fähigkeit | Status | Hinweise |
|---|---|---|
| mtime-Erhalt pro Datei | **Unterstützt** | Uploads setzen die entfernte mtime (SFTP SETSTAT); Downloads stellen die lokale mtime wieder her; tar-Übertragungen führen mtime nativ mit; Schalter in den Übertragungs-Einstellungen („mtime nach der Übertragung beibehalten“) |
| mtime-Erhalt bei tar-Übertragungen | Unterstützt | tar-Archive führen mtime/Berechtigungen nativ mit, in beide Richtungen |
| Konfliktentscheidungen bei Übertragungen | Pro Element | Der Überschreiben-Dialog ist eine Checkliste pro Datei — ankreuzen zum Überschreiben, abwählen zum Überspringen, Alles-Auswählen für den Stapel; Einträge mit neuerem Ziel starten abgewählt; Abbrechen verwirft den ganzen ausstehenden Stapel |
| Struktur der Prüfung nach der Übertragung | Beidseitig | Die lokale Seite wird immer berechnet (M-11, inklusive SM3); die Server-Seite hängt vom exec-Kanal ab — kann eine Seite keinen Hash liefern, wird die Prüfung für diese Datei übersprungen |
| SM3 | **Lokal unterstützt** | Mitgelieferte Streaming-Implementierung von GB/T 32905-2016 (`src/sm3.rs`, keine neuen Abhängigkeiten, an die Testvektoren aus Anhang A des Standards gebunden); serverseitiges SM3 funktioniert über `openssl dgst -sm3`, wenn verfügbar |
| Serverseitiges Hashing auf Windows-Servern | Nicht unterstützt | Keine POSIX-Shell; das Prüfsummen-Menü ist deaktiviert |
| `.ppk`-Private-Keys | Nicht unterstützt | russh liest nur OpenSSH-/PEM-Schlüssel |
| Beschädigte hosts.json | Backup mit Zeitstempel | Das unlesbare Archiv wird unverändert nach `hosts.json.corrupt-{timestamp}.bak` kopiert, ein roter Hinweis im Host-Panel zeigt, wohin die Daten gingen, und der lesbare Rest lädt trotzdem |

## Registrierung / Unterstützer-Badge

Einstellungen → Registrierung (Release-Builds): offline verifizierter Registrierungscode, goldene „Supporter“-Badge, entfernte Ankündigungen. **Die Registrierung ändert nie Funktionen** — die Badge ist reine Auszeichnung. Die Verifizierung läuft vollständig offline (ECDsa P-256). Ein Build aus diesem Repository hat keinen Aktivierungseintrag.

## Sponsoring

Wenn iFreeSftp Ihnen Zeit spart, hält eine kleine Unterstützung die Entwicklung am Laufen — und bringt eine goldene **Supporter**-Badge in der App mit:

- International: [Ko-fi Commissions](https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115) — Registrierungscode direkt bestellen
- Festlandchina: [爱发电 · Artikel für Registrierungscode](https://afdian.com/item/3a69f926c4ac11f1878052540025c377) (WeChat / Alipay; vollständige Details evtl. nur nach Anmeldung)

Nach dem Sponsoring stellen Sie auf Ko-fi Commissions oder 爱发电 eine Anfrage mit dem Namen, der auf der Badge stehen soll; der Autor sendet einen signierten Registrierungscode zurück (siehe Einstellungen → Registrierung).

## Lizenz

[GNU AGPL-3.0](LICENSE) — Copyright © 2026 [ifrees.top](https://ifrees.top)

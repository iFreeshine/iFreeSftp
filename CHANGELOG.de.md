# Änderungsprotokoll

English | [简体中文](CHANGELOG.zh-CN.md) | [繁體中文](CHANGELOG.zh-TW.md) | [Русский](CHANGELOG.ru.md) | [Español](CHANGELOG.es.md) | [日本語](CHANGELOG.ja.md) | Deutsch | [한국어](CHANGELOG.ko.md) | [Français](CHANGELOG.fr.md) | [Português (Brasil)](CHANGELOG.pt-BR.md)

## [0.9.6] - 2026-12-28

### Neu

- Bevorzugte post-quantische Schlüsselvereinbarung: `mlkem768x25519-sha256` an erster Stelle der Aushandlungsreihenfolge
- Windows-Executable-Metadaten ergänzt; `asInvoker`-Manifest verbessert; bestehendes App-Icon erhalten

### Geändert

- Abhängigkeits-Upgrades
- UI-Verbesserungen

## [0.9.5] - 2026-12-21

### Neu

- Syntaxhervorhebung im integrierten Editor (syntect + two-face, über 100 Sprachen; dunkle Nord- / helle InspiredGitHub-Palette; Dateien über 1 MiB oder 20.000 Zeilen fallen auf reinen Text zurück)

### Behoben

- UI-Anpassungen

## [0.9.4] - 2026-12-07

### Geändert

- Abhängigkeits-Upgrades: egui 0.38, russh 0.66.1 (mit zwei Sicherheitsfixes), russh-sftp 4.0, wgpu 30.0.2; Rust-Toolchain 1.100.1

### Behoben

- UI-Meldungen sind jetzt über das Sprachwörterbuch in allen sechs Sprachen vollständig abgedeckt
- Das Schließen des letzten Tabs im linken Bereich verhält sich nun wie im rechten (Rückkehr zur Leitseite für den Leerzustand)

## [0.9.3] - 2026-12-02

### Neu

- Vier weitere UI-Sprachen: Traditional Chinese, Русский, Español, 日本語; die App folgt beim ersten Start der Systemsprache
- Externe Community-Sprachpakete (`locales\*.toml` neben der EXE) können eine Sprache ergänzen oder eingebaute Übersetzungen feinjustieren
- Bestätigungsabfrage vor dem Löschen eines Hosts
- Ein Dialog erscheint nun, wenn der Start des externen Editors fehlschlägt

### Geändert

- UI-Verfeinerungen

### Behoben

- UI-Elemente bleiben nach dem Sprachwechsel in der ausgewählten Sprache
- Kontextmenüs von Textfeldern im Host-Bereich und auf den Einstellungsseiten funktionierten nicht

## [0.9.2] - 2026-11-24

### Neu

- Integrierter MCP-Server (`ifreesftp mcp`, stdio): MCP-Clients können über vorhandene Hosts entfernte Verzeichnisse durchsuchen und Dateien übertragen; pfadbasierte Tools sind durch die `mcp_daemon.json`-Allowlist abgesichert (eine leere Liste weist standardmäßig alles ab), Löschungen werden zweiphasig bestätigt und Schreibvorgänge verwenden eine optimistische Sperre — siehe [docs/mcp.md](docs/mcp.md)
- Neue Kategorie „MCP“ in den Einstellungen: Übersicht, Zugriff auf die Konfigurationsdatei und Dokumentationslink
- Diverse Verfeinerungen der Einstellungslogik

### Geändert

- Feinschliff am hellen/dunklen Design

### Behoben

- UI-Korrekturen

## [0.9.1] - 2026-11-18

### Neu

- Ziehen von Dateien aus dem Explorer in einen entfernten Bereich lädt sofort hoch; Shift+Drop legt den Stapel nur zur Durchsicht ab, das Einreihen erfolgt manuell
- Zwei weitere Rahmenauswahl-Modi: Shift+Ziehen ab einer Zeile und Rahmenauswahl per Ziehen mit der rechten Maustaste

### Geändert

- Die Verbindung zu einem Host öffnet nun direkt einen Tab, ohne die anfängliche Leerzustandsabdeckung
- Kleiner UI-Feinschliff

### Behoben

- Kleinere UI-Korrekturen

## [0.9.0] - 2026-11-07

Erstveröffentlichung der nativen Rust-Edition: eine Neuschreibung des C#/WinUI-3-Clients als einzelne EXE ohne gebündelte Laufzeitumgebung (eframe 0.37 / egui, russh 0.65).

### Neu
- Hauptfenster mit zwei Bereichen und mehreren Tabs: unabhängige Tabs auf beiden Seiten (lokal oder entfernt), Host-Kartenbereich, Sitzungen pro Tab.
- Echte SSH/SFTP-Verbindungen (russh, ring-Backend): Passwort- und Private-Key-Authentifizierung (OpenSSH/PEM), Keep-Alive, Verbindungs-/Vorgangs-Timeouts, Wiederholungen mit Verzögerung.
- Verbindungssicherheit: Bestätigung des Host-Fingerabdrucks bei der ersten Verbindung (SHA256) mit gespeicherten Abdrücken, stiller Fail-closed-Schalter für Übertragungs- und Exec-Verbindungen, kategorische Ablehnung geänderter Server-Schlüssel.
- Übertragungswarteschlange: Drag & Drop und Kontextmenü-Übertragungen, Fortschritt pro Datei, Warte-/Fehler-Tabs, erneutes Ausführen des gesamten Stapels; tar-beschleunigte Verzeichnisübertragungen oberhalb eines Schwellenwerts für die Dateianzahl (serverseitiges Packen, ein einziger Stream) mit Rückfall auf einzelne Dateien; fortsetzbare Übertragungen ab Byte-Offsets.
- Überprüfung nach der Übertragung (standardmäßig aus): serverseitiges Hashing über den Exec-Kanal (SHA-256/512; SM3 über serverseitiges openssl), abweichende Dateien werden als fehlgeschlagen markiert.
- Server-Werkzeuge: chmod-Raster mit Live-Abfrage, SHA-256/SHA-512/SM3-Prüfsummendialog, Host-Befehlskonsole mit vollständigem Sitzungsprotokoll, serverseitiges Löschen von Verzeichnissen per `rm -rf` mit Rückfall auf SFTP-Rekursion.
- Integrierter Editor mit Remote-Bearbeitung und Rückspeichern: Download einer temporären Kopie, mtime-Konflikterkennung, Bereinigung temporärer Dateien pro Host; Unterstützung externer Editoren.
- Sitzungs-Importassistent: Scannen von WinSCP (INI/Registrierung), FileZilla Site Manager, PuTTY, OpenSSH `~/.ssh/config` und iFreeSftp-Archiven erst nach Einwilligung; duplikaterkennende Vorschau; Passwörter und Befehle nach dem Login werden nie importiert.
- Dateivergleich beim synchronen Browsing, Mehrfachauswahl per Rahmen, helle/dunkle Designs, Umschalten zwischen Chinesisch und Englisch zur Laufzeit.
- Registrierung (nur Release-Builds): Offline-Verifizierung von Registrierungscodes per ECDsa P-256, Unterstützer-Abzeichen, entfernte Ankündigungen; Builds, die aus diesem Repository kompiliert wurden, haben keinen Aktivierungseintrag.
- Sicherheitshärtung: Erkennung von Verzeichnisschleifen und 128-stufige Tiefenbegrenzung bei lokalen Durchläufen, Timeout der Fingerabdruckbestätigung, wartende Warteschlange ohne Busy-Loop.

### Hinweise
- Beabsichtigte Unterschiede zur C#-Edition sind in der Fähigkeiten-Matrix des README beschrieben (mtime-Erhalt pro Datei, Konfliktentscheidungen auf Stapelebene, kein lokaler Überprüfungs-Rückfall, SM3 nur serverseitig).
- Serverseitige direkte Übertragung remote→remote (ein einzelnes serverseitiges `cp`) ist geplant, aber noch nicht ausgeliefert; Kopien auf demselben Host laufen derzeit über den lokalen Rechner.

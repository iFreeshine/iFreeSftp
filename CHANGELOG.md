# Changelog

English | [简体中文](CHANGELOG.zh-CN.md) | [繁體中文](CHANGELOG.zh-TW.md) | [Русский](CHANGELOG.ru.md) | [Español](CHANGELOG.es.md) | [日本語](CHANGELOG.ja.md) | [Deutsch](CHANGELOG.de.md) | [한국어](CHANGELOG.ko.md) | [Français](CHANGELOG.fr.md) | [Português (Brasil)](CHANGELOG.pt-BR.md)

## [0.9.6] - 2026-12-28

### Added

- Post-quantum key exchange preference: `mlkem768x25519-sha256` placed first in the negotiation order
- Windows executable metadata completed; improved `asInvoker` manifest; existing application icon retained

### Changed

- Dependency upgrades
- UI improvements

## [0.9.5] - 2026-12-21

### Added

- Built-in editor syntax highlighting (syntect + two-face, 100+ languages; dark Nord / light InspiredGitHub palettes; files over 1 MiB or 20,000 lines fall back to plain text)

### Fixed

- UI adjustments

## [0.9.4] - 2026-12-07

### Changed

- Dependency upgrades: egui 0.38, russh 0.66.1 (with two security fixes), russh-sftp 4.0, wgpu 30.0.2; Rust toolchain 1.100.1

### Fixed

- UI messages are now fully covered by the language dictionary across all ten languages
- Closing the last tab on the left pane now behaves like the right pane (returns to the empty-state guide)

## [0.9.3] - 2026-12-02

### Added

- Four more UI languages: Traditional Chinese, Русский, Español, 日本語; the app follows the system language on first launch
- External community language packs (`locales\*.toml` next to the exe) can add a language or fine-tune built-in translations
- Confirmation prompt before deleting a host
- A dialog now appears when launching the external editor fails

### Changed

- UI refinements

### Fixed

- UI elements stay in the selected language after switching
- Text-box context menus not working in the host panel and settings pages

## [0.9.2] - 2026-11-24

### Added

- Built-in MCP server (`ifreesftp mcp`, stdio): MCP clients can browse remote directories and transfer files via existing hosts; path-based tools are guarded by the `mcp_daemon.json` allow-list (blank list rejects everything by default), deletes are two-phase confirmed and writes use an optimistic lock — see [docs/mcp.md](docs/mcp.md)
- New "MCP" category in Settings: overview, configuration file access, and docs link
- Various settings logic refinements

### Changed

- Dark/light theme polish

### Fixed

- UI fixes

## [0.9.1] - 2026-11-18

### Added

- Dragging files from Explorer into a remote pane uploads immediately; Shift+drop only stages the batch for review, queue it manually
- Two more rubber-band modes: Shift+drag from a row, and right-button drag banding

### Changed

- Connecting to a host is now tab-first, without the initial empty-state cover
- Minor UI polish

### Fixed

- Minor UI fixes

## [0.9.0] - 2026-11-07

First release of the native Rust edition: a single-exe, zero-bundled-runtime rewrite of the C#/WinUI 3 client (eframe 0.37 / egui, russh 0.65).

### Added
- Dual-pane, multi-tab main window: independent tabs on both sides (local or remote), host card panel, per-tab sessions.
- Real SSH/SFTP connections (russh, ring backend): password and private-key auth (OpenSSH/PEM), keep-alive, connect/operation timeouts, retries with delay.
- Connection security: first-connect host fingerprint confirmation (SHA256) with pinned archives, silent fail-closed gate for transfer and exec connections, outright rejection of changed server keys.
- Transfer queue: drag & drop and context-menu transfers, per-file progress, waiting/failed tabs, batch re-run; tar-accelerated directory transfers above a file-count threshold (server-side packing, single stream) with per-file fallback; resumable transfers from byte offsets.
- Post-transfer verification (off by default): server-side hashing over the exec channel (SHA-256/512; SM3 via server-side openssl), mismatched files flagged failed.
- Server tooling: chmod grid with live fetch, SHA-256/SHA-512/SM3 checksum dialog, host command console with full session log, server-side `rm -rf` directory deletion with SFTP recursion fallback.
- Built-in editor with remote edit & save-back: temp-copy download, mtime conflict detection, per-host temp cleanup; external editor support.
- Session import wizard: consent-first scan of WinSCP (INI/registry), FileZilla Site Manager, PuTTY, OpenSSH `~/.ssh/config` and iFreeSftp archives; duplicate-aware preview; passwords and post-login commands never imported.
- Sync-browse file comparison, rubber-band multi-select, dark/light themes, Chinese/English runtime switching.
- Registration (release builds only): offline ECDsa P-256 registration-code verification, supporter badge, remote announcements; builds compiled from this repository have no activation entry.
- Safety hardening: directory loop detection and 128-level depth limit in local walks, fingerprint confirmation timeout, idle queue with no busy loop.

### Notes
- See the README capability matrix for deliberate differences from the C# edition (per-file mtime preservation, batch-level conflict decisions, no local verification fallback, SM3 server-side only).
- Server-side direct remote→remote transfer (a single server-side `cp`) is planned, not yet shipped; same-host copies currently relay through the local machine.

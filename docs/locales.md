# Language packs (community translation guide)

English | [简体中文](locales.zh-CN.md)

iFreeSftp ships with six built-in UI languages: 简体中文, 繁體中文, English, 日本語, Русский, Español. Beyond those, you can drop translation files (`.toml`) into a `locales` folder **next to the exe** and add any language without waiting for a new release.

## Quick start

1. Create a folder named `locales` next to `ifreeSftp.exe`;
2. Create `xx-XX.toml` inside it (e.g. `de-DE.toml` — the file name is the language code);
3. Fill in translations using the format below, saved as UTF-8;
4. Start iFreeSftp → Settings → Appearance → Language. Your language appears in the dropdown.

## File format

```toml
# de-DE.toml — community language pack example
name = "Deutsch"        # Label shown in the language dropdown (use the language's own name); optional, defaults to the file name
code = "de-DE"          # Language code; optional, defaults to the file name

# Translation entries: the left side is the exact Simplified Chinese string shown in the UI, the right side is your translation.
"设置" = "Einstellungen"
"连接" = "Verbinden"
"上传" = "Hochladen"
"下载" = "Herunterladen"
"重命名失败：{0}（{1}）" = "Umbenennen fehlgeschlagen: {0} ({1})"
```

Rules:

- The **key** is the exact Simplified Chinese source string from the UI, character for character (including punctuation and spaces). A missing key is not an error; that entry falls back to English;
- `{0}`, `{1}`, … are placeholders replaced at runtime — keep them (their position may follow your language's grammar);
- `\n` is a line break, usable as-is;
- Lines starting with `#` are comments; malformed lines are ignored without affecting other entries.

## Precedence

External packs take **priority over** built-in translations: an entry present in the pack wins; otherwise the lookup falls back — built-in table → English → Chinese. Packs can therefore be partial: translate the common parts first and the rest of the UI stays English.

A file named after a built-in language (e.g. `ja-JP.toml`) revises the built-in Japanese translation entry by entry.

## Share your translation

Finished a language pack? Post it to [GitHub Issues](https://github.com/iFreeshine/iFreeSftp/issues) or open a PR. Good packs are bundled as built-in languages in future releases so every user gets them out of the box.

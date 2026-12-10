# Velt updater demo – feed

Signed update feed for <https://github.com/velt-rs/updater-demo>, built with `velt release`.

- `manifest.json` + `manifest.json.sig` – version 1.1.0, Windows installer in `installers/`
- `tests/tampered/` – manifest changed after signing (must be rejected)
- `tests/bad-hash/` – correctly signed manifest, installer bytes changed (must be rejected)

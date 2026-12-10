# Velt updater demo

A **test feed** for the app updater of [Velt](https://github.com/velt-rs/velt) — nothing to
install for real use.

- `main` branch: `app/`, a tiny Velt app with the `updater` feature and an update banner
  (running version, *Update* button, download progress, *Restart*).
- `gh-pages` branch: the signed update feed, served by GitHub Pages at
  <https://velt-rs.github.io/updater-demo/manifest.json> — `manifest.json` + `manifest.json.sig`
  (Ed25519), `installers/` (Windows Inno Setup installer), `files/` and `patches/` (macOS deltas),
  built with `velt release`. Sub-directories with broken feeds (`tests/…`) check that the app
  rejects a tampered manifest and an installer with the wrong hash.

The signing key is a throwaway demo key and is not in this repository.

## Build

```sh
cd app
velt bundle --id rs.velt.updater-demo --name "Velt Updater Demo" --version 1.0.0 \
  --update-url https://velt-rs.github.io/updater-demo/manifest.json \
  --update-key meh/A+n65OWs11iFq8S25f+zCtXnsae4j3TGsXKbu7A=
```

`Cargo.toml` patches all velt crates to the branch under test (`[patch.crates-io]`).
`DEMO_BALLAST_MB` (default 40) adds incompressible bytes so the download is slow enough to watch;
`DEMO_AUTO_DOWNLOAD=1` makes the app download updates without asking.

## Publish a release

```sh
velt release --windows-installer "dist/Velt-Updater-Demo-1.1.0-windows-x64-setup.exe" \
  --version 1.1.0 --id rs.velt.updater-demo --key keys/velt-signing.key --notes "…" --out feed
# or add the installer to a release built on the Mac:
velt release --add-to feed --windows-installer "dist/…-1.1.0-windows-x64-setup.exe" --key keys/velt-signing.key
```

Then commit `feed/` to the `gh-pages` branch.

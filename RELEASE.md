# Release Process (Panels - BFMC Edition)

## Automatic (recommended)

1. **Bump the version** in `Cargo.toml` (`workspace.package.version`) on the `bosch` branch (or run one of the `Bump * version` workflows on `bosch`).
2. Push to `bosch` — the `Release BFMC Edition` workflow creates a `bfmc-vX.Y.Z` tag automatically.
3. The workflow builds Linux, Windows, and Android (standard + switch) installers, generates checksums and updater manifests, and publishes a GitHub Release.

## What gets released

| Asset | Platform |
|---|---|
| `*.AppImage` + `.sig` | Linux Panels BFMC Edition |
| `*.deb` / `*.rpm` | Linux package bundles |
| `*.msi` / `*.exe` + `.sig` | Windows Panels BFMC Edition |
| `Panels-BFMC-Edition-Android-ARM64-bfmc-v*.apk` | Android (standard) |
| `Panels-BFMC-Switch-Android-ARM64-bfmc-v*.apk` | Android (Nintendo Switch) |
| `SHA256SUMS` | Checksums for all assets |
| `updates.json`, `android-updates*.json` | Updater manifests (committed back to `bosch`) |

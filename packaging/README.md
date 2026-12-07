# Packaging

| What | Where | How |
| --- | --- | --- |
| Release zip + SHA256 | `.github/workflows/release.yml` | Push a `vX.Y.Z` tag. CI tests, builds, zips both executables with README/LICENSE, writes `.zip.sha256`, and opens a **draft** GitHub Release. |
| Code signing | `packaging/sign.ps1` | Optional. Add repository secrets `SIGN_CERT_PFX_BASE64` (base64 of your `.pfx`) and `SIGN_CERT_PASSWORD`; the release job then signs and verifies both `.exe` files. Without the secrets the step is skipped. Locally: `./packaging/sign.ps1 -Files ... -PfxPath me.pfx -Password (Read-Host -AsSecureString)`. |
| winget | `packaging/winget/` | Replace `<VERSION>` / `<SHA256>`, copy into `manifests/t/toruu7/Miri/<version>/` of a `microsoft/winget-pkgs` fork, run `winget validate`, open a PR. |
| Scoop | `packaging/scoop/miri.json` | Put in a bucket repo. `checkver`/`autoupdate` pick up new releases and their `.sha256` automatically. |

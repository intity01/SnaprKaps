# Releasing SnaprKaps

How a version becomes an installer, a single exe and a Microsoft Store package. Version
numbers are explained in [VERSIONING.md](VERSIONING.md). What has to happen once, before the first
public release, is [at the end](#before-the-first-public-release).

## What gets built

| File | For | Signed by |
| --- | --- | --- |
| `SnaprKaps-Setup.exe` | Everyone. Installs for one Windows account, no administrator rights. | Nobody yet |
| `SnaprKaps.exe` | People who want one file and no installation. | Nobody yet |
| `SnaprKaps.msix` | Upload to Partner Center only. Windows will not install it unsigned. | The Store |

Neither version looks for updates. The Store updates its own; other people download the next
installer, which replaces the old version and keeps the settings.

## On GitHub

1. Bump the version on `main` as in [VERSIONING.md](VERSIONING.md), commit, and wait for CI.
2. Push the tag `v<version>`. `.github/workflows/release.yml` starts only then. It stops if the tag
   is not the version in `Cargo.toml`, if `CHANGELOG.md` says nothing about it, or if a test fails.
3. Open the **draft** release it made. Download `SnaprKaps-Setup.exe`, compare its SHA-256, install
   it and take a capture. Then press **Publish release**.
4. For the Store, take `SnaprKaps-msix` from the workflow run's artifacts. It is there once the
   repository variables `SNAPRKAPS_STORE_NAME`, `SNAPRKAPS_STORE_PUBLISHER` and
   `SNAPRKAPS_STORE_PUBLISHER_NAME` are set (Partner Center → Product identity; they are not secrets).

A published file is never replaced. To fix a release, make a new patch version.

## On this computer

Needs Python 3, [Inno Setup 6](https://jrsoftware.org/isinfo.php) and the Windows SDK.

```powershell
cargo build --release --locked -p snaprkaps-app
python tools/package.py all
python tasks/check_package.py
```

The files are in `target/package/`. Commit first: a build with uncommitted changes is refused.
Without the three `SNAPRKAPS_STORE_*` environment variables the MSIX gets a test identity, which
Partner Center does not accept.

To try the Store version, turn on Windows **Developer Mode**, quit any running SnaprKaps, and
register the unpacked package that `package.py` leaves next to the MSIX:

```powershell
Add-AppxPackage -Register target\package\msix-layout\AppxManifest.xml
```

Remove it again with:

```powershell
Get-AppxPackage SnaprKaps.Test | Remove-AppxPackage
```

## Where things are

- `installer/SnaprKaps.iss`: the installer (Inno Setup). `running-copy.pas` closes a running
  SnaprKaps, and asks first when an editor or a recording is open.
- `msix/AppxManifest.xml`: the Store package. `msix/Assets/` comes from `msix/build_assets.py`.
- `tools/third_party.py`: the licence texts shipped with both.
- `tasks/check_package.py`: checks both files without installing them.

## Before the first public release

In this order. Most steps need the owner's accounts.

1. Read `site/index.html`, `site/privacy.html` and `site/signing.html`. The owner did this on 2026-12-22.
2. Rename the GitHub repository to `SnaprKaps`. The app, the site and the installer already link to
   that name. Do it before Pages is on: a Pages address does not redirect after a rename.
3. Make the repository public.
4. Turn on private vulnerability reporting. `SECURITY.md` sends people there.
5. Set Pages to deploy from **GitHub Actions**, run the **Website** workflow, and check that
   https://intity01.github.io/SnaprKaps/privacy.html opens. The Store needs that address.
6. Reserve the name in Partner Center and set the three `SNAPRKAPS_STORE_*` repository variables
   (as variables, not secrets).
7. Try the Store version with Developer Mode, as above: a capture, hiding the yellow border, the
   microphone, starting with Windows, and the settings file in the place that About shows.
8. Release 1.0.0 (`python tools/version.py bump major`). The first number of a Store package cannot
   be 0. Add download links to the README, and the Store link to `site/site.js`.
9. Submit to the Store with the text in [store-listing.md](store-listing.md).
   `python tasks/check_listing.py` checks its lengths.

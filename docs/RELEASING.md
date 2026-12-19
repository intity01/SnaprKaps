# Releasing SnaprKaps

How a version becomes an installer, a single exe and a Microsoft Store package. The steps only the
owner can do are in [tasks/SNAPR-006.checklist.md](../tasks/SNAPR-006.checklist.md) (Thai). Version
numbers are explained in [VERSIONING.md](VERSIONING.md).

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

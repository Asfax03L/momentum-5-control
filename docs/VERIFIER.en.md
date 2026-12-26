# Verify a release file

[Français](VERIFIER.md)

Each GitHub release provides a **SHA-256 checksum** in `<file>.sha256`, in `sha256sum` format. Compare it against the downloaded file. A **GitHub-signed build provenance attestation** (Sigstore) ties the artifact to this repository's `release.yml` workflow and the tagged revision on GitHub-hosted runners.

The release also provides a **software bill of materials** (CycloneDX 1.5 SBOM, `…-sbom-cyclonedx.tar.gz`). It contains a file for each Rust workspace package, with library names, versions and licenses for Windows and Linux.

Executables are distributed without a developer code-signing certificate. Checksums and attestations can verify the downloads, and Windows SmartScreen may still prompt for confirmation.

## Checksum

In these commands, replace `vX.Y.Z` with the version you downloaded. On Linux, in the download directory:

```bash
sha256sum -c openheadset-control-vX.Y.Z-linux-x86_64.tar.gz.sha256
```

On Windows, compare the two values in PowerShell:

```powershell
Get-FileHash openheadset-control-vX.Y.Z-windows-x86_64.zip -Algorithm SHA256
```
```powershell
Get-Content openheadset-control-vX.Y.Z-windows-x86_64.zip.sha256
```

## Provenance

Use the GitHub CLI `gh` with a connection to GitHub:

```bash
gh attestation verify openheadset-control-vX.Y.Z-linux-x86_64.tar.gz --repo Asfax03L/momentum-5-control
```

The response identifies the repository, workflow and revision that produced the file. Verification rejects a modified file or an artifact built elsewhere. Attestations are available from v0.11.0 onward.

## Dependency inventory

```bash
tar -xzf openheadset-control-vX.Y.Z-sbom-cyclonedx.tar.gz
```

Read the `*.cdx.json` documents with a CycloneDX tool, for example to look up a library affected by a security advisory. CI checks known vulnerabilities through `cargo deny` and the RustSec database.

## Reproducibility study, 23 October 2026

`ctl` was built twice in release mode in different directories on the same desktop PC, using a Fedora 44 container, Rust 1.99.0 from `rust-toolchain.toml`, and the locked `Cargo.lock`.

| Test | Result |
|---|---|
| Two directories with default options | Identical SHA-256 digests. No path to the build directory in the binary. |
| Same test with `--remap-path-prefix` | Identical binaries to each other but different from the previous result. The option is unnecessary for this test. |

Release-wide reproducibility still requires checking another machine with another home directory and Rust installation, the CI runner, Windows `momentum-winui.exe` and `ctl.exe` including PE headers and resources, and the KDE client, whose C++ build uses the system Qt via cxx-qt. ZIP, TAR, DEB, RPM and Flatpak archives include timestamps. Reproducibility would require controlling `SOURCE_DATE_EPOCH` and the order of files.

The provenance attestation records the origin of the current releases. Use the checksum to verify the downloaded bytes.

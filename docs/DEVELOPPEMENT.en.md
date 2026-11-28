# Developer guide

[Français](DEVELOPPEMENT.md)

Start with the [contribution rules](../CONTRIBUTING.md) and the [versioning policy](VERSIONS.en.md). Running with `--demo` uses a simulated headset. The repository uses French for commits, pull requests, code comments and source UI strings. User-facing translations and documentation are welcome in English.

| Task | Start here |
|---|---|
| Build or run locally | [README](../README.md#build-from-source), [installation](INSTALLATION.en.md) and [Linux setup](LINUX.en.md) |
| Understand the service and clients | [Architecture and IPC](ARCHITECTURE.en.md), [desktop interfaces](INTERFACES.en.md), [stable D-Bus contract](VERSIONS.en.md) |
| Work on protocol decoding | [MOMENTUM 5 evidence (French)](MOMENTUM5.md), [compatibility](COMPATIBILITE.en.md), [service security](SECURITE.en.md) |
| Run checks and review release files | [Contribution checks](../CONTRIBUTING.md), [CPU and memory thresholds](RESSOURCES.en.md), [SHA-256, SBOM and provenance](VERIFIER.en.md), [release workflow](../.github/workflows/release.yml) |
| Update documentation | The English root files have no suffix. In `docs/`, use `.en.md` beside the original French document. Link in both directions. Keep command lines and API literals unchanged. |

For a first contribution, start with a change you can verify in demo mode or a documentation correction. Link the test evidence in the PR. Report hardware and screen reader checks as pending when they require the maintainer.

The [roadmap](ROADMAP.en.md) tracks work and evidence. The [catalog notes](SOUMISSIONS.en.md) record distribution channels under consideration.

## Glossary

| Term | Meaning in this repository |
|---|---|
| GAIA | Qualcomm protocol carried over a Bluetooth connection. The core encodes and decodes GAIA messages. |
| RFCOMM | Bluetooth Classic serial transport for the GAIA byte stream. |
| SDP | Bluetooth Service Discovery Protocol. Used to identify available services. |
| D-Bus | Linux IPC used by the desktop clients to talk to the service. |
| IPC | Interprocess communication. On Windows the service uses a named pipe for its client processes. |
| Readback | A read after a write to determine the value the headset reports. An audio effect requires separate evidence. |

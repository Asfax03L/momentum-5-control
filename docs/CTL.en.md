# Command line

[Français](CTL.md)

`ctl` controls the headset through the service. `probe` performs read-only diagnostics.

## `ctl`

On Linux, `ctl` uses the service when available and can connect directly through BlueZ otherwise. See the [Linux reference](LINUX.en.md).

```bash
cargo run --release --bin ctl -- etat
```
```bash
cargo run --release --bin ctl -- mode adaptatif
```
```bash
cargo run --release --bin ctl -- niveau 50
```
```bash
cargo run --release --bin ctl -- bande 8 -2.5
```

Subcommands include `etat [--json]`, `scenes`, `scene <nom>`, `mode arret|adaptatif|personnalise`, `niveau <0-100>` (0 = maximum ANC, 50 = neutral, 100 = maximum transparency), `anti-vent on|off`, `spatial on|off`, `eq`, `bande <1-8> <dB>`, `plat`, `basses on|off`, `nom [nouveau]`, `connexions`, `connecter <n>`, and `deconnecter <n>`.

Additional settings are `suivi-tete on|off` (requires spatial audio), `multipoint on|off`, `volume-invites <0-100>`, `voix on|off` (Speech Clarity), `profil on|off` (saved sound personalization profile), `tactile on|off`, `protection-batterie on|off`, `smart-pause on|off`, `reponse-auto on|off`, `appels-confort on|off`, `pause-transparence on|off` (pause playback when transparency turns on), `sidetone 0|1|2`, `extinction jamais|15|30|60`, and `invites tonalites|voix`. Writes reproduce the Smart Control Plus frames byte for byte. `ctl` reads the setting back and reports failure if the headset did not apply it.

Other commands:

- `reconnecter` asks for a Bluetooth reconnection of the remembered headphones (service required). `scene-enregistrer <nom>` saves the current state as a scene.
- `media lecture|suivant|precedent|pause` (play or pause, next, previous, pause all) controls the PC media players, and `minuterie <1-720>` pauses them after that many minutes (1.9.0). Neither the headphones nor the service is required. The timer keeps the terminal busy until it ends, and Ctrl+C cancels it.
- `reglages exporter|importer <fichier.json>` backs up or restores local settings. `barre` prints the state for Waybar. `codec [choix]` reads or changes the Bluetooth codec on Linux. `essais`, `completions` and `man` are described below.

`ctl scene` returns `0` when the read-back shows the requested settings, `2` when it shows something else or the scene was applied only in part, and `3` when the read-back could not be done.

`exporter-profil <fichier.json>` saves the sound personalization profile read-only: raw blocks `2003`/`2005`/`2007`, date, model, firmware, raw `2001` state and audio mode, and fingerprint. It omits the serial number and Bluetooth address. The resulting hearing profile is personal data and should remain private. The Linux service under the full [hardened unit](SECURITE.en.md) writes exports only to `~/Documents`. An existing file is never overwritten. There is no restore operation for hearing profiles.

### JSON for scripts

`--json` is global. `ctl --json etat` and `ctl etat --json` are equivalent. Standard output contains one version-`1` JSON object. Logs and human-readable messages go to standard error. A failure contains `ok: false`, `erreur` and a non-zero exit code, including invalid arguments. Without the flag, output remains human-readable.

In text mode, `connexions`, `nom`, `connecter` and `deconnecter` fail with code `1` and the reason when the headphones are absent, like `etat` and `eq`.

- `etat` preserves the original format and field order (`connecte`, `batterie`, `bruit`, and others).
- `eq` returns `egaliseur` including gains and bounds in tenths of a dB, and `basses`. `connexions` returns `connexions` with name, `connecte` and `ce_pc`, without an address or opaque ID. `nom` without arguments returns `nom`.
- `scenes` returns valid names in `scenes` and read or parse errors in `avertissements`. It does not need the service or the headset.
- Settings and `exporter-profil` return `ok`, `etat` for values read back, `resultat` for a service outcome when available, and `details` for a scene report or exported file when available.

Unset values in the `etat` field are `null`. This applies to battery, noise mode, spatial audio, head tracking, audio mode, profile status, battery protection, touch controls, Smart Pause, auto-answer, comfort calls, pause in transparency, auto-off in seconds, prompt mode, codec, sample rate, EQ, connections, name, Multipoint, and prompt volume in percent. The exact keys are defined by [`momentum_core::json`](../crates/momentum-core/src/json.rs).

Partial readback remains partial, through the service as well as over a direct connection: `mode`, `niveau` and `anti-vent` read the noise state again, `nom` the name and `volume-invites` that volume, while battery and EQ remain unread. `ctl --json etat` returns the battery, noise, spatial audio, head tracking, audio mode, profile, touch controls and codec, and `ctl --json eq` the equalizer. The other settings (Smart Pause, auto power-off, pause in transparency…) are shown as text by `ctl etat`. JSON output adds no headset traffic and never retries a write. An absent read is `null`; a successfully read empty list is `[]`. The service cannot yet distinguish a genuinely empty connection list from an unread one, so it returns `null` for that case. Acknowledgement keeps `resultat: "accepté par le casque"` and leaves unread values `null`. Application remains unconfirmed until readback.

Exit status is `0` for success, `1` for refusal or cancellation, `2` when unapplied, and `3` for unknown. Other execution errors use `1`; invalid arguments use `2`.

Shell example using `jq`:

```sh
if resultat=$(ctl --json mode adaptatif); then
    printf '%s\n' "$resultat" | jq -r '.etat.bruit.mode'
else
    printf '%s\n' "$resultat" | jq -r '.erreur' >&2
fi
```

For a Stream Deck command launcher, set the executable to `ctl` and the arguments to `--json scene Travail`. Read `ok`, `etat` and `details` from standard output and use the exit code to detect failure. The scene comes from `scenes.txt` and applies the same settings as `ctl scene Travail`.

With `--json`, `man`, `completions`, help and version output are wrapped in `version`, `type` and `contenu`. Omit `--json` when installing completions or the manual directly.

### Headset test suite

With `ctl --device NAME`, a partial name must identify just one headset in direct mode. Service mode checks the current headset name and session, including tests and scene capture. Empty or mismatched filters fail without direct fallback. System reconnection and codec commands do not support this filter.

Before a release, `ctl essais` repeats qualified checks for level, wind reduction, EQ band 1, bass boost, touch, Smart Pause, auto-answer, comfort calls, pause in transparency, auto-off, prompts, prompt volume and Speech Clarity. It writes and reads another value, then restores and reads the original value. The first anomaly stops the run. An uncertain reply or a session change prevents further writes. Check the original value manually. This suite excludes name, Multipoint, connections, personalized audio profile, prompt language, and audio-mode priority. It requires the service.

```bash
ctl essais --simulation
```
```bash
ctl essais --rapport essais-casque.md
```

`--liste niveau,anti-vent` selects checks. `--json` returns each result and the report. The Markdown report includes date, version, system, model and firmware. It omits name, address and serial number. The exit code is 1 on an anomaly.

### Completions and manual

`ctl completions <shell>` prints a completion script for `bash`, `zsh`, `fish`, `powershell`, or `elvish`. `ctl man` prints the `ctl.1` roff page. Both use the same Clap definitions as the settings commands and work without a headset or service.

```bash
# Activer la complétion bash dans le shell courant.
source <(ctl completions bash)
# Consulter le manuel généré sans l'installer.
ctl man > ctl.1
man -l ./ctl.1
```

The Linux archive has `man/ctl.1` and completions for bash, zsh and fish. The installer adds them without sudo under `$XDG_DATA_HOME` or `~/.local/share`.

- `man/man1/ctl.1`, available through `man ctl`.
- `bash-completion/completions/ctl`, loaded by bash-completion.
- `zsh/site-functions/_ctl`, add the directory to `fpath` before `compinit`.
- `fish/vendor_completions.d/ctl.fish`, loaded by fish.

For zsh, add this to `~/.zshrc` before any existing `compinit`:

```zsh
fpath=("${XDG_DATA_HOME:-$HOME/.local/share}/zsh/site-functions" $fpath)
autoload -Uz compinit
compinit
```

If needed, use `man -M "${XDG_DATA_HOME:-$HOME/.local/share}/man" ctl`. From a source checkout, the installer generates the files with `target/release/ctl` before copying anything. From an archive, it checks that they exist first.

## `probe` diagnostics

```bash
cargo run --release --bin probe -- --all-gets --output rapport.txt
```

| Option | Effect |
|---|---|
| `--device <nom>` | Filter by name (defaults to “momentum” or “sennheiser”). |
| `--service <UUID>` | Specify the RFCOMM service if none is named “GAIA”. |
| `--all-gets` | Include other documented GETs such as model, firmware, codec and noise state. |
| `--deep` | Read-only inventory of settings, EQ, devices paired to the headset and Qualcomm features. |
| `--output <fichier>` | Also save the report. |
| `--verbose` | Write a detailed log on stderr, including raw frames. |
| `--show-address` | Show Bluetooth addresses and serial number, normally hidden. |
| `--timeout-ms <n>` | Timeout per reply, default 3000. |

The report lists paired devices, RFCOMM services including raw SDP attributes, GATT, and each `TX`/`RX` exchange in hexadecimal with its interpretation. Git ignores `rapport*.txt` because those files can include device names.

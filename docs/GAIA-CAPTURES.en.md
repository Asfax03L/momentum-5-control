# MOMENTUM 5 GAIA capture reference

[French measurement log](MOMENTUM5.md) · [English protocol guide](MOMENTUM5.en.md) · [Public evidence register](preuves/registre-m5.json)

This reference translates the main capture tables and validation history. It preserves observed values, identifiers and historical commands. Dates identify the original experiments. Readbacks establish reported values. Audible effects require separate listening evidence. Commands recorded in the phone app are evidence and do not imply that Momentum 5 Control sends them.

## HCI capture and startup, 8 October 2026

Smart Control Plus 1.6.3 was observed on Android via an HCI log. The experiment isolated GAIA from ACL, L2CAP and RFCOMM DLCI 24. The log was in local time (UTC+2). The public record does not include device identities or raw logs.

1. App identifies firmware with `0495:1201` and lists features with `0495:0001` and `001D:0001`.
2. App sends `001D:000C` with values 01 through 08, each twice, then `001D:000D [07 00 00 00 04]`. The headset starts replying with an `FF 04` header. Transport negotiation is an interpretation and field meanings are unknown. The project uses `FF 03` without replaying this sequence.
3. App subscribes to ten Sennheiser features using `0495:0007 [feature]`, acknowledged by empty `0107`. It also sends `001D:0007 [07]` to the Qualcomm core and about 60 reads.
4. Sennheiser `0495:0001` reports `00 | 09 01 | 08 06 | 1B 01 | 03 02 | 10 02 | 04 04 | 02 01 | 0A 04 | 14 01 | 0B 02 | 0C 02 | 0D 02 | 00 05`. Qualcomm feature numbers have independent meaning.

| App action | Captured request | Reply or notification |
|---|---|---|
| Spatial audio off/on | `3604 [00/01]` | Empty `3704`, then `3685 [00/01]`, `3683`, `3681`. |
| Slider 50%/0% | `1A02 [32/00]`, read `1A03` | Empty `1B02`, then `1A83 [niveau]`. |
| Adaptive | `1A04 [01]`, then `1A00 [03 01]` | Empty `1B04`, `1B00`, then `1A81`. |
| Customized | `1A00 [03 00]`, then `1A04 [01]` | Empty replies and `1A81`. |
| Wind reduction off/on | `1A00 [01 00/01]` | Empty `1B00` and `1A81`. |
| Off | `1A04 [00]`, inferred in cross-check | Subsequently validated on the PC. |

These writes were checked with `ctl` on 8 October. Empty SET replies acknowledged receipt. The PC read back the requested values and the phone app followed the changes.

## Equalizer and general settings, 9 October 2026

| EQ notification | Observation |
|---|---|
| `1082` | Eight current gains, matching per-band `1002`. |
| `108B` | Band and u16 frequency. Centers are 90, 325, 1500, 2500, 4500, 8000, 13000 and 16000 Hz. |
| `108D` | Band and u16. 2048 at band 0, 2908 elsewhere. Q factor is a hypothesis. |
| `108F` | Band and `0E`. Filter type is a hypothesis. |
| `1091` | Zero triplets. Meaning unknown. |

| Setting | Captured request | Reply and events |
|---|---|---|
| Bass boost | `1008 [00/01]` | Empty `1108`, `1089 [état]`. |
| EQ preset | 8 × `1001 [bande, gain i8]`, band by band | Empty `1101` and `1082` after each. Preset name remains in the app. |
| Speech Clarity / graphical EQ | `0803 [00, 02]` / `0803 [00, 01]` | Empty `0903`, `0884`, read `0804` → `[00, mode]`. Mutually exclusive. |
| Battery protection | `060A [01/00]` | Empty `070A`, read `060B`. |
| Touch controls disabled/active | `1606 [01/00]` | Empty `1706`, `1687`, read `1607`. Only the main switch is offered. |
| Smart Pause | `080C [00/01]` | Empty `090C`. |
| Auto-answer | `080A [00/01]` | Empty `090A`. |
| Comfort calls | `0814 [00/01]` | Empty `0914`. |
| Auto-off | `0600 [00, secondes u16]`; 30 min = `00 07 08` | Empty `0700`. PC readback also validated 15 and 60 min (900 and 3600 s). |
| Tones / tones and voice | `0801 [01/02]` | Empty `0901` and `0882 [mode]`. |
| Prompt volume | `081C [i8]`; 77% = `00`, 57% = `FB` | Empty `091C` and `089D [valeur]`. |

Gestures seen from the PC (4 December 2026, Windows 11, M5AEBT 6.21.5, `essai_gestes` tool): with only the service subscriptions and no read or write, seven announced 8 s windows (rest, tap, double tap, swipes forward, back, up and down) produced no gesture-specific notification. Only the effect of a tap showed: `0880 [01]` and `089A [00 00 BB 80]` (48 kHz) when playback resumed, `0880 [FF]` and `089A [00 00 00 00]` when it stopped. Swipes and double tap left no GAIA trace. Gestures reach the PC as Bluetooth media commands handled by the system, so GAIA offers no way to map a gesture to a PC action.

PC EQ verification used `ctl bande`, `ctl plat`, `ctl basses` and the EQ window. The phone warned that disabling wearing detection also disables Smart Pause, auto-answer and auto-off. The associated write was deliberately omitted from the capture procedure.

## Automatic pause in transparency, 4 December 2026

Smart Control Plus 1.6.4 on an Android 17 phone, full HCI log pulled over ADB, taps made in the app over ADB, GAIA on RFCOMM DLCI 22, M5AEBT 6.21.5. The raw log stays private because it contains device identifiers.

| App action | Captured request | Reply |
|---|---|---|
| Read on app start | `1801` | `1901 [01]` (enabled) |
| “Automatic pause” off | `1800 [00]` | Empty `1900` |
| “Automatic pause” back on | `1800 [01]` | Empty `1900` |

The switch was restored to its original state. The PC write was validated on 4 December 2026 with the maintainer's approval: `1800 [00]` read back `[00]` from `1801`, then `1800 [01]` read back `[01]`. Other settings were unchanged. Low-latency mode is not offered for the M5 anywhere in Smart Control Plus 1.6.4, and the app does not read `0818`, so no write can be captured.

## Reads initially unclassified

| Feature | GET and observed response | Interpretation |
|---|---|---|
| 3 | `060B` → `00`; `0602` → `00 00`; `060E` → `06 FF` | Battery protection and charger state were later identified. `060E` remains unclear. |
| 4 | `081A` → `00 00 BB 80` | 48000 Hz, matching app display. |
| 4 | `080E` → `00 F8 0D C8`; `0808` → `02`; `081E` → `FF 00 00 00 00`; `081D` → `00` | Unknown. |
| 2 | `0402` → `03`; `0408` → `00` | Wearing and lossless flags identified later. `0402` is separate from `0401`. |
| 10 | `1409` → `02`; `1414` → `[adresse, 00]` | `1409` later correlated to simultaneous connection limit. `1414` interpretation remains open. |
| 11 | `1607` → `00` | Touch lock established in later experiment. |
| 16 | `2001` → `00`; `2003`, `2005`, `2007` → zeros | Personalization state and blocks. |
| 20 | `2802` → headset name; `2803` → error | Name read and write checked in F3. |
| 27 | `3601` → `01 0F`; `3603` → `01`; `3605` → `01` | Spatial audio family. `3603` head tracking, `3605` spatial audio state. |

## Settings retained for research

### Audio-mode priority

The app treats advanced audio quality as the baseline. High resolution (24-bit/96 kHz) and lossless (16-bit/44.1 kHz) are independent switches.

| App action | Recorded frames | Evidence |
|---|---|---|
| High resolution on/off | `0405 [00]` / `0405 [01]`; `0486 [valeur]` | `0406` reads 1 for advanced quality and 0 for high resolution on M5. |
| Lossless on/off | `0407 [01]` / `0407 [00]`; `0488 [valeur]` | `0408` reads 1 for lossless. Combination (1, 1) is unobserved. |
| Apply | `060F`, reply `070F` | Headset restarts. The project leaves these commands out of its writes. |

In F5 the PC reconnected in 6 s after switching to high resolution and 10 s switching back. The app stalled on “Restarting…” in the second case and on one earlier combined-mode attempt. These observations do not establish that the PC caused the stalls. The app's Find my headset and Sound Zones use phone-side information.

### Sound personalization

During the app's hearing test, `2000 [01]` appeared every 5 s, with `2100` and `2081 [01]`. Sliders generated no headset frames. The app disabled Smart Pause with `080C [00]` and selected audio mode 3 with `0803 [00 03]`. At the end it sent `2002` (24 bytes), `2004` (24 bytes) and `2006` (14 bytes), acknowledged by `2102`, `2104` and `2106`. It then restored Smart Pause and EQ mode. `2081 [02]` indicates profile receipt and does not establish selection.

The PC read `2001` for state and read back `2003`, `2005`, `2007` byte-for-byte. The 32-bit big-endian floats plausibly represent dynamic processing for three groups. Exact processing and the meaning of the last two bytes are unresolved. Full profile values are private. The application supports local read/export with `probe --deep` and `ctl exporter-profil fichier.json`. It does not write profile data.

| Observed selection | Frames and outcomes |
|---|---|
| Graphical EQ | `0803 [00 01]`, then `0903`, `208A [00]`, `0884 [00 01]`. |
| Dolby Atmos on with EQ | `3604 [01]`, then `3704`, `3685 [01]`, `3683`, `3681`, `208A [02]`. |
| Select sound personalization with spatial audio active | App sends `3604 [00]` then `0803 [00 03]`. It sees `3685 [00]`, `0903`, `208A [01]`, `0884 [00 03]`. |
| Select when spatial audio is already off | App sends only `0803 [00 03]` and receives the same mode acknowledgement and notifications. |
| Enable spatial audio while profile is selected | App shows a dialog and sends no frame. |

Mode 3 selects the stored blocks. The profile bytes and `2001 = 2` remained unchanged. The mode remained active a minute later. F2 readbacks after two software restarts and a full shutdown found the same profile and selected mode. The interpretation of `208A` as profile use or blocking is a hypothesis. The PC validated `profil off` then `profil on` on 9 October with mode readback. The project checks `2001 = 2` and disables active spatial audio before selecting the saved profile. Observed audio events included `0880` (02 during playback, FF stopped), `089A` (recorded as 44,100 Hz) and `1494 [adresse, 0|1]`.

## Device connection and hardware experiments

| Experiment | Observation and outcome |
|---|---|
| F3, headset name | `2801` carries ASCII bytes without a terminator or separate length, reply empty `2901`, no notification. `2802` reads it. PC and app confirmed restoration of the original name. The app needed restarting to clear its cache. Windows kept the old display name until reconnect. The 7 November test narrowed the limit to 16 printable ASCII characters. |
| F4, prompt language | Viewing the list produced no frame. Choosing another language initiated a replacement voice-pack download/install prompt. The experiment stopped before confirmation. `0807` remains read-only, with 2 confirmed as French. |
| F6, paired connections | `140D` → `[n, n × adresse]`, `140E [adresse]` → `[adresse, état, 3 octets, nom…\0]`, `1413` returns the querying address. State 1 is disconnected, 2 connected, and 3 likely active audio. `1410 [adresse]` received empty `1510`, then `1491 [adresse, 01, 00]` and `1484 [00 00]`. `140F [adresse]` received empty `150F`. `ctl connexions`, `ctl deconnecter` and `ctl connecter` were checked from the PC. Removing pairings is excluded. |
| E4.2, head tracking | Off/on `3602 [00/01]` → empty `3702` and `3683 [état]`. Opening and closing the Spatial audio page sent `3608` and `3609`, acknowledged by `3708` and `3709`, starting/stopping `368D` (six bytes, about 2 Hz). |
| E4.2b, orientation | Music playing and head motions over 80 s yielded three signed 16-bit big-endian values. Bytes 1–2 ranged −179 to +179 with wrap, plausibly yaw. Bytes 3–4 ranged −65 to +40, plausibly pitch. Bytes 5–6 were always 0. Axis sign and roll semantics remain unverified. `3681 [01 1C]` remains unexplained. |
| E4.4, head tracking from PC | `ctl profil off`, `ctl spatial on`, `ctl suivi-tete off` then `ctl suivi-tete on` read back 0 then 1 via `3603`. Phone UI followed. The experiment restored settings with `ctl spatial off` and `ctl profil on`. |
| E4.3/E4.5, Multipoint | Qualcomm `001D:0E00 [00/01]` → empty `0F00` and `0E80 [00/01]`. Sennheiser `0495:1409` read one or two simultaneous links. Disabling dropped the phone in both experiments even though the sender differed. The deciding factor is unknown. `ctl multipoint off`, `ctl multipoint on`, then `ctl connecter` were used in E4.5. |
| E4.6, USB | Read-only Windows inspection found composite VID `3542`, PID `1004`. MI_00 generic HID, page `0x0001`, usage `0x0000`, 33-byte reports, purpose unknown. MI_01 USB audio defaults 2 ch 48 kHz 24 bit output and 1 ch 16 kHz 16 bit mic. MI_04 COL01 consumer HID page `0x000C`. COL02 headset HID page `0x000B`, usage `0x0005`, 2-byte output, telephony interpretation uncertain. GAIA Bluetooth and `ctl etat` remained available when plugging and unplugging USB. The full supported-format list was not queried. |

## Wearing, charge and sidetone

| Observation | Documented exchange | Evidence and limits |
|---|---|---|
| Wearing | `0402` → `0502`; `0482` notifications; `0007 [02]` → empty `0107` | `02` means not worn and `03` worn in the documented observations. Other bytes remain unfamiliar. The app capture and the PC validation are distinct. The PC replay used Windows 11 on 27 October and Bazzite 44 on 1 November. No music-pause behavior was exercised. [French capture and readback](MOMENTUM5.md#état-physique-du-port--observation-complémentaire-du-27102026) |
| Charge | `0602` → `0702 [00 00]` unplugged and `0702 [01 00]` connected; one-byte `0682`; `0007 [03]` | Windows and Bazzite observed the initial notifications and cable transitions on 1 November. Byte two of `0702` remains unexplained and must not be carried over from a one-byte notification. Value `02` has never been observed on M5. 100% and `01` can coexist. [French capture and readback](MOMENTUM5.md#état-de-charge-déclaré-captures-du-28102026) |
| Sidetone | `0806` → `0906`; `0805 [niveau]` → empty `0905`; `0886 [niveau]` | The app capture contains `02`, `01`, `02`, `00`. PC experiments verified 0–2 and restored the original value. `ctl sidetone 3` was refused before transmission. 3 and 4 remain untested on M5. A separate Windows call test recorded subjective differences by ear. [French capture and readback](MOMENTUM5.md#sidetone-captures-du-25102026) |

The [full French log](MOMENTUM5.md) retains source references, capture digests, record numbers and the exact state snapshots. The [proof register](preuves/registre-m5.json) distinguishes app captures, PC verification and synthetic cases.

## Glossary

| Term | Meaning |
|---|---|
| HCI / ACL / L2CAP | Layers used to trace the Bluetooth byte stream before decoding RFCOMM. |
| DLCI | RFCOMM link identifier in a capture. The observed DLCI is not the advertised SDP channel number. |
| Vendor / feature / command | Namespaces and fields in GAIA. A feature version does not identify the GAIA transport version. |
| Acknowledgement / readback / notification | Receipt response, explicit state read, and unsolicited state event. Keep their evidence distinct. |
| Wearing state / wearing detection | Reported on-head state and the setting controlling detection. Each has its own identifier. |
| Multipoint | Multiple simultaneous Bluetooth links. A reported codec or audio event may describe the other host. |

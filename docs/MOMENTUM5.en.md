# Sennheiser MOMENTUM 5 protocol guide

[Français, complete measurement log](MOMENTUM5.md)

[Detailed capture tables and validation history in English](GAIA-CAPTURES.en.md)

This guide covers the transport, validation rules and principal measurements used by the project. The French log retains the full historical capture tables, dates and raw record references. The [compatibility table](COMPATIBILITE.en.md) describes what the app currently exposes. The [public proof register](preuves/registre-m5.json) distinguishes app captures, PC tests and synthetic cases for wearing state, charge and sidetone.

## Qualified model and transport

On 8 October 2026, a read-only `probe --deep` on Windows 11 build 26300 observed `M5AEBT Black`, firmware 6.21.5, hardware revision 4 (`00 04 00 00`), and PC codec AAC (1). Identifiers are `1206` for model, `1201` for firmware, `1200` for hardware and `0800` for codec. The serial number is hidden by default. The headset was connected to a phone and PC at the same time. The core gates writes on the qualified M5 model prefix and firmware.

The transport is Bluetooth Classic RFCOMM. SDP exposes the GAIA service `A2129FF3-081B-4C45-8AFE-469D9C4842EC` on channels 11 and 12. Channel 12 worked in the recorded Windows tests. Whether each record represents a distinct Multipoint link is unknown. The headset also pairs with LE, but the failure to reach GATT on Windows does not establish that a control service is absent.

Frames observed on M5 start with `FF`, one version byte, one flags byte, a one-byte length, two vendor bytes, two command bytes and payload. Smart Control Plus sends version 3, and the headset replied in 3 and then 4 after `001D:000D`. The project writes 3, reads 3 and 4, rejects flags other than `00`, and limits the payload to 254 bytes. Feature versions returned by `001D:0001` are distinct from transport versions, and feature numbers are local to their vendor. [Full transport and catalog observations](MOMENTUM5.md#transport)

## Settings and notifications

| Topic | Evidence |
|---|---|
| Noise mode and slider | `1A05` reports ANC enabled, `1A01` includes the adaptive and wind settings, and `1A03` supplies customized level from 0 to 100 (50 neutral). Setting ANC Off or Adaptive leaves the level unchanged. The ACCENTUM transparency switch `1805` does not drive M5 noise mode. See [readings with Smart Control Plus](MOMENTUM5.md#contrôle-du-bruit--relevé-croisé-avec-lapp). |
| Equalizer | 8 bands, −6 to +6 dB. A `1002` response gives gain without repeating the band index. With the service on Bazzite 44, the curve `30 −20 15 −10 25 −30 10 −5` (tenths of dB) remained after power-off on 7 November. The initial flat curve was restored. [EQ test](MOMENTUM5.md#égaliseur-après-extinction-07112026) |
| Name | On Bazzite 44 on 7 November, 16 ASCII characters read back unchanged and 17 did not. The original name was restored and read back. The app limits writes to 16 printable ASCII characters. Accent behavior is unverified. |
| Wearing | `0402` request, `0502` reply, `0482` notification, feature 2 subscription via `0007 [02]`. Evidence supports `02` not worn and `03` worn. Other values remain unknown. There is no sound-pause behavior inferred from these observations. |
| Charging | `0602` → `0702` with `00 00` unplugged or `01 00` attached, and `0682` one-byte notifications. Subscription is `0007 [03]`. The meaning of byte two is unknown. Value `02` for charge finished has never been observed on M5. 100% can coexist with `01`. |
| Sidetone | `0806` → `0906` read, `0805` → `0905` write acknowledgement, and `0886` notification. 0/1/2 were captured and tested on Windows and Bazzite. 3/4 remain unverified. The user's subjective call test on Windows reported more sidetone at higher qualified levels. |
| Prompt volume | 15 recorded app positions fit `round(26 × percent / 100 − 20)`, from −20 to +6. The displayed percentage is a project scale, separate from acoustic level or dB. `081C` tests read back −3 at 67% and 0 at 77%. |

### Wearing state and session contract

`HeadsetState.on_head_state` represents unread as `None`, `02` as `NotWorn`, `03` as `Worn` and other values as `Unknown(octet)`. A malformed reply must not discard valid pending notifications. After a valid reply, older wearing notifications are discarded and newer notifications and other features are retained. A malformed notification leaves the existing state. The feature-2 subscription is renewed on connection. A GAIA refusal can leave other features available, while timeout or transport error ends that session. Reconnect clears the previous snapshot. Older clients and services can omit the optional field. Historical `ctl etat` JSON remains compatible.

Windows 11 on 27 October and Bazzite 44 on 1 November exercised reading, subscription and notification ordering after restart. The Bazzite confirmation of gesture association comes from the person doing the test. The log alone does not establish its timing. Music pause was not tested. [Wearing proof](MOMENTUM5.md#état-physique-du-port--observation-complémentaire-du-27102026)

## Experimental or read-only material

The historic HCI capture notes separate app activity and PC testing. Audio priority combination `(0406, 0408) = (1, 1)` was never observed. Changing priority from the PC is not exposed. Prompt language `0807` can be read, with 2 confirmed as French. The language change flow opens a download and install for a replacement voice pack and was stopped before confirmation. Sound-personalization data is private and its export is read-only. The service keeps paired-device identities out of public diagnostics.

The vendor `0495` guard refuses documented excluded IDs before sending and leaves the session intact. See [excluded identifiers and their evidence](MOMENTUM5.md#identifiants-jamais-envoyés). New reads and writes require the project's qualification process. No command-ID scans, resets, firmware writes, removal of pairing or voice-pack installation.

## Locate the original observations

- [Smart Control Plus HCI captures](MOMENTUM5.md#capture-des-trames-de-smart-control-plus-journal-hci), including startup, EQ, device settings, audio priority and the existing personalization profile.
- [Unqualified and later observations](MOMENTUM5.md#fonctions-encore-invisibles-côté-protocole), including charge, sidetone, prompt volume, name, persistence, connections, head tracking, Multipoint and USB.
- [Source list](MOMENTUM5.md#sources) and [public proof register](preuves/registre-m5.json). Raw HCI logs stay private.

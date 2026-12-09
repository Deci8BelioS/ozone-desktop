# Ozone Battle Royale configuration readback

English · [Español](READBACK_RESEARCH.es.md)

## Findings

The original configurator reads device identification with `04 05`. In the available captures, `04 02` verifies the immediately preceding transfer, including a read transfer. The labeled captures contain no retrieval of the active effect, brightness, speed, direction, per-key colors, remappings, or macros.

| Target | Status | Evidence |
|---|---|---|
| Device identification | Confirmed | `04 05` returns two 64-byte pages at startup. The first includes the VID, PID, and USB revision. |
| Active effect, brightness, speed, and direction | The configurator likely displays local values | The vendor's SQLite database stores these fields. Startup captures show identification, checksums, and acknowledgments. Device readback remains unconfirmed. |
| Per-key colors | Readback hypothesis | `04 F5` is a lead from another SONiX model. Ozone's SQLite database also stores per-key customization. |
| Remappings and macros | Likely local source | The database has dedicated tables. The classified Ozone captures contain no responses with those tables. |
| Fn changes | Notification or query hypothesis | The descriptor advertises a vendor Input report. Its relationship to Fn is unconfirmed. |
| `04 10`, `04 12`, `04 14`, `04 16` | Unassigned | The captures contain no exchanges with these commands. Opcode parity is insufficient to identify their meaning. |
| Persistent profile identification via `04 02` | Ruled out for observed responses | The results match the previous transfer, and visually distinct settings can produce the same result. Behavior outside those transactions remains unknown. |

## HID interface and vendor software

Passive enumeration with `pnputil` confirmed `0C45:8006`, revision `0102`, `MI_00` with usage page `0x01` and usage `0x06`, and `MI_01/Col05` with usage page `0xFFFF` and usage `0x01`. Configuration uses a 64-byte HID Feature report on `MI_00` with implicit ID 0, `wValue=0x0300`, and `wIndex=0`. Windows HID APIs expect a leading zero, for 65 bytes total. See `ozone-descriptores.pcapng`, frames 2, 6, and 23–24.

Independent PE inspection and Ghidra 12.2 identified PE32 x86 code. The copies of `SonixHidDll.dll` in `Bin/GK` and `Bin/GM` have identical SHA-256 hashes, `c7e129af90ef793e362650384088945bcdbff08d6fdf434e0f73990b3922ef87`. The table uses virtual addresses with base `0x10000000`.

| Export | Observed behavior |
|---|---|
| `FindDeviceWithID`, ordinal 1, `0x10001030` | Takes a 16-bit VID, PID, and selector. Enumerates with SetupAPI and checks HID attributes and capabilities. Selector 0 saves a path and capabilities for Feature ID 0 with nonzero length. Selector 1 saves them for Input ID 5. |
| `HIDReportOut`, ordinal 2, `0x100015F0` | Ignores the first argument in this implementation. Opens the first saved Feature path, truncates the source payload to the Feature length minus the ID, prepends zero, and calls `HidD_SetFeature` at `0x100016E2`. |
| `HIDReportIn`, ordinal 3, `0x10001720` | Opens the indexed Feature path and reads ID 0 with `HidD_GetFeature` at `0x100017B2`. The HID call uses the capability length. On success it starts copying at the byte after the ID. |
| `HIDReportIn2`, ordinal 4, `0x10001820` | Opens the indexed Input path for overlapped I/O, initializes the first byte to 5, and uses `ReadFile`, `WaitForSingleObject`, and `GetOverlappedResult`. It copies from the byte after the ID. The destination length is referenced on the error path and does not control the read size. |

The second read path matches the `MI_01` descriptor for interrupt IN endpoint `0x82`, report ID `0x05`, and three payload bytes. The descriptor confirms the channel. The experiments have yet to link it to Fn. See `ozone-descriptores.pcapng`, frames 6 and 29–30.

`Ozone_BattleRoyale.exe` has no direct or delay-loaded Sonix imports or references to the four exports by name. Its INI points to `Bin/Plugin.dll` and `Bin/Entry.xml`, which includes `GK/Entry.xml`. That file registers `GamingKeyboardWriter.dll`. At `0x100033F0`, the writer builds a path from the executable directory, loads `Bin/GK/SonixHidDll.dll` with `LoadLibraryW`, and resolves the four exports with `GetProcAddress`. The name references are at `0x1000348E`, `0x100034A9`, `0x100034C4`, and `0x100034DF`. The resulting pointers are stored at object offsets `0x60`, `0x64`, `0x68`, and `0x6C`. This is static binary evidence.

| Writer routine | Confirmed behavior |
|---|---|
| `0x10003680`, identification | Gets the `04 05` header from `0x1016C18C`, requests two pages, waits for acknowledgment, and receives two reports via `HIDReportIn`. It stores and sums all 128 bytes before calling the verification routine. Matches startup frames 1–12. |
| `0x10003530`, verification query | Sends `04 02`, reads via `HIDReportIn`, expects status `01`, and copies the 32-bit field at offset 4. |
| `0x10002D30`, session | Gets the `04 AB` header from `0x1016C194`, transforms the session block, and compares its 32-bit result with the verification routine's result. |
| `0x100063E0`, block write | Headers at `0x1016C16C`, `0x1016C174`, `0x1016C17C`, and `0x1016C184` select `04 11`, `04 13`, `04 15`, and `04 17`. After acknowledgment, it sends 64-byte pages, sums them, and checks `04 02`. |
| `0x100030E0`, Input read | Calls `HIDReportIn2` with index 0, destination length 4, and a 2,000 ms timeout. It returns the first two payload bytes through output parameters. Their meaning remains open. |

`GamingKeyboard.gkdb` was opened in immutable, read-only SQLite mode. `ProfileSummary` stores `IsActive` and `KeyLightMode`. `KeyLightGeneral` stores `Direction`, `Frequency`, `Brightness`, `Color1`, and `Color2` by mode and profile. `KeyLightCustomization` maps `KeyIndex` to `Color`, `KeyCustomization` maps it to `Definition`, and `MacroStep` stores `Name`, `StepIndex`, and `Step`. `Bin/GK/Entry.xml`, lines 9–10 and 269–272, identifies the database and `GamingKeyboardPersister.dll`. These files establish local storage. Runtime evidence is still needed for reconnection and the source of each screen's values.

## USB captures

TShark was used to review 19 archived captures and 17 temporary Wireshark captures. The filter was `usb.setup.wValue == 0x0300 && usb.setup.wIndex == 0 && usb.setup.wLength == 64`. The 64-byte GET replies were paired using `usb.request_in`. Temporary captures repeated the labeled Feature exchanges and were used to search for additional exchanges without attributing them to physical actions. Keystroke report contents were excluded from analysis.

| Action | Capture and frames | Finding |
|---|---|---|
| Configurator startup | `ozone-inicio.pcapng` and `captura al iniciar el programa.pcapng`, 1–24 in each | Identification request and acknowledgment at 1–4, two data pages at 5–8, verification at 9–12, and three `04 18` acknowledgments at 13–24. The user observed no lighting change at startup. |
| Startup after Fn test | `ozone-fn-inicio.pcapng`, 1–28, 1.30 s | Identification requests at 1, 5, and 9. Replies 4 and 8 contain an identification page and an echo without success status, respectively. The third attempt receives an acknowledgment at 12 and the familiar data pages at 14 and 16. Verification at 20 returns `0x0348`, followed by acknowledgments at 24 and 28. No RGB configuration was transferred. The user confirmed the configurator did not detect the keyboard effect at startup. The archived screenshot shows **Customize** with `Profile0`, and does not establish the physical effect or the Lighting selector value. |
| USB connection and reconnection | `ozone-descriptores.pcapng`, 2, 6, 23–24, and 29–36 | Enumeration, HID descriptors, and two indicator Output reports with `wValue=0x0200`. No matching configuration Feature exchange. A labeled reconnect with the original configurator open is still needed. |
| Focus change | `captura al tener el programa en primer plano y pasar a otro programa.pcapng`, 1–4 and 5–8 | Two `04 18` acknowledgments with no settings data. |
| Brightness or effect change in the configurator | `ozone-efecto-espectro-cambio-de-brillo.pcapng` and `ozone-cambios-de-efectos.pcapng`, 19–53 and later blocks | The host sends lighting tables and receives acknowledgments and checksums. Effect records go from host to keyboard. |
| Brightness or effect change via Fn | No capture with a marked Fn action and visual confirmation | The archived sweeps are labeled as configurator-driven. Across 36 captures, bus 4 address 2 had zero four-byte data frames on endpoint `0x82`. A controlled Fn action is needed to evaluate this channel. |
| Opening Lighting | `captura-iluminacion.pcapng`, 1–12, 5.27 s | Interface 0 SET reports `04 18`, `04 19`, and `04 18` at 1, 5, and 9. Replies at 4, 8, and 12 echo the opcode and set byte 3 to `01`, with the rest zero. No settings pages or effect readback appear. The exact click time is unmarked. |
| Per-key colors | `teclas individuales.pcapng`, 1–236, 42.19 s | Four `04 13` writes at 15, 75, 131, and 187, each with 18 pages. The `04 F0` reports are at 59, 119, 175, and 231. The 19 Feature replies acknowledge or verify host transfers. There is no `04 F5` exchange or device-to-host color page. UI actions are unmarked. |
| Opening remappings or macros | No labeled capture isolating either screen | Traffic on entry without applying changes remains to be measured. |

The first `04 05` page at frame 6 starts with `40 30 00 00 45 0C 06 80 02 01 FF FF`. Offsets 4–9 encode the VID, PID, and revision in little-endian order. The second page at frame 8 is zero. The remaining fields in the first page are unassigned.

## What `04 02` verifies

In both startup captures, frame 12 contains `04 02 00 01 48 03 00 00`. The result is the sum of the two received pages at frames 6 and 8, `840 = 0x0348`. This shows that the verification can apply to a read transfer.

In 50 lighting blocks from labeled captures, response bytes 4–7 contain the little-endian sum of the 1,152 bytes the host just sent. The upper two bytes were zero in those samples. The green and red rolling effects illustrate a collision because their total color-channel values are equal.

| Capture | Block request | Data frames | `04 02` SET / GET / reply | Result |
|---|---:|---|---|---|
| `ozone-azul-efecto-movimiento-hacia-la-derecha.pcapng` | 15 | Odd 19–53 | 55 / 57 / 58 | `0x7879` |
| `ozone-rodando-verde.pcapng` | 19 | Odd 23–57 | 59 / 61 / 62 | `0x7879` |
| `ozone-rodando-rojo.pcapng` | 19 | Odd 23–57 | 59 / 61 / 62 | `0x7879` |
| `ozone-efecto-espectro.pcapng` | 15 | Odd 19–53 | 55 / 57 / 58 | `0xCE93` |
| `ozone-respiracion-color-rojo.pcapng` | 19 | Odd 23–57 | 59 / 61 / 62 | `0xCD48` |

In 50 exchanges after `04 AB`, all four response bytes match the published transform for the 64-byte Svive session block. Construct a 32-bit integer from `(d[12]+d[3]) mod 256`, `(8*d[63]) mod 256`, `(d[6]-d[13]) mod 256`, and `d[36] & 0xA5`, in most-to-least-significant order, then XOR it with `0x54711688`. Ozone sends the result in little-endian order. In `ozone-azul-efecto-movimiento-hacia-la-derecha.pcapng`, frame 9 yields `0x1CD9B488`, matching `88 B4 D9 1C` in frame 14. [Svive Triton Control checksum notes](https://github.com/jpn/svive_triton_control#checksums)

The later `teclas individuales.pcapng` capture confirms a 32-bit lighting sum. The first three blocks have identical 1,152-byte payloads and sum to `0x77E4` in replies 58, 118, and 174. The fourth changes 87 LED entries from `80 00 00 00` to `80 FF FF 00` in odd frames 207–223. Its 18 pages at odd frames 191–225 sum to `0x00012536`, and reply 230 has `36 25 01 00` in bytes 4–7. The current Rust backend compares the low 16 bits. The observed verification cases leave the command's behavior in other sequences and physical profile persistence unresolved.

## Related implementations

| Project | Relevance to Ozone |
|---|---|
| [revenant-rgb](https://github.com/lachyn/revenant-rgb#protocol) | CZC.Gaming Revenant shares `0C45:8006` and 64-byte Feature reports on interface 0. Documents `04 11/13/15/17` writes, acknowledgments, checksums, and local profiles. |
| [aukey-km-g15-rgb](https://github.com/ffexis/aukey-km-g15-rgb/blob/master/docs/PROTOCOL.md) | AUKEY KM-G15 `0C45:7666` supports profile and RGB readback via Output ID 4 on interface 1, with command type at byte 3 and an eight-bit sum. The first `04` is its report ID. |
| [f108-pro](https://github.com/parsiya/f108-pro/blob/main/ai-docs/hid-protocol.md) | AULA/Epomaker F108 Pro `0C45:800A` uses 64-byte Feature reports on interface 3. Lists `04 F5` as an unverified RGB read. |
| [keyboard-driver](https://github.com/srineshr1/keyboard-driver#protocol-notes) | Attack Shark X68HE `3151:502D` uses `FFFF:0002` and documents RGB and active-profile GETs with its own framing and checksum. |
| [keyboard-research](https://github.com/Weeabo-Inc/keyboard-research#the-interface-map) | Wired AULA S98Pro `0C45:800A` maps HID capabilities and PE resources. Its Feature channel is on `MI_03` (`FF13`). |
| [svive_triton_control](https://github.com/jpn/svive_triton_control#operations) | Shares the VID/PID, 64-byte pages, identification read, and write headers. Its session checksum reproduces observed Ozone results offline. |
| [x85ctl](https://github.com/dlxarl/x85ctl/blob/main/docs/PROTOCOL.md#3-commands) | Attack Shark X85 `0C45:8006` static analysis identifies `04 F5` for per-key colors and an `04 20` case for single-color models. Its separate `04 23` RGB write differs from the Ozone's 18-report `04 13` transfer. Those opcodes remain unconfirmed for Ozone. |

## Remaining questions

### Keyboard memory

The supplied `SN32F260.hex` for the OZSTRIKEBACKSP was validated offline as Intel HEX. SHA-256 `7c10645220799300cc4a0434c638b65b8c64d6204c3368e53961aedf13757c71`. It contains 27,004 bytes in `0x0000–0x77FF`. The device descriptor at `0x3E0C` identifies `0C45:6513`, revision `0x0103`. Interface 0 advertises a 64-byte Feature report with implicit ID (descriptor at `0x3E1E`, `B1 02` at `0x3E6A`). Interface 1 advertises a vendor `FF1C:0092` channel with ID 4, 63 data bytes in each direction, and interrupt OUT endpoint `0x03` (report descriptor at `0x3EBC–0x3EDC`, configuration descriptor at `0x3EDD`). The vendor channel matches the documented AUKEY interface and may help locate the Strike Back handler. Isolated byte pairs in the image do not establish opcodes. The literal little-endian constant `0x54711688` was absent from the image. Equivalent logic and shared application commands remain unconfirmed.

No public dump attributable to the Battle Royale or reliable MCU identification was located. USB identifiers alone do not establish the PCB revision or package. The HID captures showed no firmware download. Physical SWD readback would require confirming the chip, debug points, and a protection state permitting a read without modification. None of these conditions were checked on the Ozone. SONiX documents that disabling read protection on the SN32F240B erases the user ROM. [SonixQMK firmware archive](https://github.com/SonixQMK/Mechanical-Keyboard-Database/tree/main/stockFWs) · [SONiX datasheet](https://www.sonix.com.tw/webapi/fl219873/SN32F248B_V2.4_EN.pdf#page=154)

### Installed components

| Component | Static evidence |
|---|---|
| `GamingKeyboardMain.dll` | `Entry.xml` 289–300 connects screens to writer, persistence, macros, and profiles. `LightingUI.xml` 2390 registers it for Lighting. |
| `GamingKeyboardWriter.dll` and `GamingKeyboardWriter_original.dll` | `Entry.xml` 190 selects the unsuffixed version. Of 531 differing bytes, 526 are in `.rsrc` and five in PE headers. `.text`, `.rdata`, `.data`, and `.reloc` are identical. |
| `SonixHidDll.dll` | Only one of the ten DLLs directly imports `HID.DLL` and `SETUPAPI.dll`. Both writers name its four transport exports. |
| `GamingKeyboardProfile.dll`, `GamingKeyboardMacro.dll`, and `GamingKeyboardPersister.dll` | `Entry.xml` 134–145 and 268–272 registers the layers and connects profiles and macros to SQLite. |
| `GamingKeyboardSkin.dll` | `Skin.xml` 5–15 registers the appearance plugin. |
| `LEDSimulatorMain.dll` and `XLSPack.dll` | Type names and PDB paths associate them with LED simulation. `LightingAdvUI.xml` 2745 registers `XLSPack.dll`. `Bin/Entry.xml` 36 sets `SupportLEDSimulator=0`. |

The user confirmed that the files came from the original installer and that the official page did not offer firmware. The installed tree contained no separate firmware image. Inspection of PE resources across 25 DLLs and three executables found no `RT_RCDATA` or custom resource types. The only post-section content was a 16,139-byte `NullsoftInst` overlay in `uninst.exe`. `LightingEffect.db` stores effect names and is referenced as `EffectDBFile` at `LightingAdvUI.xml` 2613. The review did not exhaustively examine data compiled into ordinary PE sections.

### Source of the effect shown in Lighting

The lighting event at `LightingUI.xml` 2389–2402 links to the profile and writer interfaces. In `GamingKeyboardMain.dll` (SHA-256 `0159e8df7d49b2cc3ff9b1b61f3c1a0f8812dd94432bbcc5f43a13aee223687e`), the `C_EventListenerLightingUI` vtable at `0x1018D81C` includes `0x10015680`. It calls `0x10016D10` to obtain the profile list, select the active profile, and pass the mode index to the view. In `GamingKeyboardProfile.dll`, the calls at `0x1000A140`, `0x10011A50`, and `0x1000B0B0` retrieve the resident list, find its active entry, and return its header. Routines `0x10019520` and `0x10018A50` then read the effect index and corresponding parameter record and update the panel.

The inspected path gets the displayed effect from the configurator's resident profile. The runtime captures `ozone-fn-inicio.pcapng` (1–28) and `captura-iluminacion.pcapng` (1–12) are consistent with that code path. Support for an unused firmware query remains unknown.

`Bin/GamingForceLEDSyncer.dll` is linked to keyboard and mouse profiles and writers in `Bin/Entry.xml` 143–150. Lines 24 and 30–35 configure Breathing, Spectrum, and Static synchronization for this product. The plugin has no direct Sonix, HID, or SetupAPI imports. Routine `0x100018E0` finds the keyboard interfaces by name and saves the profile and writer pointers at `this+0x5C` and `this+0x64`. The inspected routine establishes the linkage. Other virtual calls remain unclassified.

The factory settings database at `RecoverSetting/GK/GamingKeyboard.gkdb` has three profiles and passes `PRAGMA integrity_check` in immutable mode. `FWMacroSummary` has 100 rows with `Index` and `Name`. `Bin/GK/Entry.xml` 9–10 identifies it as `DefaultDBFile` and the root database as `DBFile`. These are local-file observations.

The user reported that changing brightness or the effect with Fn produced no captured traffic in that test. There is no file or frame number for the observation. A post-change query remains possible. Frida was unavailable as an executable or Python module and the accessible package index offered no distribution, so dynamic analysis remains pending. Separate, timestamped Fn brightness and effect trials with visual confirmation would establish whether an Input report repeatedly correlates with the action. To establish value readback, the data must distinguish at least two physical states without resending the configuration.

A separate Rust diagnostic requires evidence of an Ozone settings query and its interface, report type, length, and expected response. Only the already captured `04 05` identification query meets the applicable evidence standard for its purpose. This phase used passive PnP enumeration, public references, binaries, SQLite, and existing captures.

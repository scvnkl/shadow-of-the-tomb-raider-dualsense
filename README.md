# TombPad · Shadow of the Tomb Raider

**English** · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Download for Windows · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

DualSense controls, PlayStation prompts, rumble and adaptive trigger profiles for **Shadow of the Tomb Raider** on Windows. Automatic launch targets **Epic Games**. TombPad reads DualSense HID directly and presents a virtual DualShock 4 to the game. It does not modify the game folder.

## Start playing

1. Download **TombPad-Windows.zip** above. Right-click → **Extract All**. Keep the included DLL next to TombPad.exe.
2. Connect the DualSense by Bluetooth or USB. Close other controller mappers such as DS4Windows or DSX.
3. Double-click **TombPad.exe**. It connects to a running game or starts it via Epic. Keep the window open. On another store, start the game first or use `--wait` and launch it yourself.

**First use only** · Full controls require the [ViGEmBus driver](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). If already installed, skip this step. If connection fails, TombPad offers to open the official release page. The driver is retired and requires administrator permission to install. If you choose to use it, install the setup from **Assets**, restart if prompted and reopen TombPad. No driver is bundled or installed automatically.

## Adaptive triggers

Hold **L2** to aim. The D-pad selects the R2 profile when L1 is released.

| ↑ Bow | ↓ Pistol | ← Shotgun | → Rifle |
| --- | --- | --- | --- |
| Increasing tension | Short break | Heavy break | Pulses |

Menu navigation can also change the profile. Tap the desired direction again in gameplay. Effects follow your inputs, so ammo, hits and the actual weapon are unknown to TombPad.

## Help and removal

- If you get double inputs, close other mappers and disable Steam Input for this game if applicable. If the game already accepts your wired controller, try **effects only** without ViGEmBus.
- Open Terminal in the extracted folder and run `.\TombPad.exe --menu`. Choose **2** to wait for the game, **3** to test triggers, **4** for controls without resistance, **5** for effects only or **6** to reset the triggers.
- To remove TombPad, exit with **Ctrl+C** and delete its folder. Only uninstall ViGEmBus via Windows Settings if no other app uses it.

Unofficial, unsigned Windows utility. Tested on Bluetooth with a standard DualSense, ViGEmBus 1.17.333.0 and Epic Definitive Edition 492.0_64. Other stores and physical USB operation are unverified. No game files are distributed.

## Build from source

For developers only. Use Windows, PowerShell 7.2+, Rust 1.85.1 with the **i686-pc-windows-gnu** host and the 32-bit MinGW GNU assembler on PATH (as.exe and i686-w64-mingw32-as.exe). The Rust distribution must include its self-contained MinGW tools.

~~~powershell
rustup toolchain install 1.85.1-i686-pc-windows-gnu --profile minimal
./build.ps1 -Compiler (rustup which --toolchain 1.85.1-i686-pc-windows-gnu rustc)
~~~

The build extracts the native x86 client from [Nefarius.ViGEm.Client 1.21.256](https://www.nuget.org/packages/Nefarius.ViGEm.Client/1.21.256), checks both SHA-256 digests, runs the tests and writes the app and client to `dist/`. Include [the MIT notice](ViGEmClient.LICENSE.txt) with the client. This notice applies to ViGEmClient only.

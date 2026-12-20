<h1 align="center">HoriCrack</h1>

<p align="center">
  A standalone launcher for <a href="https://github.com/horizon-rust/horizon">Horizon</a> (Minecraft: Java Edition 26.3 in Rust) and for Minecraft: Java Edition instances, without a Microsoft account.
</p>

<p align="center">
  <a href="https://github.com/suprimacy/HoriCrack/releases/latest/download/HoriCrack-Setup.exe"><b>Download for Windows</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#first-run">First run</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

## What it is

HoriCrack is a standalone launcher built on [Horizon](https://github.com/horizon-rust/horizon), the Minecraft: Java Edition 26.3 rewrite in Rust. It keeps Horizon's game, its renderer, worlds and mods, and changes how you get into it:

- **No Microsoft account needed.** You play under your own offline name: single player, LAN worlds and servers that accept any name. Online-mode servers still check a real Minecraft licence - that check is Mojang's, and no launcher can remove it.
- **Java Edition instances work offline too.** Vanilla and modded instances (Fabric, Quilt, Forge, NeoForge) start with an offline session - Java's `OfflinePlayer:<name>` UUID and a dummy token - the way a cracked launcher's offline account does.
- **Pick your own Minecraft jar.** Preparing the Horizon client can use a `26.3.jar` from anywhere, or find Minecraft in your other launchers' folders (official, Prism, MultiMC, Modrinth, ATLauncher, GDLauncher, Dawn, SKLauncher, AstralRinth).
- **No telemetry.** Nothing about you is sent: the game starts with the heartbeat off, and the launcher has no data collection.

Everything else works as in Horizon: mods, resource packs, shaders, instances, servers, friends by invite code.

> Unofficial. Not affiliated with Mojang, Microsoft or the Horizon authors. Minecraft: Java Edition files are downloaded from Mojang when they are needed.

## Install

### Windows

1. Download **[`HoriCrack-Setup.exe`](https://github.com/suprimacy/HoriCrack/releases/latest/download/HoriCrack-Setup.exe)** and run it.
2. If Windows says "Windows protected your PC", click **More info → Run anyway** (the file isn't code-signed).
3. Install → Finish. Shortcuts are in the Start menu and, if you ticked it, on the desktop.

No administrator rights: it installs for your user only, in `%LOCALAPPDATA%\Programs\HoriCrack`.

Or run the standalone **`horicrack.exe`** from anywhere - same launcher, no shortcuts.

Uninstalling keeps your worlds and settings unless you answer yes when it asks about deleting the launcher's data.

## First run

1. **Open HoriCrack.**
2. **Press "Prepare & play"** on Home. It finds Minecraft 26.3 on this computer or in your other launchers, downloads it from Mojang when it is nowhere, and builds the textures and sounds from it once, in a few minutes. To use a specific file, press the jar row's **"Choose jar…"** and pick `26.3.jar`.
3. **Press "Play".**

Your name is set from the account chip at the top right: add an offline name and play as it. Skins and capes for offline names are kept by the launcher.

Preparing needs Java 25; the launcher looks for it in other launchers and downloads it when it finds none.

## Where files go

| What | Path |
|---|---|
| Launcher data, settings, accounts | `%APPDATA%\horizon-launcher` |
| Instances, worlds, game folder | `%APPDATA%\horizon` |
| Horizon game versions | `%APPDATA%\horizon-launcher\versions` |
| Minecraft: Java Edition files | `%APPDATA%\horizon-launcher\minecraft` |

## Build from source

Windows (Visual Studio Build Tools with "Desktop development with C++" and the Windows SDK):

```powershell
git clone https://github.com/suprimacy/HoriCrack
cd HoriCrack
powershell -ExecutionPolicy Bypass -File build.ps1
```

Linux and macOS:

```sh
cd launcher
cargo build --release
```

## Credits and licence

HoriCrack is built on **Horizon** by Ludovic Marie and the Horizon contributors (https://github.com/horizon-rust/horizon), and on Minecraft: Java Edition by Mojang. It is distributed under the MIT licence; see [LICENSE](LICENSE).

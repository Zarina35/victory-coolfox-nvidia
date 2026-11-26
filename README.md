# VIctory: cool_fox for NVIDIA

This is [cool_fox](https://github.com/junikka/cool_fox), codec_d's Windows
build of VIctory, with fixes and settings for **NVIDIA graphics cards**.

**This repository contains no game files, code or assets.** You need your own
copy of the game. This project is not affiliated with or endorsed by the
game's developer or publisher.

## What is added to cool_fox

- **NVIDIA fixes** by Massive-Adrian, taken from
  [soldsawn/victory-nvidia-8gb](https://github.com/soldsawn/victory-nvidia-8gb).
  NVIDIA cards run shaders in groups of 32 threads, while the console uses 64.
  These fixes let more of the game's shaders work on NVIDIA. They also stop a
  crash: constant buffers larger than 64 KiB made the card stop with
  `0x887A0001`.
- **A launcher for NVIDIA cards**, `scripts\play-nvidia.ps1`. It sets
  everything below and adapts the thread and VRAM settings to your PC.
- **A performance overlay** by zm0kie (from Neptune), added by soldsawn. It is
  **off by default**: on the test PC it cost about 4 ms per frame and made
  frame times less even. Turn it on with `-Overlay` (or `VICTORY_OVERLAY=1`),
  then press **F10** to show or hide it. The fps is always in the window title.
- **A frame pacing line in the log** every 5 seconds: median, p95, p99 and
  worst time between two frames (log level `info`).
- **Optional GDeflate** decoding on the card, ported from
  [Neptune-GDeflate](https://github.com/dudegio/Neptune-GDeflate). Off unless
  `VICTORY_GDEFLATE_PACK` names a pack made with Neptune's tools. On the test
  PC it was slower (13 fps instead of 18) and textures showed up later, so it
  is not recommended for now.
- **Two small changes for testing:** scripted keys (`VICTORY_KEYS`) also move
  the sticks when a real controller is connected, and `VICTORY_WIDE_THREADS`
  sets how many threads refresh memory.

## Build

You need Windows 10 or 11 (x64), a CPU with AVX2, a Direct3D 12 card with
shader model 6.6 and mesh shaders, the Rust toolchain (`rustup`; the version is
pinned in `rust-toolchain.toml`), and the MSVC C++ build tools with a Windows
SDK. From this folder:

```powershell
cargo build --release --locked -p victory
```

## Run: the easy way

Turn on **Resizable BAR** in your BIOS first (see below). Then, from this
folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\play-nvidia.ps1 -Game 'D:\Games\MyDump'
```

`-Game` is the **folder** of your own dump, the one that contains
`game_scarlett_master.exe` and `shaders.rpf` (not the exe itself).

The launcher translates the shaders (a few minutes the first time, seconds
after), prepares the pipelines from your earlier sessions, then starts the game
in the Series S profile. It counts your CPU threads and reads your card's VRAM
with `nvidia-smi` to choose the settings.

| Option | What it does |
|---|---|
| `-Cache 'D:\victory-data\cache'` | Where translated shaders and pipelines go (default `%LOCALAPPDATA%\victory\cache`) |
| `-Data 'D:\victory-data\data'` | Where saves go (default `%LOCALAPPDATA%\victory\data`) |
| `-BarMB 1024` | How much game memory goes to VRAM through Resizable BAR (default 2048 on cards with 12 GB or more, 1024 below; 0 turns it off) |
| `-CardCopy` | Also keep a 1 GB copy in VRAM. Only if you have VRAM to spare |
| `-Overlay` | The performance overlay (F10) |
| `-NoWarm` | Skip the shader and pipeline steps |
| `-More @{ VICTORY_LOG = 'info' }` | Any other setting |

## Run: setting everything yourself

Set everything first, then translate the shaders, then start the game, all in
**one** PowerShell window (the settings are lost in a new window). Do not mix
this with `Play-VIctory.cmd`: it is cool_fox's own launcher and the block below
already has its settings.

```powershell
# Where your files are
$env:VICTORY_GAME_DIR  = 'D:\Games\MyDump'          # the folder with game_scarlett_master.exe
$env:VICTORY_CACHE_DIR = 'D:\victory-data\cache'    # translated shaders and pipelines
$env:VICTORY_DATA_DIR  = 'D:\victory-data\data'     # saves

# cool_fox's settings (the same as Play-VIctory.cmd)
$env:VICTORY_AMBIENT_AIR = '1.5'
$env:VICTORY_AMBIENT = '0.8'
$env:VICTORY_TEXTURE_NO_WAIT = '1'
$env:VICTORY_RELAY = '2'
$env:VICTORY_WIDE_BACK = '1'
$env:VICTORY_CARD_REHASH_RUNS = '1'
$env:VICTORY_JOIN_COPIES = '1'
$env:VICTORY_INDIRECT_WINDOW = '1'
$env:VICTORY_RELAY_COPY = '1'
$env:VICTORY_CARD_STEPS = '2'
$env:VICTORY_INDIRECT_BATCH = '2'
$env:VICTORY_MAP_THREADS = '1'
$env:VICTORY_CARD_AWAKE = '1'
$env:VICTORY_SHOW_AFTER = '1'
$env:VICTORY_THIN = '1'
$env:VICTORY_UPLOAD_AHEAD = '1'
$env:VICTORY_LEVELS_ON_DEMAND = '1'
$env:VICTORY_CARD_BUFFERS_MIN_KB = '64'
$env:VICTORY_LOG = 'warn'

# Threads: 6 and 6 for a 12-thread CPU, 8 and 8 for more
$env:VICTORY_THIN_THREADS  = '6'
$env:VICTORY_JOIN_PARTS    = '6'
$env:VICTORY_UNDER_THREADS = '4'
$env:VICTORY_VIEW_THREADS  = '4'

# NVIDIA: groups of 32 threads
$env:VICTORY_HOST_MAX_WAVE = '32'

# Game memory in VRAM through Resizable BAR: 2048 for 12 GB cards or more, 1024 for 8 GB
$env:VICTORY_WINDOWS_BAR_MB  = '2048'
$env:VICTORY_CARD_WINDOWS_MB = '0'

# Fewer stutters from one session to the next
$env:VICTORY_PIPELINE_BOOK = '1'
$env:VICTORY_PIPELINE_WAIT_MS = '2500'

# First time, and after each update
target\release\victory.exe shaders "$env:VICTORY_GAME_DIR\shaders.rpf"
target\release\victory.exe warm --used

# Start the game
target\release\victory.exe run "$env:VICTORY_GAME_DIR\game_scarlett_master.exe" --console series-s --execute
```

## The most important setting on NVIDIA: game memory in VRAM

On the console, the CPU and the GPU share the same memory. On a PC they do
not. By default, the game's vertex, index and constant data stay in system RAM,
and the graphics card reads them over PCIe for every draw. That is slow.

If **Resizable BAR** is on in your BIOS, the CPU can write this data straight
into the card's memory (VRAM). That is `VICTORY_WINDOWS_BAR_MB`. The log line
`card memory the CPU maps supported=true` tells you that it works on your PC.
Intel 10th and 11th gen boards (Z490, Z590) often need a BIOS update for
Resizable BAR.

Results on one PC (Ryzen 5 9600X, RTX 5080 16 GB on PCIe 4.0, 32 GB DDR5,
Series S profile). The character walks in the world for 4 minutes, and the
table shows the median:

| | fps | ms per frame | time waiting for the card |
|---|---|---|---|
| Without (3 runs) | 7.0 to 8.5 | 118 to 142 | 61 to 66 ms |
| With (3 runs) | 17.1 to 19.2 | 53 to 59 | 0 ms |
| With, overlay off (2 runs) | 18.9 | 51 to 52 | 0 ms |

With this setting on, the CPU becomes the limit. One thread prepares the work
for the card and needs about 45 ms per frame.

**Watch your VRAM.** The game alone uses 12 to 14 GB on a 16 GB card. When the
card is full, textures wait and objects show up black or without detail (the
log says `the card has no room for more; they wait`). If that happens:

- keep `VICTORY_CARD_WINDOWS_MB` at 0 (the 1 GB extra copy is the first thing
  to drop),
- lower `VICTORY_WINDOWS_BAR_MB` (1024 on 8 GB cards, 512 if it is still full),
- close browsers and overlays while playing (browser tabs, the NVIDIA App
  overlay, Discord with hardware acceleration all use VRAM).

These did **not** change the result on the test PC: more threads for copies or
refreshes, `VICTORY_WAIT_RESIDENT=0`, `VICTORY_WIDE_SPIN`,
`VICTORY_LATE_WAIT_LISTS=512`, 4 GB in VRAM instead of 2, and high process
priority. `VICTORY_WAVE_WIDE=1` crashed the card (`0x887A0004`).

## Saves

Saves are in `VICTORY_DATA_DIR` (default `%LOCALAPPDATA%\victory\data`), in the
folder `7952987A`. To use a save someone shared, close the game and copy their
`7952987A` folder there, so you get `...\data\7952987A\saves\...`.

## Known issues

- Some leaves, blinds and skin can look purple in the lighting pass. It is
  reported upstream as
  [Marvisak/VIctory#3279](https://github.com/Marvisak/VIctory/issues/3279) and
  not fixed yet.
- Shadows are very dark in some places.

## Licence

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE). One file is not covered:
`crates/victory-formats/src/bcpack-tables.bin`, the tables of the BCPack format,
which upstream VIctory ships as an exception. See
[docs/asset-policy.md](docs/asset-policy.md).

## Credits

- [VIctory](https://github.com/Marvisak/VIctory) by Marvisak and its contributors.
- [cool_fox](https://github.com/junikka/cool_fox) by codec_d, and the forks it
  is built on (credited below).
- Massive-Adrian and [soldsawn](https://github.com/soldsawn/victory-nvidia-8gb)
  for the NVIDIA fixes.
- zm0kie (Neptune) for the overlay.
- dudegio and SomewhereHigh (Neptune-GDeflate) for the GDeflate path.
- This fork's changes were made with [Claude Code](https://claude.com/claude-code).

---

*Everything below is the upstream README.*

---

## Run the codec_d Windows build

Download and extract the Windows x64 ZIP from the [private releases](https://github.com/codec-d/cool_fox/releases/latest). Open PowerShell in the extracted folder and point the launcher at your own complete Xbox dump.

```powershell
$env:VICTORY_GAME_DIR = 'D:\Games\MyDump'
.\Play-VIctory.cmd pareto-residency
```

The launcher selects Series S and the RTX-tested residency settings. It builds its shader cache locally under `%LOCALAPPDATA%\VIctory\cache-pareto`. Set `VICTORY_CACHE_DIR` to reuse an existing cache outside the checkout. Windows x64, an AVX2 CPU, and a Direct3D 12 GPU with shader model 6.6 and mesh shader support are required.

To build from this checkout, install the pinned Rust toolchain and the MSVC C++ build tools with a Windows SDK, then run `cargo build --release --locked -p victory`. The same launcher finds `target\release\victory.exe`. The sections below describe the upstream AMD fork and its separate launcher.

A fork of [VIctory](https://github.com/Marvisak/VIctory), a compatibility layer
that runs an Xbox Series title natively on Windows from files the user supplies.
This one is about **speed on AMD RDNA 3**: the world at 30 frames a second on
one PC, without giving up the picture. It is not there yet.

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's developer
or publisher.

## Where it stands (2026-11-25)

Tested on one machine only: Windows 11, Intel i9-12900K, 64 GB RAM, Radeon
RX 7900 XTX, 1440p, the Series X profile.

| | |
|---|---|
| Menus, videos, loading screens | 30 fps |
| Prologue, indoors | 50-75 ms a frame (13-20 fps) |
| First mission with the boat | 46-53 ms (19-22 fps) |
| Street chase with many cars and people | 100-165 ms (6-10 fps), single frames far longer |
| Outdoors on foot, the camp | 60-90 ms |
| Flying | 42-57 ms |
| Longest session so far | 41 minutes, no crash |
| Memory | 40-46 GB of private memory: **64 GB of RAM recommended** |

It started at 280 ms a frame in the same scenes two days earlier.

What is known to be wrong:

- Trees, plants and far buildings flicker outdoors in some places.
- Rooms with little direct light are too dark without `-RayTracing`.
- Textures of what just came into view appear late while the title streams.
- The first run with a new driver or a new build stutters while the driver makes
  pipelines (`victory warm` makes them ahead).
- Recording a frame in the world makes the title's own watchdog end it.

## How to run it

You need Windows 10/11 x64, a CPU with AVX2, a Direct3D 12 GPU with shader
model 6.6 and mesh shaders, Rust (the toolchain is pinned), the MSVC build
tools, and your own dump of the title.

```powershell
git clone https://github.com/avatarmanz/VIctory-7900XTX
cd VIctory-7900XTX
copy victory.example.toml victory.toml      # then set your paths, outside this folder
cargo build --locked --profile diag -p victory --features diagnostics
scripts\play.ps1 -Exe <path of your copy's executable>
```

`scripts\play.ps1 -Safe` leaves out the newest, faster ways; try it first when
something is wrong. `-RayTracing` turns the title's ray-traced indirect light on.

Before the first run, ahead of time (both can be stopped and go on later):

```powershell
target\diag\victory.exe shaders <the shader archives>   # every shader translated, minutes
target\diag\victory.exe warm --used                     # pipelines earlier runs drew with, for a new driver or build
```

Commands, debugging switches and upstream's own description:
[docs/README-fxceless.md](docs/README-fxceless.md). Every `VICTORY_...` switch is
described in a comment where it is read.

## What is different here

In short; the reasons and the measurements are in [docs/findings.md](docs/findings.md).

- **List calls are written down, not carried out, on the title's threads**
  (`VICTORY_THIN`): eight threads of ours translate them.
- **Submissions are prepared by a thread of ours and joined**
  (`VICTORY_ASYNC_SUBMIT`, `VICTORY_JOIN_PARTS`), with what can be spread over
  threads spread: refreshes, compares (AVX2), descriptor records, landings.
- **What shaders wrote comes back beside the write guards**, by the dwords that
  changed, on a thread of its own (`VICTORY_RELAY`, `VICTORY_LAND`).
- **Buffer fills that need bytes still on the card are done on the card**
  (`VICTORY_CARD_STEPS`) instead of waiting for it.
- **The title's writes are caught more cheaply**: one view opened at a fault,
  blocks that rest, places in the title's code that look before they write.
- **Textures go up on a copy queue of their own** and a slot shows one only after
  its upload ran, which also ended a device loss that came every 15 minutes or so.
- **Boats float**: textures that shaders write and the title's CPU reads go back
  to title memory (from fxceless and Geckomacabre, on by default here).
- **Frame record and replay** with per-pass times and shader variants compared
  turn by turn ([docs/replay.md](docs/replay.md)).

## Credits

This is a tree of other people's work with more on top. The history is kept, and
commits taken from elsewhere name the commit and its author.

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its
  contributors: the loader, the runtime services, the Direct3D 12 back end and
  the shader recompiler.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**: the fork
  this one started from, and the people whose pull requests it carries.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: ray tracing fixes,
  cube gradients, sparse textures.
- **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**:
  the ambient light idea, pipeline workers, and work by romainhedouin.
- **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**.
- **[myokex/victory-amd](https://github.com/myokex/victory-amd)**: the guard over
  every view of a page (with Spexivus, joroyt and tightfall), and Joshua Odom's
  reads into title memory.
- **Geckomacabre** and **cxy0072019-sketch**: the texture read-back.
- **[XCL](https://github.com/ivall/xcl)** (GPL-2.0-only) was read for how the same
  title behaves under another layer; no code of it is here.
- This fork's changes were made with [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE); the one file that is not
covered is named in [docs/asset-policy.md](docs/asset-policy.md).

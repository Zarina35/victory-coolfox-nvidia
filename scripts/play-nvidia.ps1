# Starts the title with the settings this fork is measured with, tuned to this PC.
#
#   .\scripts\play-nvidia.ps1 -Game 'D:\Games\MyDump'
#
# -Game      the folder of your own dump (the one with game_scarlett_master.exe and shaders.rpf)
# -Cache     translated shaders and pipelines (default: %LOCALAPPDATA%\victory\cache)
# -Data      saves (default: %LOCALAPPDATA%\victory\data)
# -BarMB     game memory written straight into VRAM through Resizable BAR (default: 2048 on cards
#            with 12 GB or more, 1024 below; 0 turns it off)
# -CardCopy  also keep a 1 GB VRAM copy of the memory beyond that (needs VRAM to spare)
# -Overlay   the fps / CPU / GPU / VRAM panel (F10); off by default, fps is in the window title
# -NoWarm    skip the shader and pipeline steps before the game
# -More      any other settings: -More @{ VICTORY_LOG = 'info' }
param(
    [Parameter(Mandatory)][string]$Game,
    [string]$Cache = '',
    [string]$Data = '',
    [int]$BarMB = -1,
    [switch]$CardCopy,
    [switch]$Overlay,
    [switch]$NoWarm,
    [hashtable]$More = @{}
)
$ErrorActionPreference = 'Stop'
$Game = $Game.Trim().Trim('"')
if ((Test-Path -LiteralPath $Game -PathType Leaf) -and $Game.EndsWith('.exe')) { $Game = Split-Path -Parent $Game }
$exe = Join-Path $Game 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "No game_scarlett_master.exe in $Game. -Game is the folder of your dump." }
$victory = Join-Path $PSScriptRoot '..\target\release\victory.exe'
if (-not (Test-Path -LiteralPath $victory -PathType Leaf)) { throw 'Build it first: cargo build --release --locked -p victory' }
$victory = (Resolve-Path -LiteralPath $victory).Path

# This PC: logical processors and the card's VRAM
$threads = [Environment]::ProcessorCount
$vramGB = 0
$smi = Get-Command nvidia-smi.exe -ErrorAction SilentlyContinue
if ($smi) {
    $mb = & $smi.Source --query-gpu=memory.total --format=csv,noheader,nounits 2>$null | Select-Object -First 1
    if ($mb -match '^\s*(\d+)') { $vramGB = [math]::Round([int]$Matches[1] / 1024) }
}
if ($BarMB -lt 0) { $BarMB = if ($vramGB -ge 12) { 2048 } else { 1024 } }
Write-Host ("{0} logical processors, {1} GB VRAM -> BAR {2} MB{3}" -f $threads, $(if ($vramGB) { $vramGB } else { '?' }), $BarMB, $(if ($CardCopy) { ' + 1 GB copy' } else { '' }))

# Other VICTORY_ settings left in this window go; the paths are set below
Get-ChildItem Env: | Where-Object { $_.Name -like 'VICTORY_*' } | ForEach-Object { Remove-Item "Env:$($_.Name)" }
$set = [ordered]@{
    VICTORY_GAME_DIR = $Game
    # cool_fox's settings (Play-VIctory.cmd pareto-residency)
    VICTORY_AMBIENT_AIR = '1.5'; VICTORY_AMBIENT = '0.8'; VICTORY_TEXTURE_NO_WAIT = '1'; VICTORY_RELAY = '2'
    VICTORY_WIDE_BACK = '1'; VICTORY_CARD_REHASH_RUNS = '1'; VICTORY_JOIN_COPIES = '1'; VICTORY_INDIRECT_WINDOW = '1'
    VICTORY_RELAY_COPY = '1'; VICTORY_CARD_STEPS = '2'; VICTORY_INDIRECT_BATCH = '2'; VICTORY_MAP_THREADS = '1'
    VICTORY_CARD_AWAKE = '1'; VICTORY_SHOW_AFTER = '1'; VICTORY_THIN = '1'; VICTORY_UPLOAD_AHEAD = '1'
    VICTORY_LEVELS_ON_DEMAND = '1'; VICTORY_CARD_BUFFERS_MIN_KB = '64'; VICTORY_LOG = 'warn'
    # Threads: 6 / 6 measured on 12 logical processors, cool_fox's 8 above that
    VICTORY_THIN_THREADS = $(if ($threads -le 12) { '6' } else { '8' })
    VICTORY_JOIN_PARTS = $(if ($threads -le 12) { '6' } else { '8' })
    VICTORY_UNDER_THREADS = '4'; VICTORY_VIEW_THREADS = '4'
    # NVIDIA runs shaders in groups of 32
    VICTORY_HOST_MAX_WAVE = '32'
    # Game memory in VRAM through Resizable BAR (7-8 -> 17-19 fps on a 9600X / RTX 5080)
    VICTORY_WINDOWS_BAR_MB = [string]$BarMB
    VICTORY_CARD_WINDOWS_MB = $(if ($CardCopy) { '1024' } else { '0' })
    # Pipelines used are noted; `warm --used` makes them before the next run
    VICTORY_PIPELINE_BOOK = '1'; VICTORY_PIPELINE_WAIT_MS = '2500'
    VICTORY_OVERLAY = $(if ($Overlay) { '1' } else { '0' })
}
if ($Cache) { $set['VICTORY_CACHE_DIR'] = $Cache }
if ($Data) { $set['VICTORY_DATA_DIR'] = $Data }
foreach ($k in $More.Keys) { $set[$k] = [string]$More[$k] }
foreach ($k in $set.Keys) { Set-Item "Env:$k" $set[$k] }

if (-not $NoWarm) {
    Write-Host '1/3  Shaders (minutes the first time, seconds after)...'
    & $victory shaders (Join-Path $Game 'shaders.rpf') 2>&1 | Select-String 'shaders in the cache' | Select-Object -Last 1
    Write-Host '2/3  Pipelines from earlier runs (warm --used)...'
    & $victory warm --used 2>&1 | Select-String 'to make|made' | Select-Object -Last 1
}
Write-Host '3/3  Starting the game...'
& $victory run $exe --console series-s --execute

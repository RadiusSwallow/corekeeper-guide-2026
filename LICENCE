# Core Keeper Guide Notes

<p align="center"><a href="https://testtetstest.com"><img alt="Open testtetstest.com" src="https://img.shields.io/badge/Open%20testtetstest.com-2563EB?style=for-the-badge&logo=link&logoColor=white"></a></p>

<p align="center"><img src="preview.png" alt="Core Keeper preview" width="720"><br><sub>Preview · Core Keeper · 2026</sub></p>

> **Core Keeper** · Windows, macOS and Linux · 2026

The blue button is the only link. The picture is the page preview.

**On this page**

1. [Functions](#functions) — **Craft List**, **Ore Scanner**, **Crop Planner**
2. [Disclaimer](#disclaimer)
3. The notes
4. [Code and configs](#code-and-configs)


## Disclaimer

| | |
|---|---|
| Unofficial | Fan notes about **Core Keeper**. Not from the studio. Names stay with their owners. |
| Text only | Writing and example settings. No program to install. |
| No accounts | No password, no mail login, no payment. |
| Rules | Follow the rules of **Core Keeper** and of the site that hosts this page. |
| Examples | Numbers in the tables are samples, not a product. |


## Functions

Three functions for **Core Keeper**. The sample files at the bottom use these names.

| Function | Note |
|---|---|
| **Craft List** | Workbench upgrade notes. |
| **Ore Scanner** | Ore vein checklist by biome. |
| **Crop Planner** | Farm crop and seed notes. |

<details>
<summary><strong>Craft List</strong></summary>

Workbench upgrade notes.

</details>

<details>
<summary><strong>Ore Scanner</strong></summary>

Ore vein checklist by biome.

</details>

<details>
<summary><strong>Crop Planner</strong></summary>

Farm crop and seed notes.

</details>

This Core Keeper Guide page is a plain notes collection for co-op players on Windows, macOS and Linux.

It is not a program and there is nothing to install; everything here is text, menu layout notes and example settings you can read beside the game.

The guide is meant to be skimmed at the menu, updated for 2026, and kept open on a second screen while you and your friends dig, farm and build.

## Craft List

The Craft List section of this Core Keeper Guide is a running notebook of what each station in your base can make and what it costs.

On Windows, macOS and Linux the menu is the same, so the notes are organised by station rather than by platform: workbench, furnace, anvil and the later stations each get their own paragraph.

Example settings show a short table of ingredients so you can check a recipe at the menu before walking back to the chest.

The Craft List is updated for 2026 co-op runs where several players share one base and need a common reference.

## Ore Scanner

The Ore Scanner section is where the guide records what you found and where, so the next trip into the dark is shorter.

These are notes, not a live tool: you type the biome, the depth band and the ore you spotted, and the paragraph tells you how to read that against the map in the menu.

Example settings list a few sample entries for copper, tin and iron so a new player on Windows, macOS or Linux can copy the format.

The Ore Scanner notes are updated for 2026 and repeat the same layout for every co-op session.

## Crop Planner

The Crop Planner part of this Core Keeper Guide keeps a simple grid of what is planted, when it was watered and when it should be ready.

Because farming in co-op means several people tending the same plots, the planner notes suggest one owner per row and a short label at the menu.

Example settings show a three-row garden with seed names and timings written out as text. The Crop Planner is updated for 2026 and works the same on Windows, macOS and Linux, so the whole group can read the same guide.

## Using This Guide

Keep this Core Keeper Guide open at the menu and treat it as a shared notebook for your co-op group.

The notes are plain text, the example settings are illustrative only, and the guide is updated for 2026 across Windows, macOS and Linux.

There is no download, no program and no README file; just the Craft List, Ore Scanner and Crop Planner notes you and your friends can edit as your base grows.

## More on Core Keeper

People look this page up with a short list of words. The page is still only about **Core Keeper**.

- Core Keeper notes, Core Keeper guide, Core Keeper menu
- Core Keeper overview, Core Keeper presets
- Windows, macOS, Linux, updated 2026

What those words point at: Craft List, Ore Scanner, Crop Planner.

The sample configs use the same names, so a search for one function still lands here.

## Code and configs

### Profile

```json
{
  "repo": "corekeeper-coop-guide",
  "build": "unap-2f4988",
  "channel": "preview",
  "game": "Core Keeper",
  "overlay": {
    "hotkey": "F9",
    "scale": 1.00,
    "opacity": 0.62,
    "tick_ms": 29
  },
  "modules": {
    "craft_list": {"enabled": true, "weight": 1},
    "ore_scanner": {"enabled": true, "weight": 7},
    "crop_planner": {"enabled": true, "weight": 3}
  },
  "local_api": "http://127.0.0.1:47103/status"
}
```

### Loader

```python
# configs/load_profile.py  — build unap-2f4988
import json
from pathlib import Path

PROFILE = Path("configs") / "corekeeper-coop-guide.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"craft_list", "ore_scanner", "crop_planner"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Core Keeper preview", profile.get("build", "unap-2f4988"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; corekeeper-coop-guide.ini  — do not commit local overrides
[overlay]
hotkey=F9
scale=1.00
opacity=0.62
tick_ms=29

[safety]
read_only=true
writes_game_files=false
client_version_pin=4.15.1

[notes]
build=unap-2f4988
genre=coop
```

### Layout

```text
corekeeper-coop-guide/
  LICENCE.md
  configs/
    corekeeper-coop-guide.json
    corekeeper-coop-guide.ini
  notes/
    n4uqn-patch.txt
```

### Changelog

- `e572516` retune overlay tick — Ore Scanner
- `97534da` rename preset slots — Ore Scanner
- `c67aa8e` drop unused menu page — Ore Scanner
- `ea270b5` rename preset slots — Crop Planner

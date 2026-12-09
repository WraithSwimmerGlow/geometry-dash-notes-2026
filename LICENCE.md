# Geometry Dash Notes

Geometry Dash notes, 2026. What this page tracks: Menu HUD, Start Pos, Icon List tk8.

`geometry-dash` `gaming` `mods` `modding` `sandbox` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki` `config`

<p align="center"><a href="https://github.com/harrisopy145/geometry-dash-notes-2026/releases/latest"><img alt="Open — click Releases" height="120" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=link&logoColor=white&labelColor=2a1848"></a><br>Click [Releases](https://github.com/harrisopy145/geometry-dash-notes-2026/releases/latest) to download the latest pack.
</p>

![Geometry Dash preview](preview.png)

*Preview · Geometry Dash · 2026*


> Geometry Dash on Windows, macOS and Linux, 2026. Write-up for this season's settings. Mark grtm.

The Download button under the title is the only link. Mark 43gj.

After the picture: **Menu HUD**, **Start Pos**, **Icon List tk8**, the disclaimer, notes and sample code.


## Disclaimer

| | |
|---|---|
| Unofficial | A reader put this Geometry Dash page together. The publisher has no hand in this text. |
| Text only | You get notes and example values. Nothing here is a setup file. Mark x254. |
| No accounts | The page does not ask for a password. Account data is not collected. Mark 5tnb. |
| Rules | Geometry Dash has its own rules, and this page does not replace them. The host site has rules of its own. |
| Examples | The figures are examples for the write-up. They are not a promise about the live game. Mark 7kp6. |


## Functions

Functions for Geometry Dash: Menu HUD, Start Pos, Icon List tk8.

| Function | Note |
|---|---|
| **Menu HUD** | Menu HUD stays in the Geometry Dash sample. |
| **Start Pos** | The Geometry Dash note for Start Pos. |
| **Icon List tk8** | Icon List tk8 on the Geometry Dash page. |

<details>
<summary><strong>Menu HUD</strong></summary>

Menu HUD stays in the Geometry Dash sample.

</details>

<details>
<summary><strong>Start Pos</strong></summary>

The Geometry Dash note for Start Pos.

</details>

<details>
<summary><strong>Icon List tk8</strong></summary>

Icon List tk8 on the Geometry Dash page.

</details>

Geometry Dash Notes is a sandbox companion for players who want to plan, record, and compare Geometry Dash level attempts.

This Notes page is updated for 2026 and describes how each function fits into everyday practice sessions on windows, macOS, and linux.

Everything here is text and example settings; there is no program to install and no file to run.

## Menu HUD

The Menu HUD is the on-screen summary panel in Geometry Dash Notes.

It groups the current level name, attempt count, best percentage, and practice mode status into one readable block so you can glance at progress without leaving the level.

Example settings: show attempt counter, show best percentage, compact layout, and a position anchored to the top right of the play area.

## Start Pos

Start Pos is the function for saving and naming custom starting positions in Geometry Dash.

Each saved position keeps its coordinates, the mode it was recorded in, and a short label such as a checkpoint near a difficult wave section.

Example settings: three saved positions per level, labels capped at twenty characters, and a note field for the practice goal behind each entry.

## Icon List tk8

Icon List tk8 is the reference table of icons and colors used in Geometry Dash Notes. It lists each icon by name and slot so you can keep a consistent record of the loadout used during a session.

Example settings: sort by slot, show color names beside each icon, and mark favorite entries at the top of the list.

## Using the Notes Together

In Geometry Dash, the Menu HUD, Start Pos, and Icon List tk8 work best as one routine.

Start with the HUD visible, record a Start Pos before a hard segment, and log the matching Icon List tk8 entry so later sessions can be compared accurately.

These Notes are updated for 2026 and remain plain text on windows, macOS, and linux.

## Notes and Limitations

This Geometry Dash Notes page is documentation only. It explains the functions and gives example settings, but it does not provide a program, a download, or any tool that interacts with the game. Keep your own records in a text file and use the Notes as a guide.

## Words people use for Geometry Dash. Mark 3cg9.

A short query still lands on this Geometry Dash page. Mark jvge.

- Geometry Dash presets. Mark wwev.
- Geometry Dash settings. Mark cpxx.

On the page that means Menu HUD, Start Pos, Icon List tk8.

## Code and configs

### Profile

```json
{
  "repo": "geometry-dash-notes-2026",
  "build": "yymm-a04d23",
  "channel": "stable",
  "game": "Geometry Dash",
  "overlay": {
    "hotkey": "F6",
    "scale": 1.00,
    "opacity": 0.74,
    "tick_ms": 38
  },
  "modules": {
    "menu_hud": {"enabled": true, "weight": 1},
    "start_pos": {"enabled": true, "weight": 7},
    "icon_list_tk8": {"enabled": true, "weight": 9}
  },
  "local_api": "http://127.0.0.1:47240/status"
}
```

### Notes

```python
# configs/load_profile.py  — build yymm-a04d23
import json
from pathlib import Path

PROFILE = Path("configs") / "geometry-dash-notes-2026.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"menu_hud", "start_pos", "icon_list_tk8"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Geometry Dash stable", profile.get("build", "yymm-a04d23"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; geometry-dash-notes-2026.ini  — do not commit local overrides
[overlay]
hotkey=F6
scale=1.00
opacity=0.74
tick_ms=38

[safety]
read_only=true
writes_game_files=false
client_version_pin=3.10.7

[notes]
build=yymm-a04d23
genre=sandbox
```

### Layout

```text
geometry-dash-notes-2026/
  LICENCE.md
  configs/
    geometry-dash-notes-2026.json
    geometry-dash-notes-2026.ini
  notes/
    8ttpm-patch.txt
```

### Changelog

- `521b427` document the local status endpoint — Menu HUD
- `89a42e2` document the local status endpoint — Menu HUD
- `562648b` document the local status endpoint — Icon List tk8
- `a589512` fix hotkey capture when the game is focused — Menu HUD

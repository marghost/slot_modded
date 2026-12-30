<div align="center">

<img src=".github/resources/banner.png" width="100%" alt="slot_modded. A bespoke, Game Boy-centric frontend for the Anbernic RG SP and Anbernic RG35XXSP of course!">

<a href="LICENSE"><img src="https://img.shields.io/github/license/slot-cfw/slot?style=for-the-badge&labelColor=242429&color=4d4d57" height="36" alt="License"></a>
<a href="https://slot-cfw.fyi"><img src="https://img.shields.io/badge/Guide-slot--cfw.fyi-4d4d57?style=for-the-badge&labelColor=242429" height="36" alt="Guide"></a>
<a href="CHANGELOG.md"><img src="https://img.shields.io/badge/Changelog-4d4d57?style=for-the-badge&labelColor=242429" height="36" alt="Changelog"></a>
<a href="https://github.com/marghost/slot_modded/wiki"><img src="https://img.shields.io/badge/Wiki-4d4d57?style=for-the-badge&labelColor=242429" height="36" alt="Wiki"></a>

</div>

---

# About this fork

An **unofficial fork** of [slot](https://github.com/slot-cfw/slot) by Brandon Kowalski, now on the original's 1.16.2. Not affiliated with or endorsed by him: please report this fork's problems here. Same license, GPL-3.0-or-later.

Some features are adapted from other slot forks and pull requests: [slot.advance](https://github.com/suprsomething/slot.advance)
by suprsomething (battery warnings, standby, favorite heart), [snowslots](https://github.com/chiyuki0325/snowslots) by
chiyuki0325 (fast-forward pitch), [jgraving/slot](https://github.com/jgraving/slot) by jgraving (link play from the Favorites and Recents shelves),
[stevolarn/slot](https://github.com/stevolarn/slot) (faster scrolling), and [slot-pico](https://github.com/keeponjammin/slot-pico)
by keeponjammin (PortMaster ports, and the ports runtime they run on). Ports come from [PortMaster](https://portmaster.games) (MIT). Thank you!

**Tested on the Anbernic RG35XXSP**: every feature is checked on the device. The other handhelds slot supports should
work as before, but this fork is not tested on them.

[User guide](https://slot-cfw.fyi) · [Changelog](CHANGELOG.md) · [Wiki](https://github.com/marghost/slot_modded/wiki)

# 🚢 New: PortMaster ports

Play PC and indie games ported by [PortMaster](https://portmaster.games) straight from slot's shelf, like carts.
Hundreds of them are free and ready to run; the others need files from a copy of the game you own. Ports install over
Wi-Fi from the handheld itself: no PC needed.

<p align="center">
<img src=".github/resources/screenshots/fork-ports-shelf.png" width="45%" alt="The Ports shelf: the PortMaster cart, a GBA-shaped cart whose label is PortMaster's ship logo">
<img src=".github/resources/screenshots/fork-ports-loading.png" width="45%" alt="A port's loading screen: its picture on a card in the middle, its title under it and three dots, over a blurred copy of the picture">
</p>

| Step | What to do |
|---|---|
| 1. Get ports | Turn on Wi-Fi, go to the **Ports** shelf (L1/R1) and press **A** on the **PortMaster** cart. The very first time, slot downloads the ports runtime once (~37 MB) |
| 2. Install | In PortMaster, pick a port and install it, then quit PortMaster: the port is on the shelf, with its cover as the label |
| 3. Play | Press **A** on a port: it goes in like a game. slot's volume, brightness and blue light shortcuts, the lid and POWER keep working |
| 4. Quit | **Hold MENU**: the port closes and its cart ejects onto the shelf |
| Sleep | Shut the lid or tap POWER: the port pauses. Left asleep as long as MENU → System → **Lid Power Off**, it quits (so it can save) and the console powers off |

Good to know: 64-bit ports only (32-bit ones go back to the shelf). Tested on the RG35XXSP. Hide the PortMaster cart with MENU → Shelf → **PortMaster Cart**; Kid Mode
hides it too. Ports run on slot thanks to [slot-pico](https://github.com/keeponjammin/slot-pico) by keeponjammin.

## 🎮 GEN1RECOMP for the RG35XXSP

<p align="center">
<img src="https://github.com/marghost/gen1recomp_slot_modded/raw/main/docs/screenshots/battle-3d.png" width="60%" alt="A Pokémon Red battle in gen1recomp on the RG35XXSP: Charmander against Rattata on a 3D voxel field, with the classic battle menu">
</p>

**Coming from the original slot?** It has no Ports shelf, so it can't run gen1recomp. Copy this fork over it first:
your games, saves and settings stay. See [Update from an older slot or slot_modded](#update-from-an-older-slot-or-slot_modded).

**Get it in one press.** The Ports shelf has a **Get gen1recomp** cart. Press **A**, then **Install**, and slot does
the rest over Wi-Fi: it downloads [gen1recomp](https://github.com/bryanthaboi/gen1recomp) from its creators, BOIS CLUB
GAMES, with the extras tuned for the RG35XXSP, and opens it on its GAMES page so you can pick the games to import.
Press **Y** first to add the community QoL mods (**X** shows what they do). Gen 1 and 2 games import in seconds; a
Gen 3 game takes 6 to 10 minutes, so import the ones you'll play.

Afterwards the cart is **gen1recomp Tools**: update gen1recomp, import more games, or turn the QoL mods on or off.

With [gen1recomp_slot_modded](https://github.com/marghost/gen1recomp_slot_modded), every Pokémon game you import gets
its own cart on the Ports shelf. Press **A** on Pokémon Red and you're in Pokémon Red: no launcher, no menu in between.
Quit, and you're back on the shelf.

And the carts look the part: a red Game Boy cart for Red, a glittery Game Boy Color cart for Crystal, a see-through
GBA cart for FireRed. Any port can do this with two lines inside `attr` in its `port.json`:

```json
"slot_cart": "gb",
"slot_shell": "c72129 solid"
```

`slot_cart` is the cart (`gb`, `gbc` or `gba`). `slot_shell` is the plastic: a colour, then `solid`, `clear` or
`glitter`.

# Documentation - [The Wiki](https://github.com/marghost/slot_modded/wiki)

Everything technical lives in the wiki, one page per topic all the documentation you need:

| Page | What it contains |
|---|---|
| [Ports](https://github.com/marghost/slot_modded/wiki/Ports) | PortMaster ports: getting, playing and quitting them, what runs, the runtime |
| [Settings and Controls](https://github.com/marghost/slot_modded/wiki/Settings-and-Controls) | Every button and settings row the fork adds, with values and defaults |
| [SD Card Files](https://github.com/marghost/slot_modded/wiki/SD-Card-Files) | Files you can add to the card (favorites, recents, boot logo, sticker, bezels) and the `slot.state` keys |
| [RG35XXSP](https://github.com/marghost/slot_modded/wiki/RG35XXSP) | How the 640×480 screen is laid out, with pixel positions, and what is tuned for it |
| [Troubleshooting](https://github.com/marghost/slot_modded/wiki/Troubleshooting) | Where the logs are, common surprises, going back to the original slot |
| [Building](https://github.com/marghost/slot_modded/wiki/Building) | Run on a PC, build for the console, run the tests |

# What's new on this Fork

| Feature | How to get there |
|---|---|
| **Battery %** in game | Automatic on 4:3 screens like the RG35XXSP: bottom-right, with any bezel (AGS-102, Default or your own). Green → red as it drains |
| **Low-battery warning** | Automatic alerts, at 15% and 10% |
| **Standby** | Automatic: with the lid shut, slot stops drawing the screen to save battery |
| **Button Cheat Sheet** | Settings: MENU → **Button Cheat Sheet**. Shows your own button mapping, so a key you remapped shows as remapped |
| **Button Cheat Sheet** in game | In-game menu: tap MENU → **Button Cheat Sheet**, or in the save state switcher (double-tap MENU) → **START** |
| **Favorite heart** | Your favorite games wear the fork's pixel heart, in the original's spot. Your own icon: put your PNG at `System/favorite.png` |
| **Startup Screen** | Settings: MENU → Shelf → **Startup Screen** (Last Used, Recents, Favorites, GBA, GB or GBC): the shelf slot opens on |
| **Shelf memory** | Automatic: each shelf opens on the game you left it on, also after a restart |
| **Faster scrolling** | Hold Left or Right for 2 s on a shelf of 60+ games: it moves 3 carts a step |
| **Keep FF Pitch** | Settings: MENU → Gameplay → **Keep FF Pitch** (also in game: MENU → Settings → Gameplay), with Fast Forward Sound on. Fast-forward keeps the music at its normal pitch |
| **BaseOS updates only** | MENU → System → **Check for Updates** updates BaseOS, never slot: the built-in slot update would replace this fork with the original slot. Update slot from this page instead |
| **`_modded` boot logo** | Gamebit → Customization → Boot Logo shows it as the default; **Use slot_modded logo** brings it back |
| **PortMaster ports** | A **Ports** shelf: press A on the **PortMaster** cart to install ports over Wi-Fi, then play them like carts. Hold MENU to quit a port; a port left asleep past Lid Power Off quits and the console powers off. The first port downloads the ports runtime once (~37 MB, Wi-Fi). 64-bit ports only. Hide the PortMaster cart: MENU → Shelf → **PortMaster Cart** |
| **Get gen1recomp** | Ports shelf: press A on **Get gen1recomp**, then **Install** (Wi-Fi). It sets up gen1recomp and lets you pick your Pokémon games. Later the cart becomes **gen1recomp Tools** for updates, more games and the QoL mods. See [GEN1RECOMP for the RG35XXSP](#-gen1recomp-for-the-rg35xxsp) |
| **Pokémon straight from the shelf** | With [gen1recomp_slot_modded](https://github.com/marghost/gen1recomp_slot_modded), each Pokémon game gets its own cart: press A and you're in the game, no launcher. The carts look like the real ones. See [GEN1RECOMP for the RG35XXSP](#-gen1recomp-for-the-rg35xxsp) |

# Try this fork on your device

Both options use the [latest release](https://github.com/marghost/slot_modded/releases/latest). slot's SD card is the
card in SD1 (also labelled TF1) if you use one card, or the card in SD2 if you use two.

## Update from an older slot or slot_modded

Your games, saves, states and settings stay as they are.

1. Download `slot-<version>-h700.zip` from the [latest release](https://github.com/marghost/slot_modded/releases/latest)
   and unzip it.
2. Turn the handheld off and put slot's SD card in your computer.
3. Rename the card's `System` folder to `System.old`. That keeps the old version as a backup.
4. Copy everything inside the unzipped `slot-<version>/` folder onto the root of the card.
5. Coming from slot_modded v1.7.0-mod.x or older: delete `Bezels/GB/bezel_gb.png`, `Bezels/GBC/bezel_gbc.png` and the
   `bezels 640` folder if you have them (the old fork's bezels no longer fit), and `System/favorite.png` unless you
   made it yourself.
6. Eject the card safely, put it back in the handheld and turn it on.

To go back, delete the new `System` folder and rename `System.old` back to `System`.

If your card already runs the original slot 1.16.2 or slot_modded v1.16.2-mod.x, replacing `System/slot` with the
release's [`slot`](https://github.com/marghost/slot_modded/releases/latest/download/slot) file and the `System/web`
folder with the zip's is enough. `System/web` is Gamebit's page.

## Fresh install

For a handheld without slot, or to start over. slot runs on top of
[Base OS](https://github.com/pvaibhav/BaseOS), so Base OS has to be installed first. The original author's
[installation guide](https://slot-cfw.fyi/#install) walks through every step, with single and dual SD card setups; in
short:

1. Flash the [latest Base OS release](https://github.com/pvaibhav/BaseOS/releases/latest) to an SD card, for example
   with Raspberry Pi Imager, and insert it in SD1.
2. Turn the handheld on once so Base OS expands its storage, then turn it off when it says no frontend was found.
3. Download `slot-<version>-h700.zip` from the [latest release](https://github.com/marghost/slot_modded/releases/latest)
   and unzip it.
4. Copy everything inside the unzipped `slot-<version>/` folder onto the root of the Base OS card (one card), or onto a
   second card formatted FAT32 or exFAT with an MBR partition table, for SD2 (two cards).
5. Add your games, unzipped, to `Games/GBA`, `Games/GB` or `Games/GBC`, and optionally `gba_bios.bin` to `BIOS/`.
6. Put the card back in the handheld and turn it on.

# Screenshots

<p align="center">
<img src=".github/resources/screenshots/fork-battery-gb.png" width="60%" alt="Wyrmhole, a Game Boy game, in the Default Game Boy bezel on the 640x480 screen, with the battery badge reading 100% at the bottom right"><br>
<em>The battery badge on a Game Boy game, with the Default bezel.</em>
</p>

<p align="center">
<img src=".github/resources/screenshots/fork-favorite-heart.png" width="60%" alt="The Favorites shelf with the Wyrmhole cart selected: the fork's red pixel heart sits in the top right corner of its label, and on the µCity cart beside it"><br>
<em>The fork's pixel heart on favorite games, in the original's spot.</em>
</p>

<p align="center">
<img src=".github/resources/screenshots/fork-settings-cheat-sheet.png" width="60%" alt="The settings menu with Button Cheat Sheet selected, between Controls and Screen"><br>
<em>Button Cheat Sheet in the settings menu.</em>
</p>

<p align="center">
<img src=".github/resources/screenshots/fork-cheat-sheet-page.png" width="60%" alt="The In Game page of the Button Cheat Sheet: each button in a chip, what it does beside it, and the page dots above"><br>
<em>The Button Cheat Sheet's In Game page, written from your own button mapping.</em>
</p>

<p align="center">
<img src=".github/resources/screenshots/fork-startup-screen.png" width="60%" alt="The Shelf settings page with Startup Screen selected and set to Favorites, under Game Titles"><br>
<em>Startup Screen, on the Shelf page.</em>
</p>

<p align="center">
<img src=".github/resources/screenshots/fork-keep-ff-pitch.png" width="60%" alt="The Gameplay settings page with Keep FF Pitch selected and on, under Fast Forward Sound"><br>
<em>Keep FF Pitch, on the Gameplay page.</em>
</p>

<p align="center"><em>Games: <a href="https://github.com/QuinnPainter/Wyrmhole">Wyrmhole</a> by Quinn Painter (MIT) and <a href="https://github.com/AntonioND/ucity">µCity</a> by AntonioND (GPLv3).</em></p>

---

# Fork AI Disclosure

- **Written by AI.** Every change in this fork, both the Rust code and the documentation in the [CHANGELOG](CHANGELOG.md), was written by Claude Opus.
  The original project has its own
  [AI Disclosure](https://github.com/slot-cfw/slot#ai-disclosure). Its
  code was also put together by Claude Opus.
- **Not reviewed by the original author.** Brandon Kowalski has not reviewed, tested or approved anything in this
  fork. Any bug here may be the fork's own, so check whether it also happens on the original slot before reporting it
  there.
- **No warranty.** As the GPL-3.0-or-later license says, this software comes with no warranty. AI-written code can
  contain mistakes that tests do not catch. Use it at your own risk, and keep a backup of your saves and SD card.

---

# Support the original author

If you enjoy slot, consider supporting its original author, Brandon Kowalski, on
[Ko-fi](https://ko-fi.com/kwallbmoc). This fork does not take donations.

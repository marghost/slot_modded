# Changelog

Fork versions read `v<slot version>-mod.<feature>.<update>`: the first mod number goes up with new fork features, the
second with upstream merges, fixes and small changes.

## [1.16.2-mod.5.0](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.5.0) (marghost fork)

Written by Claude Opus (AI), see the [Fork AI Disclosure](README.md#fork-ai-disclosure):

- **Get gen1recomp in one press**: a **Get gen1recomp** cart on the Ports shelf installs
  [gen1recomp_slot_modded](https://github.com/marghost/gen1recomp_slot_modded) over Wi-Fi. gen1recomp and SuperVoxel69
  come straight from their creators' own releases, every file is checked before it goes in, and your saves are kept.
  Y adds the community QoL mods, X lists them. Then gen1recomp opens on its GAMES page to import your games.
- Afterwards the cart is **gen1recomp Tools**: **Update**, **Import Games** and a **QoL Mods** switch. New game carts
  show up on the shelf as soon as gen1recomp closes, no restart.
- The cart hides in Kid Mode and on cards with fewer than 2 other games. Delete it and it stays gone.
- A port with no label art now shows its name in slot's usual label font, not handwriting.
- To update, replace `System/slot`.

## [1.16.2-mod.4.0](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.4.0) (marghost fork)

Written by Claude Opus (AI), see the [Fork AI Disclosure](README.md#fork-ai-disclosure):

- **Pokémon straight from the shelf**: with
  [gen1recomp_slot_modded](https://github.com/marghost/gen1recomp_slot_modded), each Pokémon game has its own cart on
  the Ports shelf that starts right into that game, and now those carts look like the real ones: a red Game Boy cart
  for Red, a glittery Game Boy Color cart for Crystal, a see-through GBA cart for FireRed.
- Any port can do the same: add `"slot_cart": "gb"` (or `gbc`, `gba`) and `"slot_shell": "c72129 solid"` (a colour,
  then `solid`, `clear` or `glitter`) to `attr` in its `port.json`. The cart, its plastic and its label shape follow
  everywhere, Favorites included. Ports without these lines stay GBA carts, and your own `Labels/cart_shell.txt` still
  wins.
- To update, replace `System/slot`.

## [1.16.2-mod.3.2](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.3.2) (marghost fork)

Written by Claude Opus (AI), see the [Fork AI Disclosure](README.md#fork-ai-disclosure):

- **Ports power off safely after a long sleep**: a port put to sleep with the lid or POWER now quits once it has slept
  as long as MENU → System → **Lid Power Off** (3 minutes when unset), so it can save, and slot powers the console off
  the usual way. Before, Base OS powered off a minute later with the port frozen and its progress lost, and a POWER
  sleep with the lid open never powered off. Waking it before then works as before.
- To update, replace `System/slot`.

## [1.16.2-mod.3.1](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.3.1) (marghost fork)

Written by Claude Opus (AI), see the [Fork AI Disclosure](README.md#fork-ai-disclosure):

- The ports runtime now downloads from slot_modded's own
  [ports-runtime-5 release](https://github.com/marghost/slot_modded/releases/tag/ports-runtime-5), with its full
  sources, instead of slot-pico's. It is the same file, byte for byte (same SHA-256), so a card that already has
  `BIOS/PORTS` downloads nothing; slot_modded no longer needs slot-pico's release to stay up.
- To update, replace `System/slot`.

## [1.16.2-mod.3.0](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.3.0) (marghost fork)

Written by Claude Opus (AI), see the [Fork AI Disclosure](README.md#fork-ai-disclosure). Adapted from
[slot-pico](https://github.com/keeponjammin/slot-pico) by keeponjammin, without its PICO-8 parts:

- **PortMaster ports**: a new **Ports** shelf for the scripts in `Games/PORTS`. A port is a GBA-shaped cart whose label
  is cut from its PortMaster cover, or its screenshot when it has none. It goes in like a game, the screen powers on onto
  a loading screen with its picture and title, and slot hands the screen and sound to the port. **Hold MENU** to quit
  it: its last frame powers off into the cart, which ejects onto the shelf. slot's volume, brightness and blue light
  shortcuts, the lid and POWER keep working in a port.
- The **PortMaster** cart (shown on cards with 2 or more games) finds and installs ports over Wi-Fi; the ports it
  installs come onto the shelf with their labels. MENU → Shelf → **PortMaster Cart** hides it (On by default). Kid Mode
  hides it too.
- The first port played downloads the **ports runtime** once (~37 MB, Wi-Fi needed), on a progress page: **B** hides it
  while the download carries on. It is slot-pico's
  [v1.16.0.14 runtime](https://github.com/keeponjammin/slot-pico/releases/tag/v1.16.0.14) (SDL2, Python, PortMaster
  and their libraries; their licences and sources are on that release), checked against a built-in SHA-256, and goes
  in `BIOS/PORTS`.
- **Limits**: only 64-bit (aarch64) ports run; 32-bit (armhf) ones go back to the shelf. Godot ports ran in our tests;
  other runtimes PortMaster downloads (Mono, Java) are not tested yet. Tested on the RG35XXSP only. PortMaster's own
  list of supported handhelds does not include slot.
- If slot stops during a port (crash, power cut), the next boot ejects its cart and stops what was left running.

## [1.16.2-mod.2.0](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.2.0) (marghost fork)

Written by Claude Opus (AI), see the [Fork AI Disclosure](README.md#fork-ai-disclosure):

- **Check for Updates** (MENU → System) works again, for BaseOS only. It reads "(slot update disabled)" over
  "(BaseOS update enabled)": it offers BaseOS updates and never a slot update, which would replace this fork with the
  original slot. Tested from BaseOS 1.3.0 to 1.7.2 on the RG35XXSP. The original picks each BaseOS release for its own
  slot version, so a later BaseOS might expect a newer slot than this fork has.
- **Gamebit** → Customization → Boot Logo shows the `_modded` logo as the default, and its button reads
  **Use slot_modded logo**.
- To update, copy the release's `System/slot` and `System/web` folder: Gamebit's page is in `System/web`.

## [1.16.2-mod.1.0](https://github.com/marghost/slot_modded/releases/tag/v1.16.2-mod.1.0) (marghost fork)

Changes made in this fork since v1.7.0-mod.6.0 (2026-10-17). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- Merged the original slot's [1.16.2 release](https://github.com/slot-cfw/slot/releases/tag/v1.16.2). Its changes
  are listed under 1.8.0 to 1.16.2 below. 1.16 is the original's last line for the RG35XXSP and the other 4:3
  handhelds; its later releases are for the RG SP and the RG34XX family only.
- To update a card, copy the whole release folder, not only `slot`: 1.16.2 brings new cores and scripts. See
  [Update from an older slot or slot_modded](README.md#update-from-an-older-slot-or-slot_modded).
- **Check for Updates** (MENU → System) is greyed out and reads "(feature disabled)": the original's updater would
  replace this fork with the original slot.
- **Integer Scale** is gone: the original's **Scale** row (SP Frame, Integer, Fit) replaces it.
- The **Classic** bezels are gone: the original's Default bezel now has its own art for each Scale. The battery badge
  shows with any bezel on 4:3 screens (AGS-102, Default or your own), bottom-right, and hides under menus.
- Bezel files that older fork versions put on the card (`Bezels/GB/bezel_gb.png`, `Bezels/GBC/bezel_gbc.png` and
  the `bezels 640` folder) no longer fit the picture: delete them.
- **Favorite heart**: the original now marks favorites with a small heart in the label's corner. The fork keeps that
  spot and only swaps in its own pixel heart, drawn at 26x24. A `System/favorite.png` of your own is fitted into
  24x24 there. The fork no longer ships `System/favorite.png`: delete the copy an older version put on the card,
  unless you made it, or it shows slightly blurred. The banner when **Y** adds or removes a favorite is gone.
- The **Show / hide Favorites** row is gone.
- **Startup Screen** is now in MENU → Shelf, under Game Titles. **Last Used** is the original's own behaviour.
- **Shelf memory** is saved when you switch shelves, start a game, close the lid, power off or restart.
- **Button Cheat Sheet** now reads your button mapping from MENU → Controls: a key you remapped shows as remapped,
  and an action bound to nothing is left off. It covers the original's new controls (Cart Studio, selecting games,
  collections, the game menu) over five pages. It is in MENU after Controls, in the in-game menu after Settings, and
  on **START** in the save state switcher.
- The **Fullscreen menus** change is gone: the original now draws every screen at 640x480 on 4:3 screens.
- Battery badge, low-battery banners, standby, Keep FF Pitch, faster scrolling and the `_modded` boot logo and About
  badge work as before.
- README: new screenshots of this version, with the open-source games Wyrmhole by Quinn Painter and µCity by
  AntonioND.

## [v1.7.0-mod.6.0](https://github.com/marghost/slot_modded/releases/tag/v1.7.0-mod.6.0) (marghost fork)

Changes made in this fork since v1.7.0-mod.5.0 (2026-10-17). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- New **Integer Scale** for Game Boy and Game Boy Color on 4:3 screens such as the RG35XXSP
  ([slot #115](https://github.com/BrandonKowalski/slot/issues/115)): MENU → Screen → Game Boy / Game Boy Color →
  **Integer Scale**, or in game MENU → Settings → Screen. The game is drawn at exactly 3x (480x432) instead of 2.67x,
  so every pixel is the same size and the LCD3x and Grid shaders show their pattern as designed. Off by default, saved
  per console, hidden on 3:2 screens and for GBA. A game set to Stretch stays stretched.
- With Integer Scale on, the **Classic** bezel switches to a version whose window fits the 3x picture (the same
  mugwomp93 art, CC BY-SA 4.0). The other bezels can't line up with it, so the Bezel row offers only None and Classic,
  and a saved AGS-102, Default or card bezel shows as None until Integer Scale is off again.
- The battery badge shows with Integer Scale on too, bottom-right as before.
- README: the Classic GB/GBC screenshots now show real open-source games (Wyrmhole by Quinn Painter, µCity by
  AntonioND), each beside the same screen with Integer Scale on.

## [v1.7.0-mod.5.0](https://github.com/marghost/slot_modded/releases/tag/v1.7.0-mod.5.0) (marghost fork)

Changes made in this fork since v1.6.0-mod.4.0 (2026-10-15). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- Merged the original slot's [1.7.0 release](https://github.com/BrandonKowalski/slot/releases/tag/v1.7.0) (main at
  34ac380). Its changes are listed under 1.7.0 below.
- Merged the original slot's later work (main at e5b12ad, not released yet): holding POWER now powers off directly,
  Restart moved to **X** on the About page, game audio is resampled to 48 kHz with a cleaner filter, the lowest
  backlight step is brighter, a save made with the clock behind is still the newest, and the RG35XX-H is in the
  device list. Keep FF Pitch works as before.
- The Button Cheat Sheet's State Switcher page has a new line: **Hold POWER** → Power off.
- Bezels are now the original's, by Markus Maribu ([slot #77](https://github.com/BrandonKowalski/slot/issues/77)):
  MENU → Screen → Game Boy Advance, Game Boy Color or Game Boy → **Bezel**, with PNGs in `Bezels/GBA`, `Bezels/GB` and
  `Bezels/GBC`. The fork's own bezel code and its RG35XXSP-fitted bezels are gone. A `bezel_gb=shipped` or
  `bezel_gbc=shipped` saved by an older fork version now reads as the original's Default bezel.
- Startup Screen has a new first choice, **Last Used**, now the default: slot opens on the shelf and game you were on
  at power off, as the original 1.7.0 does. A choice you saved before is kept. Each shelf still opens on its own last
  game.
- New **Classic** bezels for Game Boy and Game Boy Color, made for 640x480 screens such as the RG35XXSP: the
  POWER light on the left, the GAME BOY or GAME BOY COLOR logo on the right, and a window that sits exactly on the
  game picture. They are the default on 4:3 screens; a card that already saved another bezel keeps it, so pick
  **Classic** once in MENU → Screen → Game Boy / Game Boy Color → **Bezel**. Adapted from mugwomp93's "Perfect DMG-EX"
  and "Perfect GBC" bezels, as collected in [knulli-bezels](https://github.com/chrizzo-hb/knulli-bezels) by
  chrizzo-hb (CC BY-SA 4.0, see `licenses/`).
- On 4:3 screens, GB and GBC bezels no longer leave black bars above and below the game: the original's Default
  bezel and your own PNGs are extended to the top and bottom of the screen.
- The battery badge shows again with every bezel (AGS-102, Classic, Default or your own), bottom-right. With the
  bezel set to None there is no badge.

## [v1.6.0-mod.4.0](https://github.com/marghost/slot_modded/releases/tag/v1.6.0-mod.4.0) (marghost fork)

Changes made in this fork since v1.6.0-mod.3.1 (2026-10-15). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- Merged the original slot's latest work (main at f62a4a7, not released yet): on 4:3 screens such as the RG35XXSP
  the shelves now fill the whole screen
  ([slot issue #91](https://github.com/BrandonKowalski/slot/issues/91)), MENU → General → **Show Titles** fades the
  shelf name into the selected game's name, Wallpaper Tint reads as a percentage, and RG34XX volume and brightness
  chords.
- Favorites now use the original's storage, from Samuel Alder's work
  ([slot #89](https://github.com/BrandonKowalski/slot/issues/89)): `Config/favorites.txt`. An existing
  `Config/favourites.txt` is moved in once and then removed. The heart, `System/favorite.png`, the Show/Hide row and
  the banner stay as before.
- Recents are now kept in `Config/recents.txt`. Recents saved by v1.6.0-mod.3.1 in `Config/slot.state` are moved
  there on the first save.
- On 4:3 screens such as the RG35XXSP, Settings, About, Date & Time and the Button Cheat Sheet now fill the whole
  screen, with no black strip under them.
- The Button Cheat Sheet has a new look that matches Settings: your wallpaper or theme behind it, each button in a
  white key cap, page dots, and the usual Page / Back hints. It looks the same in game.
- Settings: MENU → General → Favorites shows or hides the Favorites shelf (shown by default). Your favorites and
  hearts are kept while it is hidden.
- In a GB or GBC game, the bezel now stays until the in-game menu or the save state switcher actually opens, instead
  of flashing the GBA SP frame first.
- The save state switcher reads "START Button Help".
- Settings → About: the badge reads "_modded" and the full version (v1.6.0-mod.4.0) sits in the bottom-right corner.

## [v1.6.0-mod.3.1](https://github.com/marghost/slot_modded/releases/tag/v1.6.0-mod.3.1) (marghost fork)

Changes made in this fork since v1.6.0-mod.3 (2026-10-14). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- Merged the original slot's latest work (main at f63b009, not released yet): hand-drawn carts, slot and shelf by
  Markus Maribu with a light and a dark theme and wallpapers, a General settings page, an in-game menu on a tap of
  MENU, a Shader and a Color Correction row for each system, held directions repeating in menus, logs in a `Logs`
  folder, and the original's own Recents shelf.
- Recents is now the original's: kept in `Config/slot.state` and shown or hidden with MENU → General → Recents. An
  existing `Config/recents.txt` is moved in once, with Recents switched on, and then removed.
- Shelves now run Recents, Favorites, GBA, GB, GBC.
- Settings moved: Startup Screen is on the General page, Button Cheat Sheet sits above About, Keep FF Pitch is also on
  the in-game Gameplay page. The scrolling settings pages are gone, as every page now fits on the screen.
- The in-game menu has a Button Cheat Sheet row. The GB/GBC bezel and the battery badge step aside while the menu is
  open.
- Button Cheat Sheet: lists MENU (tap) for the in-game menu, and B closes it (the footer used to say hold MENU).
- Settings → About reads "_modded v3.1".

## [v1.6.0-mod.3](https://github.com/marghost/slot_modded/releases/tag/v1.6.0-mod.3) (marghost fork)

Changes made in this fork since v1.6.0-mod.2 (2026-10-13). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- Game Boy and Game Boy Color games show a bezel, on by default, with a set drawn for 640-wide screens such as the
  RG35XXSP, and the GBA SP frame steps aside for them. Settings: MENU → Screen → GB / GBC Bezels picks another PNG from the
  card's `bezels` folders, or None; a picked PNG that is missing falls back to the shipped bezel. (From
  [slot PR #77](https://github.com/BrandonKowalski/slot/pull/77) by Markus Maribu, not merged in the original yet.)
- New RG35XXSP versions of the GB and GBC bezels, whose window fits the game picture exactly, with no black gap.
  They are the default on 640-wide screens; Markus Maribu's originals stay selectable in GB / GBC Bezels.
- Each shelf (GBA, GB, GBC and Favorites) opens on the game it was left on, also after a restart.
- Holding Left or Right for about two seconds on a shelf of 60 games or more moves three carts a step. (Adapted from
  [stevolarn/slot](https://github.com/stevolarn/slot).)
- Fast scrolling no longer shows an empty shelf while the carts catch up.
- With a GB or GBC bezel up, the volume, brightness, rewind and fast-forward bars and the banners show inside the game
  window instead of under the bezel, and the save state switcher and link menu take the bezel away while they are open.
- Faster boot with big Game Boy libraries: a cart's shell is read when it is first drawn, not for every cart before the
  shelf appears. (Adapted from [slot PR #75](https://github.com/BrandonKowalski/slot/pull/75) by felipecpaiva.)
- The slot._modded boot logo is built into `slot`, so it no longer needs `System/bootlogo.bmp`. A logo at
  `Config/bootlogo.bmp` still replaces it.
- Settings → About shows the fork author's picture under the sticker, with "_modded v3" across it.

## [v1.6.0-mod.2](https://github.com/marghost/slot_modded/releases/tag/v1.6.0-mod.2) (marghost fork)

Changes made in this fork since v1.6.0-mod.1 (2026-10-13). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- Favorites: Y on the shelf adds or removes the selected game, and a pixel heart on the cart marks it on every shelf. A
  Favorites shelf after GBC (L1/R1) lists them A to Z, GBA, GB and GBC together; Y there removes a game. They are kept
  in `Config/favourites.txt`. The heart is `System/favorite.png`: put your own PNG there, or remove it for the built-in
  heart. (Adapted from [slot.advance](https://github.com/suprsomething/slot.advance) by suprsomething and
  [jgraving/slot](https://github.com/jgraving/slot) by jgraving.)
- Recents: a Recents shelf after Favorites holds the last 10 games started, newest first, and opens on the game just
  played. Kept in `Config/recents.txt`. (Adapted from slot.advance and jgraving/slot.)
- Startup Screen on the main settings page: the shelf slot opens on, GBA (default), GB, GBC, Favorites or Recents. An
  empty choice opens the next shelf with games. A game left in the slot still resumes at boot, and ejecting it goes back
  to the startup shelf when the game is on it.
- Keep FF Pitch on the Gameplay page: with Fast Forward Sound on, fast-forward sound keeps its normal pitch instead of
  going higher. (Adapted from [snowslots](https://github.com/chiyuki0325/snowslots) by chiyuki0325.)
- A "Battery Low" banner at 15% and again at 10%, once per discharge; charging resets both. (Adapted from slot.advance.)
- Standby: while the lid is shut, or after a tap of POWER, slot stops drawing until it wakes, to use less battery. The
  3-minute power-off is unchanged. (Adapted from slot.advance.)
- Settings pages with more than six rows scroll, and ▲ ▼ show when there are more rows above or below.
- A new boot logo: "slot." with "_modded" under it.
- The Button Cheat Sheet's carousel page lists Y (add / remove favorite), and L1/R1 now switch shelf.
- Includes the original slot's latest changes, not in a slot release yet: a 1 frame Run-Ahead setting for GBA games on
  mGBA, brightness steps on a curve so the lowest steps are dimmer, and steady frame rate while the sound is muted.

## [v1.6.0-mod.1](https://github.com/marghost/slot_modded/releases/tag/v1.6.0-mod.1) (marghost fork)

Changes made in this fork, on top of slot 1.6.0 (2026-10-12). Written by Claude Opus (AI), see the
[Fork AI Disclosure](README.md#fork-ai-disclosure):

- In game, on 4:3 screens (RG35XXSP), a battery gauge and the battery percentage stay on screen in the bottom-right
  corner, over the GBA SP bezel. A bolt appears while charging. The badge is half transparent, and the gauge fill goes
  from green to yellow to orange to red as the battery drains.
- A Button Cheat Sheet entry in the settings menu, between Date & Time and About, lists every button shortcut on four
  pages: carousel, in game, screen & sound, and the save state switcher. D-pad Left/Right or L1/R1 turn the pages; B or
  MENU goes back to the menu.
- START in the save state switcher opens the Button Cheat Sheet on its In Game page; B goes back to the switcher. Its
  bottom bar shows "START Help" left of "A Load", except while the undo hint is offered.
## [1.16.2](https://github.com/slot-cfw/slot/releases/tag/v1.16.2)

- A second button / chord can be assigned for MENU in Settings → Controls → Shortcuts. The default menu button will continue to work.

## [1.16.1](https://github.com/slot-cfw/slot/releases/tag/v1.16.1)

- The RG SP, RG 34XX and RG 34XXSP now get updates from slot's new release line, starting with 1.17.0. Every other device stays on 1.16.1, the last version for it.

## [1.16.0](https://github.com/slot-cfw/slot/releases/tag/v1.16.0)

- Carts with no label art now get their title handwritten on the plastic in black or white marker.
- Link play works with Kid Mode. When you host a game that's on a kid's card, an invite pops up on their screen with your nickname and the game.
- Nickname is a new setting, the name other players see when you host a link.
- Link messages are clearer, and say what to do next.
- Frame Blending runs on the GPU under every core, so Ghosting now works on gpSP and Gambatte too, not just mGBA. (@pvaibhav)
- Overlays: drop a `.png` into `Overlays/GBA`, `Overlays/GBC` or `Overlays/GB` and pick it in the Overlay row of that system's Screen page. A `_tile.png` repeats across the game, any other overlay covers the whole screen. No overlays are included with slot.
- Sound plays through a USB-C audio adapter when one is plugged in. (@machomano11)
- The Turbo Buttons setting is gone. To turn turbo off, clear Turbo A and Turbo B in Settings → Controls.
- A screenshot thumbnail that was still loading when you left the gallery now shows when you come back. (@ErioGH)

## [1.15.3](https://github.com/slot-cfw/slot/releases/tag/v1.15.3)

- Auto Load State was split into two rows: Resume on Insert and Resume on Power On. Having these two behaviors split allows for all the combinations that y'all have requested.
- The Shelf wallpaper option is now called Per Shelf. A shelf or collection without its own file shows `Default.png` from `Wallpapers/`, or a black background if there isn't one.
- With Wallpaper set to Per Shelf, a collection without its own wallpaper no longer shows `Favorites.png`.
- slot's bundled wallpapers are now seeded as `Slot.png` and `Slot Blur.png` in `Wallpapers/`, so you can delete them like any other wallpaper. Random and Per Shelf no longer fall back to slot's bundled wallpaper.
- Battery Display in Settings → System shows the battery as an icon, a percentage or both. The settings menu is regrouped.
- Changing Wallpaper Tint now shows the shelf for a moment with the new tint.
- The settings menu on the shelf now shows the battery and clock in the top corners, like the in-game menu.

## [1.15.2](https://github.com/slot-cfw/slot/releases/tag/v1.15.2)

- Load State on Insert is now Auto Load State, with a new Power On option. Carts you insert start fresh, but powering on still picks up the game you were playing. On and Off are now Always and Never. Save State on Eject is now Eject Save State.
- With Wallpaper set to None, Cart Studio's cutting mat now slides in once instead of appearing twice.

## [1.15.1](https://github.com/slot-cfw/slot/releases/tag/v1.15.1)

- With Game Titles on, the game's title now fades out instead of staying on top when editing a collection.

## [1.15.0](https://github.com/slot-cfw/slot/releases/tag/v1.15.0)

- Collections let you group games across systems. Hold Y on a game to add it to one, or hold SELECT to pick several and press START. Collections stack behind Favorites on L2 / R2, or set Settings → Shelf Mode to Collections to give each its own spot in the row. On a collection, hold Y to take a game out, press X to move a game, and hold X to move the whole collection.
- Game Boy Advance Video now sits behind Game Boy Advance. Press L2 / R2 on the GBA shelf to switch between them, and slot comes back to the one you used last.
- Kid Mode is a new setting in Settings → General. It locks down slot so a kid can only pick a game and play it.
- GBA games with a clock on the cart, like Boktai and Pokémon Ruby, Sapphire and Emerald, now read the time in your city instead of UTC.
- Rumble works in Gambatte, for Game Boy carts with a motor like Pokémon Pinball.
- ROMs with a space or a dot at the end of the name, like `Super Mario Land .gb`, are renamed at boot. Their saves, labels, favorites and collections are also renamed. These filenames were causing issues with save state folder creation and fired off the scary red banner.
- slot.local now answers alongside the BaseOS hostname, and slot uses BaseOS's network time instead of its own. The Gamebit receipt prints the name the device answers to, and A skips the print.
- The LCD3x shader is now called LCD. On 4:3 devices it draws its stripes to fit the screen, so they no longer band and shimmer at GBA's 2.67x. 3:2 devices keep LCD3x as it was.
- A GBA game and a Game Boy game with the same name now each keep their own core, and START opens the right board for each.
- Pikachu talks again in Pokémon Yellow, on both Gambatte and mGBA. The Game Boy pop fix in 1.14.0 had silenced his voice.
- The no-network notice fits on screen.

## [1.14.0](https://github.com/slot-cfw/slot/releases/tag/v1.14.0)

- Gambatte is a new core for Game Boy and Game Boy Color, and the default on new cards. Existing cards stay on mGBA. Press START on a Game Boy cart to switch cores. Saves and the clock carry over between them.
- Game Boy and Game Boy Color audio no longer pops going into and out of silence, on both Gambatte and mGBA.
- Brightness has six new software steps below the lowest backlight level.
- Press X on the shelf to take a game off Recents. It can be rebound under Settings → Controls → Shelf as Remove Recent.
- Large shelves scroll more smoothly. slot keeps an index of ROM headers and a faster label cache, so moving along the shelf no longer reads ROMs or source labels. Existing label caches are converted, not redrawn.
- slot keeps a log of the last five link attempts in `Logs/slotlink.log`.

## [1.13.0](https://github.com/slot-cfw/slot/releases/tag/v1.13.0)

- OTA Updater: Open the menu on the shelf and pick Network → Check for Updates. It checks if there is a new release of slot or BaseOS.
- Network is a new menu for Wi-Fi. It lists your saved networks, with Scan for Networks at the bottom to join a new one. A network that rejects your password offers to try another, and isn't saved.
- Gamebit is a web UI for managing the card over Wi-Fi. Start it from Network, then go to `slot.local` and enter the pin or scan the QR code. You can add and remove games, saves, labels, guides, BIOS files and the boot logo, and browse the card's files.
- On device Cart Studio where art can be fetched over Wi-Fi. Fetch Missing Art on the Network page gets labels for every game without one.
- Set Automatically is a new row in Date & Time when Wi-Fi is set up. It keeps the clock right from network time.
- `Shelf` is a new Wallpaper option that follows the shelf you're on.
- slot now loads RetroArch's compressed saves.
- Guides can wrap to the screen. Press X to turn it on, and each guide remembers its place, size and wrap setting.
- Shimmerless shader is hidden for GBA on 3:2 screens as it has no effect.

## [1.12.0](https://github.com/slot-cfw/slot/releases/tag/v1.12.0)

- Boktai's solar sensor works on mGBA. The sun follows the clock: none at night, brightest at noon. Sunlight Up and Sunlight Down are new shortcuts to set it by hand for the current session.
- Shimmerless is a new shader on every system. It keeps pixels sharp and gives each one the same width, so the picture doesn't shimmer as it scrolls when the screen isn't a whole multiple of the game.
- Saturation and Contrast are new rows in Settings → Screen → General and on the in-game Screen page. Both go from Off to 9 and apply to the whole screen.
- A bezel can be made for one Scale by ending its name with `_spscreen`, `_integer` or `_fit`. It only shows under Bezel while that Scale is picked, and changing Scale switches to the version with the same name.
- A bezel that's solid from just under the game to the bottom edge, like AGS-102, now puts the game at the top of the screen on 640×480 devices, for GBA, Game Boy and Game Boy Color.
- The Default Game Boy Color bezel in Fit on 640×480 devices shows just the power light, without the cut-off POWER label beside it.
- Reset Game is a new shortcut that starts the game over from power on.
- Game guides: put a `.txt` with the game's name in `Guides/GBA`, `Guides/GB` or `Guides/GBC`, and Guide shows up in the in-game menu.
- Game Boy and Game Boy Color games on mGBA no longer flash a frame of stray tiles and sprites when the screen comes back on, as in Pokémon Pinball when the ball moves between the top and bottom of the table.
- Frame Blending's LCD Ghosting is now called Ghosting, and the Fast Forward Toggle shortcut is now FF Toggle, so both fit on 640×480 screens. A long button combo is drawn smaller instead of running into its row's name.

## [1.11.0](https://github.com/slot-cfw/slot/releases/tag/v1.11.0)

- Headphones no longer buzz a few seconds after the sound stops. slot keeps the audio device open while headphones are in.
- slot leaves the CPU at its full fixed speed again, as it did in 1.9.0. `schedutil` will have to be revisited.
- Fast Forward Toggle is a new shortcut. One press turns fast-forward on and the next turns it off. It's unbound by default.
- Fast Forward has a 1.5x speed, for games where 2x is too fast.

## [1.10.0](https://github.com/slot-cfw/slot/releases/tag/v1.10.0)

- Screenshots: Press SELECT + X while you play. Once you take one, you can pick Screenshots in the in-game menu to view them. They're saved as `.png` in `Screenshots/`.
- Scale, a new row on each system's Screen page, sets how big the picture is.
- Stretch, on the Game Boy and Game Boy Color Screen pages, sets how far L1 stretches: Classic, matching GBA SP behavior of only widening, or Full Screen.
- The Default Game Boy and Game Boy Color bezels have additional versions that fit the Integer and Fit modes.
- Frame Blending can be toggled on each system's Screen page. This smooths games that flicker sprites every other frame. Mix blends each frame with the last; LCD Ghosting, on mGBA only, leaves a fading trail like the original screens.
- Date & Time takes a city instead of an offset from UTC, and moves the clock for daylight saving on its own. A new Clock row allows you to pick 24-hour or 12-hour time.
- Game Boy Advance Video carts get their own shelf when placed in `Games/GBAV`. Game Boy Player support is disabled for this shelf.
- Removed the last brightness step that turned the backlight completely off.
- Powering off or restarting closes the audio device first.
- The jumped-to letter on the shelf is drawn at the title size.

## [1.9.0](https://github.com/slot-cfw/slot/releases/tag/v1.9.0)

- mGBA no longer crashes on an empty resume state, which a card repair can leave behind. Booting with that cart in the slot crashed slot every time.
- Saves, states, settings and slot's log reach the card as soon as they are written, not up to 30 seconds later. That shrinks the window in which pressing reset or the battery dying can leave the card read-only.
- A game's own save is written to the card every minute while it plays. The resume state is written every 5 minutes instead of every minute.
- If a game takes slot down while it loads, slot starts on the shelf next time instead of loading it again.
- A core that stops answering no longer freezes slot. Saving waits at most 2 seconds for it, and ejecting at most 10 before slot restarts.
- Caching New Labels no longer stays up forever on a label it cannot read. After 20 seconds without progress the shelf comes up, and a label that crashes its decoder is skipped.
- GBA can use your own bezels on 640x480 devices. Add .png files to `Bezels/GBA` and pick one in Settings > Screen > Game Boy Advance > Bezel. On 720x480 devices a GBA game fills the screen, so there is no bezel.
- A card repair no longer hangs on a card too damaged to check. Each step is given up on after a time limit, the repair reports that it failed, and the device restarts.
- For 30 seconds after a save or a load, the in-game menu now offers Undo Save or Undo Load under Resume. This option is also accessible with X on the state switcher screen.

## [1.8.1](https://github.com/slot-cfw/slot/releases/tag/v1.8.1)

- Game Boy games on an MBC2 cartridge, such as Kirby's Pinball Land, no longer freeze after the boot screen. mGBA crashed on the first read of their save RAM; slot now builds it with upstream's fix.
- Load State on Insert, a new row on the Gameplay page, decides whether putting a cart in, or booting with one in the slot, loads its state. Auto Save on Eject is renamed Save State on Eject and only decides whether ejecting saves one.
- Holding Up or Down to jump through the shelf a letter at a time no longer empties the shelf.
- The BaseOS startup sound plays again. slot no longer takes the speaker while it boots, only once it has something to play.
- Save states and rewind are smaller: slot no longer keeps the extra space mGBA sets aside before a game finds its save chip. Metroid Fusion's states drop from 528 KB to 430 KB.
- Fast Forward can be set to Off, so holding it does nothing.

## [1.8.0](https://github.com/slot-cfw/slot/releases/tag/v1.8.0)

- Controls are remappable. Split between three categories: In-Game buttons, Shortcuts, Shelf keys. All three are global.
- The in-game menu and the shelf menu share the carousel footer, with button art legends that follow the light and dark themes. (@MarkusMaribu)
- Game audio plays at 48 kHz through a filtered resampler, so high frequencies no longer fold back as grit. mGBA benefits most.
- When the SD card turns read-only, SELECT + START repairs it: slot steps aside, checks FAT32 or exFAT, and restarts.
- Power off, including the shutdown after the lid has been closed for 3 minutes, no longer hangs on a black screen: the Wi-Fi driver is unloaded first, as Restart already does.
- If slot stops responding with the lid closed, a separate watcher powers off a minute after the Lid Off time.
- Run-Ahead is removed. It scrambled saves in games with a 128 KB flash chip, such as Super Mario Advance 4. May revisit in the future.
- Turbo A and Turbo B have their own rows on the In-Game controls page and can be moved off X and Y.
- Shortcuts and shelf keys take any two buttons held together, such as L1+R1. In a game the first button still reaches the game at once; the second fires the shortcut. SELECT, START and MENU only work as the first button.
- Setting a control that something else already uses shows a warning naming it, such as "Same as Fast Forward", and marks both rows with a warning triangle.
- Loading a state while a game is saving to a 128 KB flash chip no longer writes the save into the wrong half of the chip.
- The cart insertion animation no longer stutters, and a large ROM still loading after the cart seats powers the screen on to a blank panel that brightens until the game appears.
- On Anbernics with a left stick, the stick works as the D-pad. Left Stick as D-Pad on the Gameplay page turns it off.
- `Labels/`, `Wallpapers/` and `Bezels/` each hold a `README.txt` with the sizes and formats they take, and the site's Shelf questions cover them too.
- On 640x480 devices a 640x480 wallpaper and a 640x480 bezel now show pixel for pixel. Both used to be scaled to 720x480 first. Bezels, including the default Game Boy and Game Boy Color ones, now reach the top and bottom of the screen.
- Brightness and Blue Light have their own rows: Settings → Screen → General on the shelf, and at the end of the in-game Screen page.
- One Palette row on the Game Boy screen page replaces the Palettes switch: Auto, then mGBA's 48 palettes. Every choice changes a running game at once, including Grayscale for plain monochrome, and SELECT + L2 / R2 step through the same list.
- slot no longer writes a full memory dump to the SD card when it crashes. The last 5 crash logs are kept.
- Power off and Restart write everything to the card before unloading the Wi-Fi driver, and give the driver 5 seconds, so a driver that hangs can no longer leave unsaved data behind.
- The resume state is not rewritten when nothing changed, and files a power cut left half-written are cleaned up at boot.
- The boot partition is only opened for writing when the boot logo changes.
- The card repair waits for a charge below 20% battery, and runs fsck until the card comes back clean instead of reporting a card it fixed as failed.
- The red card alarm no longer clears when an unrelated write succeeds, and a failed save state raises it too.
- Deleting a save state asks first: Y opens the question, X deletes and B keeps it.

## [1.7.0](https://github.com/slot-cfw/slot/releases/tag/v1.7.0)

- The slot, carts and shelf now have a skeuomorphic effect, with light and dark themes and bundled wallpapers. Huge thanks to Markus for this amazing work! (@MarkusMaribu)
- An in-game menu: tap MENU to pause the game behind it. A double tap still goes straight to States.
- Favorites: Y stars a cart onto its own shelf. (@diluno)
- A Recents shelf of the last 10 games, switched on from Settings -> General.
- slot remembers the shelf and cart at power off and boots back onto them.
- Per-platform bezels. Markus again! (@MarkusMaribu)
- On 4:3 panels the shelf fills the screen. (@diluno)
- Game Titles on the General page fades the shelf name into the selected game's name.
- A 1 frame run-ahead setting for GBA games on mGBA. (@454135431515)
- Wallpaper Tint darkens your own wallpaper on the shelf.
- GBA, GB and GBC each get their own Shader and Color Correction rows. (@paulocoe-creator)
- LCD3x is offered for GB and GBC games. (@paulocoe-creator)
- Game Boy stretch now properly only widens the picture.
- The backlight steps follow a curve, so the low-end goes dimmer. (@flo333)
- Holding a direction repeats it in menus, the clock and the shelf letter jump, but never in play.
- RG 34XX uses its own chords for brightness and the menu display. (@paulocoe-creator)
- The RG 28XX picture is turned the way BaseOS says.
- Restart no longer hangs on a black screen: the WiFi driver is unloaded first.
- Muted play keeps its frame rate. (@flo333)
- Fast-forward no longer stutters on frames that take longer than average.
- gpSP no longer crashes when a crowded boot left its JIT cache unmapped.
- Core options follow the platform that is playing.
- Card logs moved into a `Logs` folder, and the session log rotates. Card alarms are logged too.

## [1.6.0](https://github.com/slot-cfw/slot/releases/tag/v1.6.0)

- Runs on the RG 28XX: its panel is mounted portrait, so slot turns the picture onto it. (@GamerAnim)
- Pokémon Pinball: Ruby & Sapphire rumble. mGBA now sees the game's Game Boy Player check. You still need to turn rumble on in game settings.
- A red alarm shows when the SD card turns read-only or a save fails to write.
- A new shortcut for mute: SELECT + VOL+ / VOL-. The 34XX has a fake volume wheel so VOL+ + VOL- isn't possible.
- Game Boy cartridge clocks are kept in the .sav.
- The GBA cartridge clock keeps running on gpSP while the game is off.
- Large libraries now should boot faster, and the first frame shows sooner.
- Games start faster: resting on a cart reads its ROM ahead, so big ROMs no longer wait on the SD card when you insert them.
- Wallpapers are dealt from a shuffled deck, so none repeats until all have shown.
- PNG art is turned the way its EXIF orientation tag says.
- When slot crashes it logs where, and keeps that run's log in `crash/` to attach to a bug report.
- The BaseOS startup sound no longer leaves slot silent.
- A user defined `Config/bootlogo.bmp` will take precedence over the shipped one.
- Cart shell, core and video mode files are now `.txt` instead of `.ini`, so Chrome on Windows opens them. slot renames them on first boot.
- The grid shader's lines stay even on the RG 34XX and at fractional scales, and the dot shader no longer darkens a white screen as much.

## [1.5.0](https://github.com/slot-cfw/slot/releases/tag/v1.5.0)

- Rumble regression fixed.
- The boot logo is built to the size of the one BaseOS installed, so it fits every panel instead of only 720x480.
- Runs on the RG 35XXSP: the picture fills the 4:3 screen's width and a GBA SP bezel sits underneath while a game plays.
- Screen shaders chosen per platform: Off, LCD3x, Grid or Dot for GBA, and Off, Grid or Simpletex for Game Boy and Game Boy Color.
- SELECT + B / A in game steps back and forth through the screen shaders. A game's own soft reset that holds SELECT with A or B no longer reaches it; hold A on the carousel to start a game fresh instead.
- New settings: auto save on eject, turbo buttons and rewind can each be switched off.
- Settings are grouped into Screen and Gameplay pages, and every value wraps from the last choice to the first.
- Label art is cached on the card, so the shelf no longer stutters building cart faces. New labels are cached once at boot behind a Caching New Labels screen.
- Named palettes for Game Boy games: turn on GB Palettes in the Screen settings, then SELECT + L2 / R2 in game steps back and forth through mGBA's 48 palettes.
- The speaker no longer buzzes while nothing is playing. slot lets go of the audio device after 3 seconds of silence and takes it back when sound starts. Thanks to flo333 for finding it.

## [1.4.0](https://github.com/slot-cfw/slot/releases/tag/v1.4.0)

- The volume bar shows a headphones icon while they are plugged in.
- Speaker and headphones keep their own volume and mute, and switch the moment you plug / unplug.
- Settings moved from `System/` to a new `Config/` folder, so replacing `System/` on update no longer resets them. slot moves them on first boot.
- The quick menu and power menu wrap from the last item to the first, and back.

## [1.3.0](https://github.com/slot-cfw/slot/releases/tag/v1.3.0)

- The SP boots to a slot logo instead of BaseOS's. slot installs `System/bootlogo.bmp` on first run and keeps the original as `bootlogo.baseos.bmp`.

## [1.2.2](https://github.com/slot-cfw/slot/releases/tag/v1.2.2)

- Fix for hitch in games caused by autosave. The autosave now writes to the card in the background.

## [1.2.1](https://github.com/slot-cfw/slot/releases/tag/v1.2.1)

- Shell colors from Cart Studio now apply to games with accented names.
- Clear GBA carts no longer show their circuit board above the label.

## [1.2.0](https://github.com/slot-cfw/slot/releases/tag/v1.2.0)

- Hold X for turbo A and Y for turbo B.
- Carts on the shelf are larger, and shrink into the slot as they go in.
- Carts are drawn at their real proportions, so full label scans fit without cropping.
- Jumping a letter with Up or Down shows the letter in the slot.
- Saves now stick for games whose save is smaller than the core first reports, such as Golden Sun on mGBA.
- The seated cart no longer shows through the slot as a game starts.
- SELECT reaches the game as soon as it can no longer be the start of a shortcut.

## [1.1.0](https://github.com/slot-cfw/slot/releases/tag/v1.1.0)

- Fast-forward runs several game frames per refresh, so it is properly fast, and rewind no longer records while fast forwarding.
- The About label credits BaseOS.

## [1.0.0](https://github.com/slot-cfw/slot/releases/tag/v1.0.0)

- Game Boy and Game Boy Color, each on its own shelf. L1 and R1 switch shelves, and carts are drawn at their own size in their own plastics.
- Two cores, mGBA and gpSP. Press START on a cart to open it and swap the chip.
- Link play between two RG SPs over WiFi: the link cable and the Wireless Adapter for Pokémon trades and Advance Wars, mGBA's link mode for Mario Kart, and Game Boy link for Tetris.
- A quick menu on the shelf for fast forward speed and sound, rumble, color correction, the date and time, and About.
- Game Boy games stretch to fill the screen with L1 and go back with R1.
- The real BIOS boot animation plays when the card has one.
- Per-cart shell colors, set in `cart_shell.ini`.
- Up and Down jump through the shelf a letter at a time.
- Your own folder layout on the card is kept, and slot runs on upstream BaseOS.

## [0.1.1](https://github.com/slot-cfw/slot/releases/tag/v0.1.1)

- The game holds still behind the power menu.
- Rewind records at every speed and replays exactly what happened.

## [0.1.0](https://github.com/slot-cfw/slot/releases/tag/v0.1.0)

- First release: a GBA-only shelf of cartridges with an insert scrape and clunk.
- The game in the slot resumes on the next boot. Closing the lid sleeps and saves.
- Save states with a switcher, rewind, fast-forward, brightness, blue light and volume.
- A power menu on a held POWER, and an About label.

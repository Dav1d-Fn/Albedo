# Companion API

Small HTTP service on the gaming PC. It knows which games and programs are installed there and
turns a chosen one into a Sunshine app, so the launcher on the Deck can add and remove games
without anybody editing `apps.json` by hand.

- Runs inside Albedo Companion (window or tray, `--headless` without a desktop) next to Sunshine,
  port **47995**, plain HTTP + JSON.
- Only answers requests from the home network and Tailscale (private IPv4 ranges, `100.64.0.0/10`,
  loopback). No token: the companion never runs commands sent by the client, it only adds
  entries it discovered itself.
- Talks to Sunshine through Sunshine's own web API (`https://localhost:47990/api/apps`, Basic Auth
  from the companion's config file), not by editing `apps.json`.
- All texts the launcher shows (names, groups, errors) come as they should be displayed, in the language of the
  request's `Accept-Language` header: German if `de` comes before `en`, otherwise English. The launcher sends
  its UI language; the phone upload page follows the phone browser.

## Endpoints

### `GET /api/health`

```json
{ "name": "albedo-companion", "version": "0.1.0", "apiVersion": 1, "host": "fedora" }
```

`apiVersion` goes up only when a change breaks existing clients (a field or endpoint removed or
changed), not for additions. The Deck has the same number (`LauncherApp.companionApiVersion`) and
warns when they differ, saying which side to update. Companions from before the field count as 1.

### `GET /api/update`

Version of the running program and its self-update (Albedo Companion checks its signed GitHub
release at start and every 6 hours, see the README's self-update section):

```json
{
  "version": "0.1.0",
  "apiVersion": 1,
  "state": "available",
  "available": { "version": "0.2.0", "notes": "Albedo v0.2.0", "goesBack": false },
  "progress": null,
  "message": "",
  "betaUpdates": false
}
```

`betaUpdates`: the update channel, true = Beta; missing with `--headless` and in older companions.

`state`: `idle` (up to date), `available`, `postponed` (install requested while Sunshine runs a
game; starts by itself once `currentgame` is 0), `downloading` (`progress`: `{ "downloaded", "total" }`
bytes, `total` may be null), `installing`, `restarting`, `failed` (`message` says why; the old
AppImage stays) or `unsupported` (`--headless`, `tauri dev`; `message` says to rerun the
installer). `goesBack` is true for an older release,
offered when a beta is installed and the update channel is Release. Companions from before this
endpoint answer 404.

### `POST /api/update`

No body. Installs the update `GET /api/update` reported: only ever the release the updater's own
endpoint (`latest-companion.json` of the chosen update channel) names, verified with the
project's signing key; nothing from the request decides what is installed. The AppImage is
replaced at its path (`~/Applications/Albedo-Companion-x86_64.AppImage`) and the app starts again
in the tray, so the API is gone for a few seconds. Same access rule as every endpoint (home
network, Tailscale, loopback).

`202` with the status above; poll `GET /api/update` until it fails to answer, then until a new
`version` answers. `409` when there is nothing to install, `501` without self-update
(`--headless`).

### `POST /api/apps/close`

No body. Ends whatever Sunshine runs, including the undo steps (the monitors go back). For the Android
app, because Moonlight for Android lets no other app quit a session. `204`, also when nothing runs;
`502` when Sunshine refuses or has no login stored.

### `PUT /api/update-channel`

`{ "beta": true }` switches this program's update channel to Beta, `false` back to Release (stored in
`~/.config/albedo-companion/update-channel`). It only picks one of the project's two channels and
installs nothing. `200` with the status above; the new channel is checked in the background, so poll
`GET /api/update` for its offer. `400` without `beta`, `409` while an install runs or waits for a
game to end, `501` without self-update (`--headless`).

### `GET /api/library`

Everything that can be added, sorted by group, then name.

```json
{
  "entries":
  [
    { "id": "preset:desktop-auto", "name": "Desktop", "group": "Voreinstellungen", "hasCover": true, "inSunshine": true },
    { "id": "preset:desktop-plain", "name": "Desktop (no display switch)", "group": "Voreinstellungen", "hasCover": true, "inSunshine": true },
    { "id": "preset:big-picture", "name": "Steam Big Picture", "group": "Voreinstellungen", "hasCover": true, "inSunshine": false },
    { "id": "steam:1245620", "name": "ELDEN RING", "group": "Steam", "hasCover": true, "hasHero": true, "screenshotCount": 3, "inSunshine": false },
    { "id": "shortcut:2777831780", "name": "The Legend of Zelda: Tears of the Kingdom", "group": "Emulation", "hasCover": true, "hasHero": true, "screenshotCount": 0, "inSunshine": false },
    { "id": "heroic:Crow", "name": "Dead Island 2", "group": "Heroic", "hasCover": true, "inSunshine": false },
    { "id": "lutris:black-desert-online", "name": "Black Desert Online", "group": "Lutris", "hasCover": false, "inSunshine": false },
    { "id": "prism:26.3 Modpack Test", "name": "Minecraft 26.3 Modpack Test", "group": "Minecraft", "hasCover": true, "inSunshine": true },
    { "id": "desktop:org.kde.dolphin", "name": "Dolphin", "group": "Programme", "hasCover": true, "coverIsIcon": true, "inSunshine": false }
  ],
  "sunshineProblem": null
}
```

- `id` is stable: `<source>:<source id>`. Sources: `preset`, `steam`, `shortcut`, `heroic`, `lutris`, `prism`, `desktop`.
- Groups in this order: Voreinstellungen, Steam, Nicht-Steam, Emulation, Heroic, Lutris, Minecraft, Programme.
- `shortcut`: non-Steam games added to Steam (`userdata/*/config/shortcuts.vdf`, id = Steam's 32-bit shortcut appid).
  Group "Emulation" when the launch line points into `~/Emulation/` or the program is a known emulator
  (EmuDeck, RetroArch, Eden, Cemu, melonDS …), otherwise "Nicht-Steam". Cover/hero from Steam's custom
  artwork in `config/grid/` (`<appid>p.png`, `<appid>_hero.png`). The same name twice gets the system
  from the Steam tag appended ("… (Nintendo Switch)"). Shortcuts that start Prism are skipped (the
  `prism` source has them). Sunshine start: native programs run directly as `cmd`
  (`env -C <StartDir> VAR=value <exe> <options>`, so Sunshine waits on the game and ends it with the
  stream, no Steam needed); Windows `.exe` start detached via `steam steam://rungameid/<64-bit id>`
  because they need Steam's Proton setup.
- `coverIsIcon`: there is no real cover, `/api/cover` (and the cover Sunshine gets) is a card made
  from the program's icon with its name below. So far for `desktop` entries: `Icon=` of the .desktop
  file, looked up in the KDE icon theme and the themes it inherits, then hicolor, then
  `/usr/share/pixmaps` (flatpak exports included). A cover set by hand still wins.
- `inSunshine`: a Sunshine app created from this entry exists (the companion recognises its own apps,
  e.g. by a marker in the app entry, and matches the old hand-made ones by name where it can).
- `sunshineProblem`: `null` when the companion can reach Sunshine with its login, otherwise the
  reason in the request language (e.g. "The PC companion has no Sunshine login", "Sunshine login wrong"). Adding/removing
  cannot work then; the launcher should say so before the user presses A, not only after.
- `hasHero`: a wide title picture exists (`GET /api/hero/<id>`). Steam: `library_hero.jpg`,
  Heroic: `art_cover`. Not in the example lines above means `false`; every entry has both fields.
- `hasLogo`: a transparent logo exists (`GET /api/logo/<id>`). Steam: `logo.png`, non-Steam:
  `grid/<appid>_logo.png`, Heroic: `art_logo`.
- `hasCover`/`hasHero`/`hasLogo` include the user's overrides (see "Pictures per entry").
- `customArt`: the kinds with an override, e.g. `["hero"]`; empty when every picture is automatic.
  A hero override is what the launcher shows behind the menu, whatever backdrop kind is chosen.
- `system`: for "Emulation" entries the emulated system from the EmuDeck/Steam ROM Manager tag
  (e.g. `"Nintendo 64"`), otherwise `null`. The launcher picks the libretro thumbnails by it.
- `detectedGroup`: the group the detection picked. `group` differs from it when the user changed the
  group (`customGroup: true`, see `PUT /api/group`); own groups sort after the built-in ones, alphabetically.
- `screenshotCount`: Steam screenshots of all Steam accounts on the PC (`GET /api/screenshot/<id>/<index>`),
  `0` for everything else. A new screenshot shifts the indices, so reload the library to see it.
- Not listed: tools like Proton, Steam Linux Runtime, Steamworks Redist, Wallpaper Engine, VR-only games.

### `GET /api/apps`

The apps Sunshine offers right now (names, in Sunshine's order). The launcher's game list comes
from here: `moonlight list` on the Deck only prints Moonlight's cache, which refreshes inside the
Moonlight UI, so newly added games would be missing.

```json
{ "apps": ["Desktop", "Desktop (no display switch)", "ELDEN RING"] }
```

`502` with the reason in the request language (e.g. "The PC companion has no Sunshine login") when Sunshine cannot be asked;
the launcher then falls back to `moonlight list`.

### `GET /api/display-modes`

The routes this PC can show a stream on, with the modes of their outputs (from the display backend,
KDE: `kscreen-doctor -j`, 20 s time limit because KWin sometimes hangs; GNOME: mutter's
`org.gnome.Mutter.DisplayConfig.GetCurrentState` through `busctl`). When a client connects,
`sunshine-match-client` switches the profile's route to the closest mode
(`companion/src/display_mode_chooser.rs`: exact size, else same aspect ratio, else the largest
that fits; then the closest refresh rate; the main monitor only switches to an exact or
same-aspect mode and otherwise keeps its own), so the launcher shows what the PC will really use.
Switching runs in steps (stream output on, wait until the desktop reports it, then the others off;
restore the other way round) with 10–15 s limits and a rollback to the saved layout when a step
fails. On KDE `xwaylandvideobridge` is paused around the switch. GNOME (`"backend": "gnome"`) sets
the whole layout per step with `ApplyMonitorsConfig` (method temporary), so each step is a full
configuration: current layout plus the stream output docked on the right, then the stream output alone.
A saved layout that is still there
when the next stream starts is kept (it is the real desktop, the screen shows a switched one), and
`albedo-companion display --recover-stale` (login: systemd user unit `albedo-display-recovery.service`
and the tray app's start) puts it back if it was saved before this login started (start of the
user's KWin or gnome-shell, else boot time; a layout saved later always belongs to a stream of this login) and Sunshine's `serverinfo` reports no running app
(`currentgame` 0, or Sunshine still unreachable after 2 min). Prep, undo and that check hold
`~/.local/state/albedo-display.lock` while they change the layout. A monitor kept on in DDC standby
keeps that standby through a reboot, so the standby lists its connector in
`~/.local/state/albedo-monitor-standby` (a successful wake removes it) and the same login check wakes
every monitor listed there.

```json
{
  "backend": "kde",
  "defaultTarget": "virtual",
  "routes": [
    { "target": "virtual", "output": "DP-3", "connected": true, "canAddModes": true,
      "modes": [{ "width": 1280, "height": 800, "refreshRate": 90 }] },
    { "target": "dummy", "output": "HDMI-A-1", "connected": true, "canAddModes": false, "modes": [] },
    { "target": "main", "output": "DP-2", "connected": true, "canAddModes": false, "modes": [] }
  ],
  "output": "DP-3",
  "modes": [{ "width": 1280, "height": 800, "refreshRate": 90 }]
}
```

`setup` holds the connectors of the config file as they are (`null` = not set; `main` `null` =
the desktop's primary monitor). `outputs` lists every connector the desktop reports, with or
without monitor (Albedo Companion picks the dummy plug and the main monitor from it):

```json
"setup": { "virtual": "DP-3", "dummy": "HDMI-A-1", "main": null },
"outputs": [{ "name": "DP-2", "connected": true, "enabled": true, "primary": true, "modes": [ … ] }]
```

`virtual` and `dummy` are there when `~/.config/sunshine-match-client.conf` has `VIRTUAL_OUTPUT=…`
/ `DUMMY_OUTPUT=…` (written by `pc-setup/install.sh`), `main` is the primary monitor (or
`MAIN_OUTPUT=…`). `defaultTarget` is what `auto` means: virtual, else dummy, else `none`. `output`
and `modes` repeat the default route for launchers from before the routes (empty without one).
Refresh rates are rounded. `502` when there is no display backend for this desktop or it fails.

### `PUT /api/display-setup`

Body `{ "dummy": "HDMI-A-1", "main": null }`: the dummy plug's connector and the main monitor,
saved as `DUMMY_OUTPUT` / `MAIN_OUTPUT` in `~/.config/sunshine-match-client.conf`; every other
line stays. `null` removes the key (no dummy plug / the primary monitor), a field left out stays
as it is. Only connectors the desktop reports are taken, and not the virtual connector's (`400`).
The virtual connector itself needs root and is set up with `pc-setup/install.sh --virtual-monitor`
(removed with `--remove-virtual-monitor`). `"keepMain": false` writes `KEEP_MAIN_MONITOR=no`:
the main monitor then goes off during streams on the virtual monitor or dummy plug. By default
(`true`, key absent) it stays on right of the stream output and goes into DDC standby (`ddcutil`),
because with only a sinkless output on, KWin slowed games down to a third. Answers like
`GET /api/display-modes`. `502` when there is no display backend.

### `POST /api/display-test`

Body `{ "target": "virtual" | "dummy" | "main", "width": 1280, "height": 800, "refreshRate": 60 }`
(the mode is optional, 1280×800@60 by default): switches that route once like a stream would
(same chooser, steps and rollback, xwaylandvideobridge paused), keeps it for 10 seconds and
restores the layout. Answers `202` with the status below right away. `409` when a test runs,
the route isn't set up, or a stream has the monitors switched (its saved layout exists);
`400` for an unknown target or a mode out of range. `ALBEDO_DRY_RUN=1` only logs the steps.

### `GET /api/display-test`

```json
{ "state": "showing", "target": "dummy", "mode": "1280x800@60", "output": "HDMI-A-1 1280x800@60", "secondsLeft": 7, "dryRun": false }
```

`state`: `idle`, `switching`, `showing` (`secondsLeft` until the restore), `restoring`, `done`
(switched and back), `unchanged` (nothing to switch: the main monitor has no mode of that shape
and keeps its own, or it is set like that already), `failed` (`message` says why: a failed
switch is rolled back, a failed restore is tried again by `sunshine-match-client --restore`).
`message` is in the language of the `POST`.

### `POST /api/stream-display`

Body `{ "target": "auto" | "virtual" | "dummy" | "main" | "none" }`: the route of the stream that
starts next (the Deck profile's *Screen on the PC*), sent right before Moonlight starts. Saved in
`~/.local/state/albedo-stream-display.json`; Sunshine's prep command (`sunshine-match-client` →
`albedo-companion display`) takes it within 2 minutes, once. Without one, or for a route the PC
isn't set up for, `defaultTarget` applies, so Sunshine apps and other clients work as before.
`400` for an unknown target.

### `GET /api/speed-test`

128 MB of random bytes (`application/octet-stream`, with `Content-Length`) for measuring the
network from the PC to the Deck. The client hangs up once it has measured long enough, normally
after about a second. The amount is fixed, nothing in the request changes it. Tests run beside the
other requests, so they don't hold up `POST /api/stream-display`; `429` while three are running.
Companions from before this endpoint answer 404, the Deck then keeps the profile's fixed bitrate.

### `POST /api/display-modes`

Body `{ "width": 2560, "height": 1600, "refreshRate": 90 }`: adds the mode to the virtual
monitor's EDID (only that route has `canAddModes`; a dummy plug's EDID is the plug's own). The companion builds a new EDID with `pc-setup/make-virtual-edid.py` (built in),
keeping every mode of `/etc/virtual-display-edid.bin`, and installs it with `pkexec` (the desktop's
password prompt opens **on the PC**; the password never reaches the companion), then restarts
`virtual-display-edid.service`. Answers `202` with the status right away (see below).
`400` when the mode can't go into an EDID (size 640–8192, 24–360 Hz, at most 5 modes above
655 MHz pixel clock or 4095 pixels), `409` when the virtual monitor isn't set up or a prompt is
already open. A mode that is already in the EDID needs no prompt. `ALBEDO_DRY_RUN=1` only logs
the pkexec command.

### `GET /api/display-modes/request`

Outcome of the last `POST /api/display-modes`:

```json
{ "state": "waiting", "mode": "2560x1600@90" }
```

`state`: `idle` (nothing asked yet), `waiting` (prompt open on the PC), `done` (the desktop shows the
mode), `reboot` (installed, the desktop shows it after a restart or new login), `cancelled` (prompt
closed), `failed` (`message` says why), `dryRun`.

### `GET /api/cover/<id>`

PNG (portrait, ideally 600x900) for an entry with `hasCover`. 404 otherwise. `<id>` is URL-encoded.

### `GET /api/hero/<id>`

JPEG for an entry with `hasHero`, at most 1920 px wide, 404 otherwise. Cached in
`~/.cache/albedo-companion/` (Heroic's is downloaded once).

### `GET /api/screenshot/<id>/<index>`

JPEG, at most 1920 px wide. Index `0` is the newest; outside `0 … screenshotCount-1` it is 404. Cached like the hero.

### `GET /api/logo/<id>`

PNG (transparency kept), at most 1200 px wide, for an entry with `hasLogo`, 404 otherwise. Cached like the hero.

### Pictures per entry (overrides, phone upload)

An override replaces the automatic cover, hero or logo of one entry everywhere (`/api/cover`,
`/api/hero`, `/api/logo`, the `has…` flags, and the cover file of an app already in Sunshine;
Moonlight may still show its cached old box art). Stored in
`~/.config/albedo-companion/art/<id>-<kind>.png|jpg`. `kind` is `cover`, `hero` or `logo`.

- `POST /api/upload-token`, body `{ "id": "steam:1245620", "kind": "hero" }` →
  `{ "url": "http://<host>/upload/<token>", "qrSvg": "<svg …>", "expiresInSeconds": 600 }`.
  `<host>` is the request's Host header, i.e. the address the launcher reached the companion
  through (home network or Tailscale); without a usable Host header the PC's hostname and port.
  `qrSvg` is the URL as QR code (black on white, with quiet zone, only a viewBox, no fixed size).
- `GET /upload/<token>`: phone page (German or English, from the browser's `Accept-Language`) that names the game and the kind of picture.
  Picking a file sends it as the raw body of `POST /upload/<token>` (no multipart).
- `POST /upload/<token>`: raw image body, at most 15 MB (else 413). Anything ImageMagick reads;
  turned upright (`-auto-orient`) and converted (cover 600x900 PNG, hero JPEG ≤1920 px, logo PNG
  ≤1200 px). Not an image: 400, the link stays valid. Success: `204`, the link is used up.
  Unknown, expired (10 min) or used token: 410.
- `DELETE /api/art/<id>/<kind>`: back to the automatic picture, `204` (also when there was none).
- `GET /api/art-version` → `{ "version": 3 }`: changes with every upload and delete. In memory
  only, so it restarts at 0 with the service; treat any change as "reload pictures". Poll it
  while the QR dialog is open.

### `POST /api/apps`

Body `{ "id": "steam:1245620" }`. Creates the Sunshine app and answers with its name:

```json
{ "name": "ELDEN RING" }
```

Every created app gets:

- the start command for its source (Steam: detached `steam steam://rungameid/<appid>`;
  Heroic: `heroic://launch/…`; Lutris: `lutris lutris:rungameid/…`; Prism: `--launch "<instance>"`),
- prep-cmd do `sunshine-match-client` (PC screen follows the resolution the launcher asked for,
  saves the layout before), undo `sunshine-match-client --restore` (puts that layout back),
- for games: an undo that really ends the game (Steam: `pkill -f "SteamLaunch AppId=<appid> "`),
  so "Beenden" in the launcher (`moonlight quit`) closes it,
- the cover converted to PNG under `~/.config/sunshine/covers/`.

Ending a game: apps that Sunshine starts as `cmd` (Prism, native shortcuts like EmuDeck) are
ended by Sunshine itself (SIGTERM to the process group, SIGKILL after `exit-timeout`). Detached
apps get an undo `<Albedo Companion> quit "<pattern>"` (the AppImage path, `$APPIMAGE`): SIGTERM to every process whose
command line contains the pattern (like `pkill -f`, skipping its own process and its parents),
SIGKILL after 5 s. Patterns: Steam `SteamLaunch AppId=<appid> `, Heroic/Lutris the install
folder, `.desktop` entries with `Categories=…Game…` their program (flatpak: the app id); other
desktop programs keep running. Apps added before this keep their old undo until re-added.
Undo steps of the earlier separate companion (`…/albedo-companion quit` and, from before the
rename, `…/streaming-launcher-companion quit`) are pointed to Albedo Companion at start and before every
add; until then the installer keeps those paths as links to the AppImage.

Before adding, apps from older versions with the undo `screenprofilercmd load main` after
`sunshine-match-client` get `sunshine-match-client --restore` instead (updated in place by list
position); other prep commands stay as they are.

`preset:desktop-plain` has no prep-cmd (screen stays as it is).

### `DELETE /api/apps`

Body `{ "name": "ELDEN RING" }`. Removes that Sunshine app. `204` on success.

### `PUT /api/sunshine-login`

Body `{ "user": "...", "password": "..." }`. Checks the login with `GET /api/apps` on Sunshine first.
Works: saves `sunshineUser`/`sunshinePassword` in `config.json` (mode 600), uses it right away
(no restart), `204`. Afterwards `GET /api/library` reports `"sunshineProblem": null`.
Wrong login or Sunshine not reachable: `400` with e.g. `{ "error": "Sunshine-Login falsch" }`,
nothing is saved. The password is never sent back or logged.

### `PUT /api/group`

Body `{ "id": "shortcut:2777831780", "group": "Couch-Koop" }`. Puts the entry into another group, a
built-in one (label in either language, e.g. "Nicht-Steam" or "Non-Steam") or an own one (at most 40
characters). `null`, `""` or the detected group goes back to the detection. `204`. Stored in
`~/.config/albedo-companion/groups.json`; the launcher on the Deck gets the group from
`/api/library` like any other.

### `GET /api/clients`

Devices paired with Sunshine: `{ "clients": [{ "uuid": "B669…", "name": "SteamDeck" }] }`. `502` when
Sunshine cannot be asked.

### `DELETE /api/clients/<uuid>`

Unpairs that device (Sunshine `POST /api/clients/unpair`), `204`. It has to pair again to stream.

### `GET /api/pairings`

Moonlight clients waiting for their PIN right now (Sunshine 2026 `GET /api/pin`):
`{ "pairings": [{ "id": "<32 hex>", "name": "SteamDeck", "address": "192.168.178.40" }] }`.
`502` on older Sunshine versions that have no such list.

### `POST /api/pair`

Body `{ "pin": "1234", "name": "Steam Deck", "pairingId": "<id from /api/pairings>" }`. Answers the
PIN the device shows. Without `pairingId` the single waiting device is meant (`409` when none or
several wait); older Sunshine versions get the PIN alone. `204` when the device took the PIN, `400`
with the reason otherwise (wrong PIN, not four digits).

### SteamGridDB key

One API key for the picture search, shared by the Deck and Albedo Companion. Stored as
`steamGridDbKey` in `config.json` (mode 600, like the Sunshine login); never logged and never sent
back to any client. Users get a key at <https://www.steamgriddb.com/profile/preferences/api>
(SteamGridDB account needed).

#### `GET /api/steamgriddb-key`

`{ "set": true, "hint": "1a2b" }`: whether a key is stored and its last four characters (`hint` is
`null` without a key).

#### `PUT /api/steamgriddb-key`

Body `{ "key": "<SteamGridDB API key>" }`. Stores the key without asking SteamGridDB (so it also
works offline), `204`. `400` `{ "error": "SteamGridDB key invalid" }` when it can't be a key (empty,
more than 128 characters, other characters than letters and digits).

#### `DELETE /api/steamgriddb-key`

Removes the key, `204`.

#### `POST /api/steamgriddb-key/test`

Body `{ "key": "…" }` checks that key, `{}` the stored one, with one real SteamGridDB request
(`/api/v2/search/autocomplete/…`). Stores nothing.

- `204`: SteamGridDB accepts the key.
- `400` `{ "error": "SteamGridDB key invalid" }`: rejected (401/403) or not a key at all.
- `502` `{ "error": "SteamGridDB unreachable" }` (no answer within 15 s), or
  `"SteamGridDB answered with <status>"` for anything else.

#### `GET /api/steamgriddb/<path>`

SteamGridDB's API `https://www.steamgriddb.com/api/v2/<path>` (with query) asked with the stored key;
SteamGridDB's status code and JSON body are passed through. That is how the picture search on the
Deck and in the PC app reaches SteamGridDB without ever holding the key. Only paths starting with
`search`, `grids`, `heroes` or `logos` are passed on (`400` otherwise), only `GET`.

- `409` `{ "error": "No SteamGridDB key stored" }`: the search leaves SteamGridDB out.
- `502` `{ "error": "SteamGridDB unreachable" }` when SteamGridDB doesn't answer.

Requests are handled one after another, so a SteamGridDB lookup (well under a second normally,
15 s at most) holds back other requests meanwhile.

### Errors

Non-2xx with `{ "error": "message for the toast, in the request language" }`.

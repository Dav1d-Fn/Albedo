import { mockIPC } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { UiText } from "../i18n/UiText";
import { RecordingData } from "./RecordingData";
import { CompanionUpdateStatus, LibraryEntry } from "../model/Types";

/**
 * Fake backend for `npm run dev` in a plain browser (no Tauri), so the UI can be
 * checked and clicked through without the Rust side. Never active inside the app.
 */
/** Whether the fake Moonlight is "running", so stop_stream answers like the real one. */
let streamRunning = false;

/** "?running=Hades II": that game runs on the PC; a quit or another game's stream changes it. */
let runningGame: string | null = new URLSearchParams(window.location.search).get("running");

/** Goes up when the fake phone "uploads" a picture. */
let artVersion = 0;
// "Add this mode to the PC": waits like the PC's password prompt, then needs a reboot.
let pcModeRequest: { state: string; mode?: string } = { state: "idle" };

/** The fake companion and Rust side answer in the UI language, like the real ones. */
function pick(german: string, english: string): string
{
  return UiText.language === "de" ? german : english;
}

export class BrowserMock
{
  private static readonly sampleGames = ["Cyberpunk 2077", "Elden Ring", "Hades II", "Forza Horizon 5", "Baldur's Gate 3", "Stardew Valley", "Portal 2", "Super Mario 64"];

  private static sampleLibrary()
  {
    return [
    { id: "preset:desktop-auto", name: "Desktop", group: pick("Voreinstellungen", "Presets"), hasCover: false, inSunshine: true, hasHero: false, hasLogo: false, screenshotCount: 0 },
    { id: "preset:big-picture", name: "Steam Big Picture", group: pick("Voreinstellungen", "Presets"), hasCover: false, inSunshine: false, hasHero: false, hasLogo: false, screenshotCount: 0 },
    { id: "steam:1245620", name: "ELDEN RING", group: "Steam", hasCover: false, inSunshine: true, hasHero: false, hasLogo: false, screenshotCount: 0 },
    { id: "steam:1086940", name: "Baldur's Gate 3", group: "Steam", hasCover: false, inSunshine: false, hasHero: false, hasLogo: false, screenshotCount: 0 },
    { id: "steam:1551360", name: "Forza Horizon 5", group: "Steam", hasCover: false, inSunshine: false, hasHero: false, hasLogo: false, screenshotCount: 0 },
    { id: "heroic:Crow", name: "Dead Island 2", group: "Heroic", hasCover: false, inSunshine: false, hasHero: false, hasLogo: false, screenshotCount: 0 },
    { id: "steam:1145350", name: "Hades II", group: "Steam", hasCover: true, inSunshine: true, hasHero: true, hasLogo: true, screenshotCount: 3 },
    { id: "shortcut:4092884985", name: "Super Mario 64", group: "Emulation", hasCover: false, inSunshine: true, hasHero: false, hasLogo: false, screenshotCount: 0, system: "Nintendo 64" },
    { id: "prism:26.3 Modpack Test", name: "Minecraft 26.3 Modpack Test", group: "Minecraft", hasCover: false, inSunshine: false, hasHero: false, hasLogo: false, screenshotCount: 0 },
    ];
  }

  /** A wide SVG standing in for a title image or screenshot. */
  private static widePicture(colour: string, label: string): string
  {
    const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='1920' height='1080'><rect width='1920' height='1080' fill='${colour}'/>`
      + `<circle cx='1400' cy='420' r='260' fill='white' opacity='.35'/><text x='1400' y='440' font-size='72' fill='white' text-anchor='middle' font-family='sans-serif'>${label}</text></svg>`;
    return "data:image/svg+xml," + encodeURIComponent(svg);
  }

  /**
   * Coloured stand-ins for found pictures: 2 from libretro for an emulated game, 2 from the Steam shop,
   * 8 more from SteamGridDB with a key. "nichts" finds nothing.
   */
  private static fakeArtSearch(query: string, system: string | null, kind: string, steamGridDbKey: string): { candidates: object[]; problem: string | null }
  {
    if (query.toLowerCase() === "nichts")
    {
      return { candidates: [], problem: null };
    }
    const size = { cover: [600, 900], hero: [1920, 620], logo: [800, 300] }[kind] ?? [600, 900];
    const colours = ["#1e3a8a", "#7c2d12", "#065f46", "#581c87", "#9f1239", "#0e7490", "#3f6212", "#78350f", "#334155", "#be185d"];
    const hasKey = steamGridDbKey.trim() !== "";
    const shopSource = pick("Steam-Shop", "Steam store");
    const sources = [...(system !== null ? ["libretro", "libretro"] : []), shopSource, shopSource];
    while (hasKey && sources.length < colours.length)
    {
      sources.unshift("SteamGridDB");
    }
    const candidates = sources.map((source, pictureIndex) =>
    {
      const colour = colours[pictureIndex];
      const background = kind === "logo" ? "" : `<rect width='${size[0]}' height='${size[1]}' fill='${colour}'/>`;
      const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='${size[0]}' height='${size[1]}'>${background}`
        + `<text x='50%' y='55%' font-size='${size[1] / 5}' fill='${kind === "logo" ? colour : "white"}' font-weight='900' text-anchor='middle' font-family='sans-serif'>${source === "SteamGridDB" ? "SGDB" : source === "libretro" ? "Retro" : "Shop"} ${pictureIndex + 1}</text></svg>`;
      const url = "data:image/svg+xml," + encodeURIComponent(svg);
      const label = source === "SteamGridDB" ? pick("Künstler ", "Artist ") + pictureIndex : source === "libretro" ? query + " (USA) · " + system : query;
      return { imageUrl: url, thumbnailUrl: url, source, label };
    });
    return { candidates, problem: hasKey && steamGridDbKey.trim() === "falsch" ? pick("SteamGridDB-Schlüssel ungültig", "SteamGridDB key invalid") : null };
  }

  /** A QR-looking pattern; the real one comes from the companion. */
  /** A picture set by hand also gives the entry a picture of that kind, like on the companion. */
  private static withCustomArt(entry: Omit<LibraryEntry, "customArt">, customKinds: string[]): LibraryEntry
  {
    return {
      ...entry,
      customArt: customKinds as LibraryEntry["customArt"],
      hasCover: entry.hasCover || customKinds.includes("cover"),
      hasHero: entry.hasHero || customKinds.includes("hero"),
      hasLogo: entry.hasLogo || customKinds.includes("logo"),
    };
  }

  private static fakeQrSvg(): string
  {
    let cells = "";
    for (let row = 0; row < 25; row++)
    {
      for (let column = 0; column < 25; column++)
      {
        if ((row * 7 + column * 13 + row * column) % 3 === 0)
        {
          cells += `<rect x='${column + 2}' y='${row + 2}' width='1' height='1'/>`;
        }
      }
    }
    return `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 29 29'><rect width='29' height='29' fill='white'/>${cells}</svg>`;
  }

  private static endStream(exitCode: number | null): void
  {
    streamRunning = false;
    // Lines as Moonlight logs them at the end of a stream (stream_session.rs reads them from stderr).
    const videoStats =
    [
      "Video stream: 1280x800 90.00 FPS (Codec: HEVC Main)",
      "Incoming frame rate from network: 89.71 FPS",
      "Decoding frame rate: 89.70 FPS",
      "Rendering frame rate: 89.65 FPS",
      "Host processing latency min/max/average: 3.1/9.8/4.6 ms",
      "Frames dropped by your network connection: 0.21%",
      "Frames dropped due to network jitter: 0.04%",
      "Average network latency: 4 ms (variance: 1 ms)",
      "Average decoding time: 2.35 ms",
      "Average frame queue delay: 0.41 ms",
      "Average rendering time (including monitor V-sync latency): 6.80 ms",
    ];
    emit("stream-ended", { exitCode, errorTail: "", videoStats: exitCode === 0 ? videoStats : [] });
  }

  public static installIfNeeded(): void
  {
    if ("__TAURI_INTERNALS__" in window)
    {
      return;
    }
    // A settings.json pasted into localStorage "mockSettings" is loaded like the one on the Deck (to test old files).
    let storedSettings: string | null = window.localStorage.getItem("mockSettings");
    const urlParameters = new URLSearchParams(window.location.search);
    const hang = urlParameters.has("hang");
    // "?offline": the PC does not answer until a Wake-on-LAN packet "wakes" it 8 seconds later.
    let offline = urlParameters.has("offline");
    // "?offline&comesUp=20": the PC starts by itself after 20 s, for the home screen's automatic re-check.
    if (urlParameters.has("comesUp"))
    {
      window.setTimeout(() =>
      {
        offline = false;
      }, Number(urlParameters.get("comesUp")) * 1000);
    }
    // "?companionUpdate" offers a companion update, "?companionApi=2" an incompatible companion.
    let companionUpdate: CompanionUpdateStatus = {
      version: "0.1.0",
      apiVersion: Number(urlParameters.get("companionApi") ?? 1),
      state: urlParameters.has("companionUpdate") ? "available" : "idle",
      available: urlParameters.has("companionUpdate") ? { version: "0.2.0", notes: "" } : null,
      progress: null,
      message: "",
      // "?companionNoChannel": a companion from before the channel switch.
      betaUpdates: urlParameters.has("companionNoChannel") ? undefined : false,
    };
    let companionRestartingUntil = 0;
    // Like a fresh companion: no Sunshine login until the launcher hands one over.
    let sunshineLoginMissing = true;
    // The SteamGridDB key the fake PC helper holds.
    let steamGridDbKey = "";
    // Entry id -> picture kinds set by hand; "?customHero" starts with a title image set for Hades II.
    const customArt: Record<string, string[]> = urlParameters.has("customHero") ? { "steam:1145350": ["hero"] } : {};
    const setCustomArt = (entryId: string, kind: string, isSet: boolean) =>
    {
      const kinds = (customArt[entryId] ?? []).filter((knownKind) => knownKind !== kind);
      customArt[entryId] = isSet ? [...kinds, kind] : kinds;
      artVersion += 1;
    };

    // "?record": real games exported from the companion, for the README recordings (docs/media/record.mjs).
    const recording = urlParameters.has("record") ? new RecordingData() : null;

    mockIPC((command, payload) =>
    {
      const args = payload as Record<string, unknown>;
      if (recording !== null && recording.answers(command))
      {
        return recording.answer(command, args, customArt);
      }
      switch (command)
      {
        case "load_settings":
          return storedSettings;
        case "save_settings":
          storedSettings = args.settingsJson as string;
          return "(browser mock)";
        case "load_home_cache":
          return window.localStorage.getItem("mockHomeCache");
        case "save_home_cache":
          window.localStorage.setItem("mockHomeCache", args.cacheJson as string);
          return null;
        case "external_display_names":
          // "?tv=Name": a TV with that EDID name is plugged in.
          return urlParameters.has("tv") ? [urlParameters.get("tv") || "LG TV SSCR2"] : [];
        case "has_external_display":
          return false;
        case "fetch_games":
          if (offline)
          {
            throw "PC not reachable";
          }
          // "?noList": Sunshine answers, but the list fails (like a missing Sunshine login).
          if (urlParameters.has("noList"))
          {
            throw pick("Sunshine-Login abgelehnt (401)", "Sunshine login rejected (401)");
          }
          return BrowserMock.sampleGames;
        case "discover_hosts":
          return [{ name: "fedora", address: "192.168.178.36" }];
        case "pick_host_address":
          // "?offline": the PC does not answer.
          return offline ? null : (args.addresses as string[])[0] ?? null;
        case "host_mac_address":
          return offline ? null : "b4:2e:99:9f:d1:d9";
        case "wake_host":
          // "?wakeFails": the PC never answers, for the timeout text.
          if (urlParameters.has("wakeFails"))
          {
            return null;
          }
          window.setTimeout(() =>
          {
            offline = false;
          }, 8000);
          return null;
        case "pair_host":
          return new Promise((resolve) => window.setTimeout(resolve, 4000));
        case "start_stream":
          // "?hang": Moonlight never ends by itself, like one waiting for a PC that does not answer.
          streamRunning = true;
          runningGame = (args.command as { appName: string }).appName;
          console.info("[mock] start stream", JSON.stringify(args.command));
          if (!hang)
          {
            window.setTimeout(() => BrowserMock.endStream(0), 3000);
          }
          return "moonlight stream (browser mock)";
        case "companion_logo":
          return "data:image/svg+xml," + encodeURIComponent("<svg xmlns='http://www.w3.org/2000/svg' width='800' height='200'><text x='0' y='150' font-size='150' font-weight='900' fill='#fbbf24' font-family='serif'>HADES II</text></svg>");
        case "companion_upload_token":
          // Pretend the phone sends a picture 5 s after the code was shown.
          // "?noUpload" keeps the phone quiet, for looking at the dialog.
          if (!urlParameters.has("noUpload"))
          {
            window.setTimeout(() => setCustomArt(args.entryId as string, args.kind as string, true), 5000);
          }
          return { url: "http://192.168.178.36:47995/upload/mock-" + (args.kind as string), qrSvg: BrowserMock.fakeQrSvg(), expiresInSeconds: 600 };
        case "companion_add_display_mode":
          pcModeRequest = { state: "waiting", mode: args.width + "x" + args.height + "@" + args.refreshRate };
          window.setTimeout(() => { pcModeRequest = { ...pcModeRequest, state: "reboot" }; }, 4000);
          return pcModeRequest;
        case "companion_display_mode_request":
          return pcModeRequest;
        case "companion_update_status":
          if (urlParameters.has("companionOffline") || companionRestartingUntil > Date.now())
          {
            return Promise.reject(pick("PC-Helfer nicht erreichbar (Port 47995).", "PC companion unreachable (port 47995)."));
          }
          return companionUpdate;
        case "companion_install_update":
          // "?companionUpdate": downloads for 4 s, restarts for 4 s, then answers as 0.2.0.
          companionUpdate = { ...companionUpdate, state: "downloading", progress: { downloaded: 0, total: 80_000_000 } };
          for (const step of [1, 2, 3])
          {
            window.setTimeout(() => { companionUpdate = { ...companionUpdate, progress: { downloaded: step * 25_000_000, total: 80_000_000 } }; }, step * 1000);
          }
          window.setTimeout(() =>
          {
            companionRestartingUntil = Date.now() + 4000;
            companionUpdate = { ...companionUpdate, version: "0.2.0", state: "idle", available: null, progress: null };
          }, 4000);
          return companionUpdate;
        case "companion_set_update_channel":
          // Beta offers 0.3.0-beta.1 after 2 s, Release nothing.
          companionUpdate = { ...companionUpdate, betaUpdates: args.beta as boolean, state: "idle", available: null };
          if (args.beta)
          {
            window.setTimeout(() => { companionUpdate = { ...companionUpdate, state: "available", available: { version: "0.3.0-beta.1", notes: "" } }; }, 2000);
          }
          return companionUpdate;
        case "companion_art_version":
          if (urlParameters.has("companionOffline"))
          {
            return Promise.reject(pick("PC-Helfer nicht erreichbar (Port 47995).", "PC companion unreachable (port 47995)."));
          }
          return artVersion;
        case "companion_reset_art":
          setCustomArt(args.entryId as string, args.kind as string, false);
          return null;
        case "search_art":
          return new Promise((resolve) => window.setTimeout(() => resolve(BrowserMock.fakeArtSearch(args.gameName as string, (args.system as string | null) ?? null, args.kind as string, steamGridDbKey)), 600));
        case "apply_art":
          return new Promise((resolve) => window.setTimeout(() =>
          {
            setCustomArt(args.entryId as string, args.kind as string, true);
            resolve(null);
          }, 800));
        case "stop_stream":
          if (!streamRunning)
          {
            return false;
          }
          window.setTimeout(() => BrowserMock.endStream(null), 300);
          return true;
        case "quit_host_app":
          runningGame = null;
          return new Promise((resolve) => window.setTimeout(resolve, 500));
        case "running_host_app":
          return runningGame === null ? null : { appId: "1", appName: runningGame };
        case "load_box_art":
          return {};
        case "companion_display_modes":
          if (new URLSearchParams(window.location.search).has("companionOffline"))
          {
            return Promise.reject(pick("PC-Helfer nicht erreichbar (Port 47995).", "PC companion unreachable (port 47995)."));
          }
          {
            const modeList = (modes: number[][]) => modes.map(([width, height, refreshRate]) => ({ width, height, refreshRate }));
            // DP-3 as of 2026-11-21 (12 modes from the EDID), HDMI-A-1 as a dummy plug, DP-2 an ultrawide monitor.
            return {
              defaultTarget: "virtual",
              routes: [
                { target: "virtual", output: "DP-3", connected: true, canAddModes: true, modes: modeList([[1920, 1080, 120], [1920, 1080, 60], [1280, 800, 90], [1280, 800, 60],
                  [1280, 720, 60], [1280, 720, 40], [1920, 1080, 100], [3840, 2160, 100], [3840, 2160, 60], [2560, 1440, 120], [2560, 1440, 100], [2560, 1440, 60]]) },
                { target: "dummy", output: "HDMI-A-1", connected: true, canAddModes: false, modes: modeList([[1920, 1200, 60], [1920, 1080, 60]]) },
                { target: "main", output: "DP-2", connected: true, canAddModes: false, modes: modeList([[3440, 1440, 165], [3440, 1440, 100], [2560, 1440, 144],
                  [1920, 1080, 120], [1920, 1080, 60], [1280, 1024, 60], [1280, 720, 60], [640, 480, 60]]) },
              ],
            };
          }
        case "companion_set_stream_display":
          console.info("[mock] stream display", args.target);
          return null;
        case "measure_network_speed":
          // "?speed=60": that many Mbit/s, "?oldCompanion": no speed test there yet, "?speedFails": no answer in time.
          console.info("[mock] measure network", args.host);
          if (offline || urlParameters.has("speedFails") || urlParameters.has("companionOffline"))
          {
            return new Promise((_resolve, reject) => window.setTimeout(() => reject("timeout"), 2500));
          }
          if (urlParameters.has("oldCompanion"))
          {
            return { state: "unsupported" };
          }
          return new Promise((resolve) => window.setTimeout(() => resolve({ state: "measured", mbps: Number(urlParameters.get("speed") ?? 180) }), 1400));
        case "companion_library":
          // `?companionOffline` in the dev URL: as if the companion were not running on the PC.
          if (new URLSearchParams(window.location.search).has("companionOffline"))
          {
            return Promise.reject(pick("PC-Helfer nicht erreichbar (Port 47995). Läuft der Companion auf dem PC?", "PC companion unreachable (port 47995). Is it running on the PC?"));
          }
          return { entries: BrowserMock.sampleLibrary().map((entry) => BrowserMock.withCustomArt(entry, customArt[entry.id] ?? [])), sunshineProblem: sunshineLoginMissing ? pick("Sunshine-Login fehlt im PC-Helfer", "The PC companion has no Sunshine login") : null };
        case "companion_test_steam_grid_db_key":
          // In the mock a key containing "bad" is rejected.
          return new Promise((resolve) => window.setTimeout(() => resolve(steamGridDbKey.includes("bad") ? "invalid" : "valid"), 700));
        case "companion_steam_grid_db_key":
          return steamGridDbKey.slice(-4);
        case "companion_set_steam_grid_db_key":
          steamGridDbKey = args.key as string;
          return null;
        case "companion_set_sunshine_login":
          if (args.password !== "sunshine")
          {
            return Promise.reject(pick("Sunshine-Login falsch (im Browser-Mock ist das Passwort „sunshine“)", "Wrong Sunshine login (the browser mock's password is \"sunshine\")"));
          }
          sunshineLoginMissing = false;
          return null;
        case "companion_cover":
          // A plain coloured cover, like one the companion converted to PNG.
          return "data:image/svg+xml," + encodeURIComponent("<svg xmlns='http://www.w3.org/2000/svg' width='600' height='900'><rect width='600' height='900' fill='#7c2d12'/><text x='300' y='470' font-size='64' fill='white' text-anchor='middle' font-family='sans-serif'>Companion</text></svg>");
        case "companion_hero":
          return BrowserMock.widePicture("#1e3a8a", pick("Titelbild", "Title art"));
        case "companion_screenshot":
          return BrowserMock.widePicture(["#065f46", "#7c2d12", "#581c87"][(args.index as number) % 3], "Screenshot " + (args.index as number));
        case "companion_add_app":
          return new Promise((resolve) => window.setTimeout(() => resolve(pick("Neues Spiel", "New game")), 800));
        case "companion_remove_app":
          return null;
        case "check_for_update":
          // Open http://localhost:1430/?update to see the update dialog; Beta, then Release offers the way back.
          if (args.leaveBeta === true)
          {
            return { version: "0.2.4", currentVersion: "0.3.0-beta.1", notes: "", goesBack: true };
          }
          return new URLSearchParams(window.location.search).has("update") ? { version: "0.2.0", currentVersion: "0.1.0", notes: pick("Neue Bilder, Fehler behoben.", "New pictures, bugs fixed."), goesBack: false } : null;
        case "install_update":
          return new Promise((_resolve, reject) => window.setTimeout(() => reject(pick("Testfehler im Browser", "Test error in the browser")), 1500));
        default:
          return null;
      }
    }, { shouldMockEvents: true });
  }
}

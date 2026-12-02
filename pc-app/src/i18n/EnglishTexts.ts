import { TextTable } from "./GermanTexts";

/** Every English text of the PC app, same keys as `germanTexts`. */
export const englishTexts: TextTable =
{
  appSubtitle: "Companion",

  windowButtons:
  {
    minimize: "Minimize",
    maximize: "Maximize",
    restore: "Restore",
    close: "Close (keeps running in the tray)",
  },

  nav:
  {
    library: "Library",
    devices: "Devices",
    display: "Display",
    status: "Status & login",
  },

  sidebar:
  {
    companionRunning: "Companion running",
    companionDown: "Companion not running",
    sunshineConnected: "Sunshine connected",
    sunshineProblem: "Sunshine: problem",
    modes: "modes",
    noModes: "Monitor unknown",
  },

  update:
  {
    available: (version: string) => "Update " + version + " available",
    install: "Install",
    downloading: (percent: number) => "Downloading update … " + percent + " %",
    failed: (message: string) => "Update failed: " + message,
    version: (version: string) => "Albedo Companion " + version,
    states:
    {
      postponed: "Update waits until no game runs",
      installing: "Installing update …",
      restarting: "Restarting …",
    },
  },

  common:
  {
    cancel: "Cancel",
    no: "No",
    remove: "Remove",
    reload: "Rescan",
    retry: "Try again",
  },

  library:
  {
    title: "Library",
    searchPlaceholder: "Search games and apps",
    all: "All",
    inSunshine: "In Sunshine",
    ownGroup: "own group",
    inSunshineOf: (inSunshine: number, total: number) => `${inSunshine} of ${total} in Sunshine`,
    nothingFound: "Nothing found.",
    loading: "Reading the library …",
    companionDown: "The PC companion does not answer. Is port 47995 taken by another program (old service \"albedo-companion\")? Then quit Albedo Companion from the tray icon and start it again.",
    sunshineHint: "Adding and removing doesn't work right now:",
    toLogin: "To the login",
    pickHint: "Pick a game on the left.",
  },

  entry:
  {
    inSunshineAs: (name: string) => `In Sunshine as "${name}"`,
    notInSunshine: "Not in Sunshine yet",
    add: "Add",
    added: (name: string) => `"${name}" is in Sunshine now.`,
    removed: (name: string) => `"${name}" was removed from Sunshine.`,
    group: "Group",
    detected: "detected",
    own: "own",
    newGroup: "New group …",
    createGroup: "Create",
    backToDetected: "Back to detection",
    groupAppliesOnDeck: "Also applies in the launcher on the Deck.",
    groupChanged: (group: string) => `Group: ${group}`,
    pictures: "Pictures",
    customPicture: "CUSTOM",
    setPicture: "Set picture …",
    reset: (kind: string) => `Reset ${kind.toLowerCase()}`,
    resetDone: (kind: string) => `${kind} is automatic again.`,
    sources:
    {
      preset: "Preset",
      steam: "Steam",
      shortcut: "Non-Steam shortcut",
      heroic: "Heroic",
      lutris: "Lutris",
      prism: "Prism Launcher",
      desktop: "App",
    } as Record<string, string>,
  },

  artKinds:
  {
    cover: "Cover",
    hero: "Title art",
    logo: "Logo",
  } as Record<string, string>,

  art:
  {
    title: (name: string) => `Set picture – ${name}`,
    subtitle: "Replaces the picture everywhere, in Sunshine and in the launcher too.",
    close: "Close",
    kind: "Kind of picture",
    query: "Search text",
    search: "Search",
    searching: "Searching …",
    allSources: "All",
    noResults: "No pictures found. Another search text?",
    ownPicture: "Own picture",
    dropHint: "Drop a file here or pick one. PNG, JPG, WebP … up to 15 MB, gets cropped.",
    pickFile: "Pick file …",
    dropNow: "Drop to set",
    uploading: "Uploading …",
    noKeyHint: "Without a SteamGridDB key the companion only searches the Steam shop and libretro. Key under \"Status & login\".",
    resetToAuto: "Reset to automatic",
    current: (kind: string) => `Current: ${kind.toLowerCase()}`,
    currentCustom: "custom",
    currentAutomatic: "automatic",
    noPicture: "No picture",
    apply: (kind: string) => `Set as ${kind.toLowerCase()}`,
    applied: (kind: string) => `${kind} set.`,
    notAnImage: "That is not an image.",
    tooLarge: "Image too large (15 MB at most).",
  },

  devices:
  {
    title: "Devices",
    lead: "Sign in a Steam Deck, phone or TV with Moonlight to this PC.",
    pairTitle: "Pair a new device",
    step1: "In Moonlight on the device, pick this PC (or \"Pair\" in the Albedo launcher).",
    step2: "Type the four-digit PIN the device shows here.",
    waiting: "Waiting to pair",
    noneWaiting: "No device is waiting yet. Pick the PC in Moonlight.",
    pin: "PIN",
    deviceName: "Name for the device",
    pair: "Pair",
    paired: (name: string) => `"${name}" is paired.`,
    pairedTitle: "Paired devices",
    none: "No device paired yet.",
    reallyRemove: "Really?",
    unpaired: (name: string) => `"${name}" was unpaired.`,
    unpairHint: "A removed device has to pair again before it can stream.",
  },

  display:
  {
    title: "Display",
    lead: "Which screen of the PC a stream uses is picked per profile on the Deck (\"Screen on the PC\"). Here you set up the routes and try them.",
    unavailable: "The monitors can't be read right now:",
    routeNames:
    {
      virtual: "Virtual connector",
      dummy: "Dummy plug",
      main: "Main monitor",
    } as Record<string, string>,
    routeLeads:
    {
      virtual: "A free connector gets its own EDID and counts as a monitor, no plug needed. AMD only (Intel may work).",
      dummy: "An HDMI or DP dummy plug in the graphics card pretends to be a monitor. Works with any graphics card.",
      main: "No second screen: the main monitor only changes its resolution for the stream.",
    } as Record<string, string>,
    setUp: "Set up",
    notSetUp: "Not set up",
    connected: "connected",
    notConnected: "not connected",
    automatic: "Automatic",
    automaticPicks: "picks right now",
    automaticNothing: "No switching",
    automaticHint: "Profiles on \"Automatic\": the virtual connector, else the dummy plug, else nothing switches.",
    connector: "Connector",
    noDummy: "None",
    primaryMonitor: (output: string) => `Automatic (primary monitor${output ? ": " + output : ""})`,
    noConnectedOutputs: "No other connected output. Plug the dummy plug in and reload.",
    savedOutput: (route: string, output: string) => `${route}: ${output} saved.`,
    removedOutput: (route: string) => `${route}: choice removed.`,
    modes: (count: number) => `Modes (${count})`,
    noModes: "No modes reported.",
    addModeLabel: "Add a mode",
    addModePlaceholder: "e.g. 2560x1600@90",
    addMode: "Add",
    addModeHint: "Goes into the virtual monitor's EDID. KDE asks for your password on this PC for that.",
    badMode: "Please type width x height @ Hz, e.g. 2560x1600@90.",
    modeStates:
    {
      waiting: (mode: string) => `${mode}: the password prompt is open on the PC …`,
      done: (mode: string) => `${mode} is there.`,
      reboot: (mode: string) => `${mode} is installed, KWin shows it after a restart or new login.`,
      cancelled: (mode: string) => `${mode}: password prompt cancelled.`,
      failed: (mode: string) => `${mode} didn't work:`,
      dryRun: (mode: string) => `${mode}: dry run, nothing installed.`,
    },
    dummyModesHint: "The modes come from the plug itself (its EDID). Albedo can't add any there; only another plug has others.",
    mainModesHint: "A real monitor can only do what it reports itself. Without a mode of the device's picture shape it keeps its own during the stream.",
    setupTitle: "Set up",
    setupLead: "Needs root (EDID in /etc, systemd service) and asks for the connector. Run in a terminal:",
    removeTitle: "Remove",
    removeLead: "Takes EDID and service away again (sudo), the connector is free afterwards:",
    showRemove: "Remove …",
    copy: "Copy",
    copied: "Command copied.",
    afterSetup: "Then \"Reload\" here.",
    test: "Test",
    testMode: "Test mode",
    standardMode: "1280×800 @ 60 (default)",
    testWarningTitle: "The monitors are about to switch",
    testWarningExclusive: (output: string) => `Every other monitor goes off for 10 seconds, only ${output} stays on. You see nothing meanwhile. Afterwards everything comes back by itself.`,
    testWarningMain: (output: string) => `${output} changes its resolution for 10 seconds, then back. Windows may jump for a moment.`,
    testWarningStream: "Don't test during a stream.",
    switchNow: "Switch now",
    testStates:
    {
      switching: "Switching …",
      showing: (output: string, seconds: number) => `Showing ${output}, back in ${seconds} s …`,
      restoring: "Switching back …",
    },
    testDryRun: "Dry run (ALBEDO_DRY_RUN): nothing really switched.",
  },

  status:
  {
    title: "Status & login",
    companion: "Companion for the Deck",
    running: "Running",
    notRunning: "Not running",
    notRunningHint: "Port taken? Quit Albedo Companion (tray) and start it again",
    sunshine: "Sunshine",
    connected: "Connected",
    problem: "Problem",
    blocked: "Adding and removing needs the login",
    monitor: "Stream screen",
    modesCount: (count: number) => `${count} modes`,
    upTo: (mode: string) => `up to ${mode}`,
    unknown: "Unknown",
    loginTitle: "Sunshine login",
    loginLead: "Enter the same user as in Sunshine's web UI.",
    user: "User",
    password: "Password",
    loginHelp: "Checked first, then saved. The password stays on this PC.",
    saveLogin: "Check and save",
    loginSaved: "Sunshine login saved.",
    settings: "Settings",
    language: "Language",
    system: "System",
    gridDbKey: "SteamGridDB key (optional)",
    gridDbPlaceholder: "For more pictures in the picture search",
    gridDbGetKey: "Get a key",
    gridDbNewKey: "Type a new key to replace the stored one",
    gridDbRemove: "Remove",
    gridDbSaved: (lastCharacters: string) => "Stored (…" + lastCharacters + "), also used by the Steam Deck.",
    gridDbNeedsCompanion: "The key is kept by the companion, which is not answering right now.",
    gridDbChecking: "Checking key …",
    gridDbWorks: "Works ✓",
  },
};

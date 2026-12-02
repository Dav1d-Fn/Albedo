/** Every German text of the PC app. `EnglishTexts.ts` has the same keys (tsc checks it). */
export const germanTexts =
{
  appSubtitle: "Companion",

  windowButtons:
  {
    minimize: "Minimieren",
    maximize: "Maximieren",
    restore: "Verkleinern",
    close: "Schließen (läuft im Tray weiter)",
  },

  nav:
  {
    library: "Bibliothek",
    devices: "Geräte",
    display: "Bildschirm",
    status: "Status & Login",
  },

  sidebar:
  {
    companionRunning: "Helfer läuft",
    companionDown: "Helfer läuft nicht",
    sunshineConnected: "Sunshine verbunden",
    sunshineProblem: "Sunshine: Problem",
    modes: "Modi",
    noModes: "Monitor unbekannt",
  },

  update:
  {
    available: (version: string) => "Update " + version + " verfügbar",
    install: "Installieren",
    downloading: (percent: number) => "Update lädt … " + percent + " %",
    failed: (message: string) => "Update fehlgeschlagen: " + message,
    version: (version: string) => "Albedo Companion " + version,
    states:
    {
      postponed: "Update wartet, bis kein Spiel mehr läuft",
      installing: "Update wird installiert …",
      restarting: "Startet neu …",
    } as Record<string, string>,
  },

  common:
  {
    cancel: "Abbrechen",
    no: "Nein",
    remove: "Entfernen",
    reload: "Neu einlesen",
    retry: "Nochmal versuchen",
  },

  library:
  {
    title: "Bibliothek",
    searchPlaceholder: "Spiele und Programme suchen",
    all: "Alle",
    inSunshine: "In Sunshine",
    ownGroup: "eigene Gruppe",
    inSunshineOf: (inSunshine: number, total: number) => `${inSunshine} von ${total} in Sunshine`,
    nothingFound: "Nichts gefunden.",
    loading: "Lese die Bibliothek …",
    companionDown: "Der PC-Helfer antwortet nicht. Ist Port 47995 von einem anderen Programm belegt (alter Dienst „albedo-companion“)? Dann Albedo Companion über das Tray-Symbol beenden und neu starten.",
    sunshineHint: "Hinzufügen und Entfernen geht gerade nicht:",
    toLogin: "Zum Login",
    pickHint: "Wähle links ein Spiel.",
  },

  entry:
  {
    inSunshineAs: (name: string) => `In Sunshine als „${name}“`,
    notInSunshine: "Noch nicht in Sunshine",
    add: "Hinzufügen",
    added: (name: string) => `„${name}“ ist jetzt in Sunshine.`,
    removed: (name: string) => `„${name}“ ist aus Sunshine entfernt.`,
    group: "Gruppe",
    detected: "erkannt",
    own: "eigene",
    newGroup: "Neue Gruppe …",
    createGroup: "Anlegen",
    backToDetected: "Zurück zur Erkennung",
    groupAppliesOnDeck: "Gilt auch im Launcher auf dem Deck.",
    groupChanged: (group: string) => `Gruppe: ${group}`,
    pictures: "Bilder",
    customPicture: "EIGENES",
    setPicture: "Bild setzen …",
    reset: (kind: string) => `${kind} zurücksetzen`,
    resetDone: (kind: string) => `${kind} ist wieder automatisch.`,
    sources:
    {
      preset: "Voreinstellung",
      steam: "Steam",
      shortcut: "Nicht-Steam-Verknüpfung",
      heroic: "Heroic",
      lutris: "Lutris",
      prism: "Prism Launcher",
      desktop: "Programm",
    } as Record<string, string>,
  },

  artKinds:
  {
    cover: "Cover",
    hero: "Titelbild",
    logo: "Logo",
  } as Record<string, string>,

  art:
  {
    title: (name: string) => `Bild setzen – ${name}`,
    subtitle: "Ersetzt das Bild überall, auch in Sunshine und im Launcher.",
    close: "Schließen",
    kind: "Art des Bildes",
    query: "Suchbegriff",
    search: "Suchen",
    searching: "Suche …",
    allSources: "Alle",
    noResults: "Keine Bilder gefunden. Anderer Suchbegriff?",
    ownPicture: "Eigenes Bild",
    dropHint: "Datei hierher ziehen oder auswählen. PNG, JPG, WebP … bis 15 MB, wird zugeschnitten.",
    pickFile: "Datei auswählen …",
    dropNow: "Loslassen zum Setzen",
    uploading: "Lade hoch …",
    noKeyHint: "Ohne SteamGridDB-Schlüssel sucht der Helfer nur im Steam-Shop und bei libretro. Schlüssel unter „Status & Login“.",
    resetToAuto: "Auf automatisch zurücksetzen",
    current: (kind: string) => `Aktuell: ${kind}`,
    currentCustom: "eigenes",
    currentAutomatic: "automatisch",
    noPicture: "Kein Bild",
    apply: (kind: string) => `Als ${kind} setzen`,
    applied: (kind: string) => `${kind} gesetzt.`,
    notAnImage: "Das ist kein Bild.",
    tooLarge: "Bild zu groß (höchstens 15 MB).",
  },

  devices:
  {
    title: "Geräte",
    lead: "Steam Deck, Handy oder TV mit Moonlight an diesem PC anmelden.",
    pairTitle: "Neues Gerät koppeln",
    step1: "In Moonlight auf dem Gerät diesen PC wählen (oder im Albedo-Launcher „Koppeln“).",
    step2: "Die vierstellige PIN, die das Gerät zeigt, hier eintippen.",
    waiting: "Wartet aufs Koppeln",
    noneWaiting: "Noch kein Gerät wartet. Wähle den PC in Moonlight.",
    pin: "PIN",
    deviceName: "Name für das Gerät",
    pair: "Koppeln",
    paired: (name: string) => `„${name}“ ist gekoppelt.`,
    pairedTitle: "Gekoppelte Geräte",
    none: "Noch kein Gerät gekoppelt.",
    reallyRemove: "Wirklich?",
    unpaired: (name: string) => `„${name}“ ist entkoppelt.`,
    unpairHint: "Ein entferntes Gerät muss neu gekoppelt werden, bevor es wieder streamen kann.",
  },

  display:
  {
    title: "Bildschirm",
    lead: "Auf welchem Bildschirm am PC ein Stream läuft, stellst du pro Profil auf dem Deck ein („Bildschirm am PC“). Hier richtest du die Wege ein und probierst sie aus.",
    unavailable: "Die Bildschirme lassen sich gerade nicht lesen:",
    routeNames:
    {
      virtual: "Virtueller Anschluss",
      dummy: "Dummy-Stecker",
      main: "Hauptmonitor",
    } as Record<string, string>,
    routeLeads:
    {
      virtual: "Ein freier Anschluss bekommt ein eigenes EDID und gilt als Monitor, ganz ohne Stecker. Nur AMD (Intel vielleicht).",
      dummy: "Ein HDMI- oder DP-Dummy-Stecker steckt in der Grafikkarte und gibt sich als Monitor aus. Geht mit jeder Grafikkarte.",
      main: "Kein zweiter Bildschirm: der Hauptmonitor wechselt für den Stream nur seine Auflösung.",
    } as Record<string, string>,
    setUp: "Eingerichtet",
    notSetUp: "Nicht eingerichtet",
    connected: "verbunden",
    notConnected: "nicht verbunden",
    automatic: "Automatisch",
    automaticPicks: "wählt gerade",
    automaticNothing: "Nicht umschalten",
    automaticHint: "Profile auf „Automatisch“: virtueller Anschluss, sonst Dummy-Stecker, sonst wird nichts umgeschaltet.",
    connector: "Anschluss",
    noDummy: "Keiner",
    primaryMonitor: (output: string) => `Automatisch (primärer Monitor${output ? ": " + output : ""})`,
    noConnectedOutputs: "Kein weiterer verbundener Ausgang. Steck den Dummy-Stecker ein und lies neu ein.",
    savedOutput: (route: string, output: string) => `${route}: ${output} gespeichert.`,
    removedOutput: (route: string) => `${route}: Auswahl entfernt.`,
    modes: (count: number) => `Modi (${count})`,
    noModes: "Keine Modi gemeldet.",
    addModeLabel: "Modus hinzufügen",
    addModePlaceholder: "z. B. 2560x1600@90",
    addMode: "Hinzufügen",
    addModeHint: "Kommt ins EDID des virtuellen Monitors. Dafür fragt KDE hier am PC nach deinem Passwort.",
    badMode: "Bitte als Breite x Höhe @ Hz eingeben, z. B. 2560x1600@90.",
    modeStates:
    {
      waiting: (mode: string) => `${mode}: Passwortabfrage ist am PC offen …`,
      done: (mode: string) => `${mode} ist da.`,
      reboot: (mode: string) => `${mode} ist installiert, KWin zeigt es nach Neustart oder neuer Anmeldung.`,
      cancelled: (mode: string) => `${mode}: Passwortabfrage abgebrochen.`,
      failed: (mode: string) => `${mode} ging nicht:`,
      dryRun: (mode: string) => `${mode}: Probelauf, nichts installiert.`,
    },
    dummyModesHint: "Die Modi kommen aus dem Stecker selbst (seinem EDID). Albedo kann dort keine hinzufügen, nur ein anderer Stecker hat andere.",
    mainModesHint: "Ein echter Monitor kann nur, was er selbst meldet. Hat er keinen Modus in der Bildform des Geräts, behält er beim Stream seinen eigenen.",
    setupTitle: "Einrichten",
    setupLead: "Braucht Root-Rechte (EDID unter /etc, systemd-Dienst) und fragt nach dem Anschluss. Im Terminal ausführen:",
    removeTitle: "Entfernen",
    removeLead: "Nimmt EDID und Dienst wieder weg (sudo), der Anschluss ist danach wieder frei:",
    showRemove: "Entfernen …",
    copy: "Kopieren",
    copied: "Befehl kopiert.",
    afterSetup: "Danach hier „Neu einlesen“.",
    test: "Testen",
    testMode: "Testmodus",
    standardMode: "1280×800 @ 60 (Standard)",
    testWarningTitle: "Die Monitore schalten gleich um",
    testWarningExclusive: (output: string) => `Alle anderen Monitore gehen für 10 Sekunden aus, nur ${output} bleibt an. Du siehst in der Zeit nichts. Danach kommt alles von selbst zurück.`,
    testWarningMain: (output: string) => `${output} wechselt für 10 Sekunden die Auflösung, danach zurück. Fenster können dabei kurz springen.`,
    testWarningStream: "Nicht während eines Streams testen.",
    switchNow: "Jetzt umschalten",
    testStates:
    {
      switching: "Schaltet um …",
      showing: (output: string, seconds: number) => `Zeigt ${output}, zurück in ${seconds} s …`,
      restoring: "Schaltet zurück …",
    },
    testDryRun: "Probelauf (ALBEDO_DRY_RUN): nichts wurde wirklich umgeschaltet.",
  },

  status:
  {
    title: "Status & Login",
    companion: "Helfer für das Deck",
    running: "Läuft",
    notRunning: "Läuft nicht",
    notRunningHint: "Port belegt? Albedo Companion beenden (Tray) und neu starten",
    sunshine: "Sunshine",
    connected: "Verbunden",
    problem: "Problem",
    blocked: "Hinzufügen und Entfernen geht erst mit Login",
    monitor: "Bildschirm für Streams",
    modesCount: (count: number) => `${count} Modi`,
    upTo: (mode: string) => `bis ${mode}`,
    unknown: "Unbekannt",
    loginTitle: "Sunshine-Login",
    loginLead: "Trag denselben Benutzer ein wie in der Sunshine-Weboberfläche.",
    user: "Benutzer",
    password: "Passwort",
    loginHelp: "Wird erst geprüft, dann gespeichert. Das Passwort bleibt auf diesem PC.",
    saveLogin: "Prüfen und speichern",
    loginSaved: "Sunshine-Login gespeichert.",
    settings: "Einstellungen",
    language: "Sprache",
    system: "System",
    gridDbKey: "SteamGridDB-Schlüssel (optional)",
    gridDbPlaceholder: "Für mehr Bilder in der Bildersuche",
    gridDbGetKey: "Schlüssel holen",
    gridDbNewKey: "Neuen Schlüssel eingeben, ersetzt den gespeicherten",
    gridDbRemove: "Entfernen",
    gridDbSaved: (lastCharacters: string) => "Gespeichert (…" + lastCharacters + "), gilt auch für das Steam Deck.",
    gridDbNeedsCompanion: "Der Schlüssel liegt beim Helfer, der gerade nicht antwortet.",
    gridDbChecking: "Prüfe Schlüssel …",
    gridDbWorks: "Funktioniert ✓",
  },
};

export type TextTable = typeof germanTexts;

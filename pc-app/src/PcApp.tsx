import { Component } from "react";
import { UiLanguage, UiText } from "./i18n/UiText";
import {
  ArtKind,
  ArtSearchResult,
  DisplayModes,
  DisplayRouteTarget,
  DisplayTestStatus,
  Health,
  ModeRequestStatus,
  UpdateStatus,
  Library,
  LibraryEntry,
  PairedClient,
  PendingPairing,
} from "./model/CompanionTypes";
import { AppWindow } from "./services/AppWindow";
import { Companion } from "./services/Companion";
import { ArtDialog } from "./views/ArtDialog";
import { DevicesScreen } from "./views/DevicesScreen";
import { DisplayScreen } from "./views/DisplayScreen";
import { LibraryScreen } from "./views/LibraryScreen";
import { Sidebar } from "./views/Sidebar";
import { StatusScreen } from "./views/StatusScreen";
import { TitleBar } from "./views/TitleBar";
import { Toast } from "./views/Toast";

export type Screen = "library" | "devices" | "display" | "status";

/** Test mode when none is picked: the Steam Deck's own screen. */
export const STANDARD_TEST_MODE = "1280x800@60";

/** Chip filters besides the groups. */
export const FILTER_ALL = "\u0000all";
export const FILTER_IN_SUNSHINE = "\u0000sunshine";

export interface ArtDialogState
{
  kind: ArtKind;
  query: string;
  searching: boolean;
  result: ArtSearchResult | null;
  /** "" = every source. */
  sourceFilter: string;
  selectedUrl: string | null;
  busy: boolean;
  dragOver: boolean;
}

export interface LibrarySection
{
  group: string;
  custom: boolean;
  entries: LibraryEntry[];
  inSunshineCount: number;
  totalInGroup: number;
}

export interface PcAppState
{
  screen: Screen;
  /** "" = system language; stored in ~/.config/albedo-companion/ui-language. */
  language: UiLanguage | "";
  /** Update channel: true also offers beta releases; stored in ~/.config/albedo-companion/update-channel. */
  betaUpdates: boolean;
  /** Last four characters of the companion's SteamGridDB key, "" = none, null = not known (companion down). */
  steamGridDbKeyHint: string | null;
  /** What is typed into the key field; stored in the companion once typing pauses. */
  steamGridDbKeyDraft: string;
  health: Health | null;
  /** Self-update state; null until the companion answered. */
  update: UpdateStatus | null;
  companionDown: boolean;
  library: Library | null;
  /** Routes, outputs and modes; null when the monitors can't be read (`displayProblem` says why). */
  displayModes: DisplayModes | null;
  displayProblem: string | null;
  displayTest: DisplayTestStatus | null;
  /** The route whose test warning is open. */
  displayTestConfirm: DisplayRouteTarget | null;
  /** Picked test mode per route, "1280x800@60" form. */
  displayTestModes: Partial<Record<DisplayRouteTarget, string>>;
  newVirtualMode: string;
  modeRequest: ModeRequestStatus | null;
  /** The virtual card shows its remove command. */
  showVirtualRemove: boolean;
  groupFilter: string;
  searchText: string;
  selectedId: string | null;
  groupMenuOpen: boolean;
  newGroupName: string;
  busy: boolean;
  /** Goes up after every picture change, part of the picture URLs. */
  artVersion: number;
  artDialog: ArtDialogState | null;
  clients: PairedClient[] | null;
  /** Null when Sunshine has no list of waiting devices. */
  pairings: PendingPairing[] | null;
  selectedPairingId: string | null;
  pin: string;
  deviceName: string;
  confirmUnpairUuid: string | null;
  loginUser: string;
  loginPassword: string;
  toast: { text: string; error: boolean } | null;
  /** Result of the last SteamGridDB key check: "" = not checked, "checking", "ok", or the error. */
  steamGridDbKeyCheck: string;
  /** The window fills the screen: the title bar shows the restore glyph, the frame line goes away. */
  windowMaximized: boolean;
}

interface PcAppProps
{
  language: UiLanguage | "";
}

/** Root of the PC app: owns all state and every action; the views only render and call these methods. */
export default class PcApp extends Component<PcAppProps, PcAppState>
{
  private static readonly PAIRING_POLL_MILLISECONDS = 2000;
  private static readonly TOAST_MILLISECONDS = 4000;
  private static readonly CHANNEL_CHECK_MILLISECONDS = 4000;

  private static readonly KEY_CHECK_DELAY_MILLISECONDS = 800;

  private pairingPollTimer: number | undefined;
  private keyCheckTimer: number | undefined;
  private toastTimer: number | undefined;
  private updatePollTimer: number | undefined;
  private displayPollTimer: number | undefined;

  public constructor(props: PcAppProps)
  {
    super(props);
    this.state =
    {
      screen: "library",
      language: props.language,
      betaUpdates: false,
      steamGridDbKeyHint: null,
      steamGridDbKeyDraft: "",
      health: null,
      update: null,
      companionDown: false,
      library: null,
      displayModes: null,
      displayProblem: null,
      displayTest: null,
      displayTestConfirm: null,
      displayTestModes: {},
      newVirtualMode: "",
      modeRequest: null,
      showVirtualRemove: false,
      groupFilter: FILTER_ALL,
      searchText: "",
      selectedId: null,
      groupMenuOpen: false,
      newGroupName: "",
      busy: false,
      artVersion: Date.now(),
      artDialog: null,
      clients: null,
      pairings: null,
      selectedPairingId: null,
      pin: "",
      deviceName: "Steam Deck",
      confirmUnpairUuid: null,
      loginUser: "",
      loginPassword: "",
      toast: null,
      steamGridDbKeyCheck: "",
      windowMaximized: false,
    };
    UiText.use(this.state.language);
  }

  public componentDidMount(): void
  {
    void Companion.setLanguage(UiText.language).then(() => this.reloadAll());
    // The Deck can switch the update channel too: show its value when the window comes back.
    window.addEventListener("focus", this.reloadUpdateOnFocus);
    void AppWindow.watchMaximized((maximized) => this.setState({ windowMaximized: maximized }));
  }

  private readonly reloadUpdateOnFocus = (): void =>
  {
    void this.reloadUpdate();
  };

  public componentWillUnmount(): void
  {
    window.removeEventListener("focus", this.reloadUpdateOnFocus);
    window.clearInterval(this.pairingPollTimer);
    window.clearTimeout(this.toastTimer);
    window.clearTimeout(this.keyCheckTimer);
    window.clearTimeout(this.updatePollTimer);
    window.clearTimeout(this.displayPollTimer);
  }

  public render()
  {
    UiText.use(this.state.language);
    return (
      <div className={"frame" + (this.state.windowMaximized ? " maximized" : "")}>
        <TitleBar app={this} state={this.state} />
        <div className="win" onClick={() => this.closeGroupMenu()}>
          <Sidebar app={this} state={this.state} />
          {this.state.screen === "library" && <LibraryScreen app={this} state={this.state} />}
          {this.state.screen === "devices" && <DevicesScreen app={this} state={this.state} />}
          {this.state.screen === "display" && <DisplayScreen app={this} state={this.state} />}
          {this.state.screen === "status" && <StatusScreen app={this} state={this.state} />}
          {this.state.artDialog && <ArtDialog app={this} state={this.state} dialog={this.state.artDialog} />}
          {this.state.toast && <Toast text={this.state.toast.text} error={this.state.toast.error} />}
        </div>
      </div>
    );
  }

  // ------------------------------------------------------------ window

  public async minimizeWindow(): Promise<void>
  {
    await AppWindow.minimize();
  }

  public async toggleMaximizeWindow(): Promise<void>
  {
    await AppWindow.toggleMaximize();
  }

  public async closeWindow(): Promise<void>
  {
    await AppWindow.close();
  }

  // ------------------------------------------------------------ loading

  public async reloadAll(): Promise<void>
  {
    try
    {
      const health = await Companion.health();
      this.setState({ health, companionDown: false });
    }
    catch
    {
      this.setState({ health: null, companionDown: true });
      return;
    }
    await Promise.all([this.reloadLibrary(), this.reloadDisplayModes(), this.reloadSteamGridDbKey(), this.reloadUpdate()]);
  }

  // ------------------------------------------------------------ self-update

  /** Reads the update state; while an install runs it asks again every second (the window closes with the restart). */
  public async reloadUpdate(): Promise<void>
  {
    window.clearTimeout(this.updatePollTimer);
    try
    {
      const update = await Companion.updateStatus();
      this.setState({ update, betaUpdates: update.betaUpdates });
      if (update.state === "downloading" || update.state === "installing" || update.state === "postponed")
      {
        this.updatePollTimer = window.setTimeout(() => void this.reloadUpdate(), 1000);
      }
    }
    catch
    {
      this.setState({ update: null });
    }
  }

  public async installUpdate(): Promise<void>
  {
    try
    {
      this.setState({ update: await Companion.installUpdate() });
      this.updatePollTimer = window.setTimeout(() => void this.reloadUpdate(), 1000);
    }
    catch (error)
    {
      this.showError(error);
    }
  }

  public async reloadLibrary(): Promise<void>
  {
    try
    {
      const library = await Companion.library();
      const selectedStillThere = library.entries.some((entry) => entry.id === this.state.selectedId);
      this.setState({
        library,
        companionDown: false,
        selectedId: selectedStillThere ? this.state.selectedId : (library.entries[0]?.id ?? null),
      });
    }
    catch (error)
    {
      this.showError(error);
    }
  }

  public async reloadDisplayModes(): Promise<void>
  {
    try
    {
      this.setState({ displayModes: await Companion.displayModes(), displayProblem: null });
    }
    catch (error)
    {
      this.setState({ displayModes: null, displayProblem: String(error) });
    }
  }

  // ------------------------------------------------------------ navigation

  public showScreen(screen: Screen): void
  {
    window.clearInterval(this.pairingPollTimer);
    this.setState({ screen, confirmUnpairUuid: null });
    if (screen === "status")
    {
      void this.reloadSteamGridDbKey().then((keyHint) => this.checkSteamGridDbKey(keyHint));
    }
    if (screen === "display")
    {
      void this.reloadDisplayModes();
      void this.pollDisplayStatus();
    }
    if (screen === "devices")
    {
      void this.reloadDevices();
      this.pairingPollTimer = window.setInterval(() => void this.reloadPairings(), PcApp.PAIRING_POLL_MILLISECONDS);
    }
  }

  // ------------------------------------------------------------ display routes

  /** The route as the companion describes it, null when it isn't set up. */
  public displayRoute(target: DisplayRouteTarget)
  {
    return this.state.displayModes?.routes.find((route) => route.target === target) ?? null;
  }

  /** Dummy plug or main monitor; null = none / the primary monitor. Saved in sunshine-match-client.conf. */
  public async setDisplayOutput(field: "dummy" | "main", outputName: string | null): Promise<void>
  {
    await this.runBusy(async () =>
    {
      const displayModes = await Companion.setDisplayOutput(field, outputName);
      this.setState({ displayModes, displayProblem: null });
      const texts = UiText.current.display;
      const routeName = texts.routeNames[field];
      this.showToast(outputName ? texts.savedOutput(routeName, outputName) : texts.removedOutput(routeName));
    });
  }

  public async setKeepMainMonitor(keepMain: boolean): Promise<void>
  {
    await this.runBusy(async () =>
    {
      const displayModes = await Companion.setKeepMainMonitor(keepMain);
      this.setState({ displayModes, displayProblem: null });
      this.showToast(UiText.current.display.keepMainSaved(keepMain));
    });
  }

  public chooseTestMode(target: DisplayRouteTarget, modeText: string): void
  {
    this.setState({ displayTestModes: { ...this.state.displayTestModes, [target]: modeText } });
  }

  public askDisplayTest(target: DisplayRouteTarget): void
  {
    this.setState({ displayTestConfirm: target });
  }

  public cancelDisplayTest(): void
  {
    this.setState({ displayTestConfirm: null });
  }

  public async startDisplayTest(): Promise<void>
  {
    const target = this.state.displayTestConfirm;
    if (!target)
    {
      return;
    }
    const mode = PcApp.parseMode(this.state.displayTestModes[target] ?? STANDARD_TEST_MODE);
    this.setState({ displayTestConfirm: null });
    if (!mode)
    {
      return;
    }
    try
    {
      this.setState({ displayTest: await Companion.startDisplayTest(target, mode.width, mode.height, mode.refreshRate) });
      this.displayPollTimer = window.setTimeout(() => void this.pollDisplayStatus(), 1000);
    }
    catch (error)
    {
      this.showError(error);
    }
  }

  public setNewVirtualMode(newVirtualMode: string): void
  {
    this.setState({ newVirtualMode });
  }

  public async addVirtualMode(): Promise<void>
  {
    const mode = PcApp.parseMode(this.state.newVirtualMode);
    if (!mode)
    {
      this.showToast(UiText.current.display.badMode, true);
      return;
    }
    try
    {
      this.setState({ modeRequest: await Companion.addVirtualMode(mode.width, mode.height, mode.refreshRate), newVirtualMode: "" });
      this.displayPollTimer = window.setTimeout(() => void this.pollDisplayStatus(), 1000);
    }
    catch (error)
    {
      this.showError(error);
    }
  }

  public toggleVirtualRemove(): void
  {
    this.setState({ showVirtualRemove: !this.state.showVirtualRemove });
  }

  public copyCommand(command: string): void
  {
    navigator.clipboard.writeText(command)
      .then(() => this.showToast(UiText.current.display.copied))
      .catch((error) => this.showError(error));
  }

  /** Test and mode request status; asks again every second while one of them runs, reloads the routes when it ends. */
  private async pollDisplayStatus(): Promise<void>
  {
    window.clearTimeout(this.displayPollTimer);
    const wasRunning = this.displayWorkRunning();
    try
    {
      const [displayTest, modeRequest] = await Promise.all([Companion.displayTestStatus(), Companion.modeRequestStatus()]);
      this.setState({ displayTest, modeRequest });
    }
    catch
    {
      // The companion is down or older; the screen shows what it had.
      return;
    }
    if (this.displayWorkRunning())
    {
      this.displayPollTimer = window.setTimeout(() => void this.pollDisplayStatus(), 1000);
    }
    else if (wasRunning)
    {
      await this.reloadDisplayModes();
    }
  }

  private displayWorkRunning(): boolean
  {
    const testState = this.state.displayTest?.state;
    return testState === "switching" || testState === "showing" || testState === "restoring" || this.state.modeRequest?.state === "waiting";
  }

  /** "2560x1600@90" (also with ×, spaces or "Hz") → the numbers, null when it isn't a mode. */
  public static parseMode(modeText: string): { width: number; height: number; refreshRate: number } | null
  {
    const match = /^\s*(\d{3,4})\s*[x×]\s*(\d{3,4})\s*@\s*(\d{2,3})\s*(hz)?\s*$/i.exec(modeText);
    if (!match)
    {
      return null;
    }
    return { width: Number(match[1]), height: Number(match[2]), refreshRate: Number(match[3]) };
  }

  // ------------------------------------------------------------ library

  public setGroupFilter(groupFilter: string): void
  {
    this.setState({ groupFilter });
  }

  public setSearchText(searchText: string): void
  {
    this.setState({ searchText });
  }

  public selectEntry(entryId: string): void
  {
    this.setState({ selectedId: entryId, groupMenuOpen: false, newGroupName: "" });
  }

  public selectedEntry(): LibraryEntry | null
  {
    return this.state.library?.entries.find((entry) => entry.id === this.state.selectedId) ?? null;
  }

  /** Every group in the order the companion sorts them. */
  public groups(): string[]
  {
    const groups: string[] = [];
    for (const entry of this.state.library?.entries ?? [])
    {
      if (!groups.includes(entry.group))
      {
        groups.push(entry.group);
      }
    }
    return groups;
  }

  /** Groups the group menu offers: the shown ones plus detected groups no entry is in any more. */
  public groupChoices(): string[]
  {
    const choices = this.groups();
    for (const entry of this.state.library?.entries ?? [])
    {
      if (!choices.includes(entry.detectedGroup))
      {
        choices.push(entry.detectedGroup);
      }
    }
    return choices;
  }

  /** Groups a user created: they appear on entries only as a changed group, never as a detected one. */
  public isOwnGroup(group: string): boolean
  {
    const entries = this.state.library?.entries ?? [];
    return !entries.some((entry) => entry.detectedGroup === group);
  }

  public entriesInGroup(group: string): LibraryEntry[]
  {
    return (this.state.library?.entries ?? []).filter((entry) => entry.group === group);
  }

  /** What the grid shows: the chip filter and the search applied, grouped. */
  public visibleSections(): LibrarySection[]
  {
    const searchWords = this.state.searchText.toLowerCase().split(/\s+/).filter((word) => word.length > 0);
    const sections: LibrarySection[] = [];
    for (const group of this.groups())
    {
      const groupEntries = this.entriesInGroup(group);
      const groupMatches = this.state.groupFilter === FILTER_ALL
        || this.state.groupFilter === FILTER_IN_SUNSHINE
        || this.state.groupFilter === group;
      if (!groupMatches)
      {
        continue;
      }
      const shownEntries = groupEntries.filter((entry) =>
      {
        const sunshineMatches = this.state.groupFilter !== FILTER_IN_SUNSHINE || entry.inSunshine;
        const lowerName = entry.name.toLowerCase();
        return sunshineMatches && searchWords.every((word) => lowerName.includes(word));
      });
      if (shownEntries.length > 0)
      {
        sections.push({
          group,
          custom: this.isOwnGroup(group),
          entries: shownEntries,
          inSunshineCount: groupEntries.filter((entry) => entry.inSunshine).length,
          totalInGroup: groupEntries.length,
        });
      }
    }
    return sections;
  }

  public async addSelectedToSunshine(): Promise<void>
  {
    const entry = this.selectedEntry();
    if (!entry)
    {
      return;
    }
    await this.runBusy(async () =>
    {
      const appName = await Companion.addApp(entry.id);
      this.showToast(UiText.current.entry.added(appName));
      await this.reloadLibrary();
    });
  }

  public async removeSelectedFromSunshine(): Promise<void>
  {
    const entry = this.selectedEntry();
    if (!entry)
    {
      return;
    }
    await this.runBusy(async () =>
    {
      await Companion.removeApp(entry.name);
      this.showToast(UiText.current.entry.removed(entry.name));
      await this.reloadLibrary();
    });
  }

  // ------------------------------------------------------------ group of the selected entry

  public toggleGroupMenu(): void
  {
    this.setState({ groupMenuOpen: !this.state.groupMenuOpen, newGroupName: "" });
  }

  public closeGroupMenu(): void
  {
    if (this.state.groupMenuOpen)
    {
      this.setState({ groupMenuOpen: false });
    }
  }

  public setNewGroupName(newGroupName: string): void
  {
    this.setState({ newGroupName });
  }

  /** null = back to the detected group. */
  public async moveSelectedToGroup(group: string | null): Promise<void>
  {
    const entry = this.selectedEntry();
    const trimmedGroup = group?.trim() ?? null;
    if (!entry || trimmedGroup === "")
    {
      return;
    }
    this.setState({ groupMenuOpen: false, newGroupName: "" });
    await this.runBusy(async () =>
    {
      await Companion.setGroup(entry.id, trimmedGroup);
      this.showToast(UiText.current.entry.groupChanged(trimmedGroup ?? entry.detectedGroup));
      await this.reloadLibrary();
    });
  }

  // ------------------------------------------------------------ pictures

  public pictureUrl(kind: ArtKind, entryId: string): string
  {
    return Companion.pictureUrl(kind, entryId, this.state.artVersion);
  }

  public async resetPicture(kind: ArtKind): Promise<void>
  {
    const entry = this.selectedEntry();
    if (!entry)
    {
      return;
    }
    await this.runBusy(async () =>
    {
      await Companion.resetArt(entry.id, kind);
      this.showToast(UiText.current.entry.resetDone(UiText.current.artKinds[kind]));
      await this.afterPictureChange();
    });
  }

  public openArtDialog(kind: ArtKind = "cover"): void
  {
    const entry = this.selectedEntry();
    if (!entry)
    {
      return;
    }
    this.setState({
      artDialog: {
        kind,
        query: entry.name,
        searching: false,
        result: null,
        sourceFilter: "",
        selectedUrl: null,
        busy: false,
        dragOver: false,
      },
    }, () => void this.searchArt());
  }

  public closeArtDialog(): void
  {
    this.setState({ artDialog: null });
  }

  public setArtKind(kind: ArtKind): void
  {
    this.updateArtDialog({ kind, result: null, selectedUrl: null, sourceFilter: "" });
    window.setTimeout(() => void this.searchArt());
  }

  public setArtQuery(query: string): void
  {
    this.updateArtDialog({ query });
  }

  public setArtSourceFilter(sourceFilter: string): void
  {
    this.updateArtDialog({ sourceFilter });
  }

  public selectArtCandidate(imageUrl: string): void
  {
    this.updateArtDialog({ selectedUrl: imageUrl });
  }

  public setArtDragOver(dragOver: boolean): void
  {
    if (this.state.artDialog?.dragOver !== dragOver)
    {
      this.updateArtDialog({ dragOver });
    }
  }

  public async searchArt(): Promise<void>
  {
    const entry = this.selectedEntry();
    const dialog = this.state.artDialog;
    if (!entry || !dialog)
    {
      return;
    }
    this.updateArtDialog({ searching: true, selectedUrl: null });
    // The exact Steam game only while the search text is still the entry's name.
    const entryIdForSearch = dialog.query === entry.name ? entry.id : "";
    let result: ArtSearchResult;
    try
    {
      result = await Companion.searchArt(dialog.query, entryIdForSearch, entry.system, dialog.kind);
    }
    catch (error)
    {
      result = { candidates: [], problem: String(error) };
    }
    this.updateArtDialog({ searching: false, result });
  }

  public async applySelectedArt(): Promise<void>
  {
    const entry = this.selectedEntry();
    const dialog = this.state.artDialog;
    if (!entry || !dialog?.selectedUrl)
    {
      return;
    }
    const imageUrl = dialog.selectedUrl;
    await this.runArtUpload(() => Companion.applyArt(entry.id, dialog.kind, imageUrl));
  }

  /** A file from the file picker or dropped onto the dialog. */
  public async uploadArtFile(file: File | undefined): Promise<void>
  {
    this.setArtDragOver(false);
    const entry = this.selectedEntry();
    const dialog = this.state.artDialog;
    if (!entry || !dialog || !file)
    {
      return;
    }
    if (!file.type.startsWith("image/"))
    {
      this.showToast(UiText.current.art.notAnImage, true);
      return;
    }
    if (file.size > 15 * 1024 * 1024)
    {
      this.showToast(UiText.current.art.tooLarge, true);
      return;
    }
    const imageBytes = await file.arrayBuffer();
    await this.runArtUpload(() => Companion.uploadArt(entry.id, dialog.kind, imageBytes));
  }

  public async resetArtFromDialog(): Promise<void>
  {
    const dialog = this.state.artDialog;
    if (dialog)
    {
      // Stays open: the automatic picture shows up as the current one right away.
      await this.resetPicture(dialog.kind);
    }
  }

  private async runArtUpload(upload: () => Promise<void>): Promise<void>
  {
    const kind = this.state.artDialog?.kind ?? "cover";
    this.updateArtDialog({ busy: true });
    try
    {
      await upload();
      // The dialog stays open on the same game, so the next kind (cover, title art, logo) is one click away.
      this.updateArtDialog({ busy: false, selectedUrl: null });
      this.showToast(UiText.current.art.applied(UiText.current.artKinds[kind]));
      await this.afterPictureChange();
    }
    catch (error)
    {
      this.updateArtDialog({ busy: false });
      this.showError(error);
    }
  }

  private async afterPictureChange(): Promise<void>
  {
    this.setState({ artVersion: Date.now() });
    await this.reloadLibrary();
  }

  private updateArtDialog(change: Partial<ArtDialogState>): void
  {
    this.setState((previous) => ({
      artDialog: previous.artDialog ? { ...previous.artDialog, ...change } : null,
    }));
  }

  // ------------------------------------------------------------ devices

  public async reloadDevices(): Promise<void>
  {
    await this.reloadPairings();
    try
    {
      this.setState({ clients: await Companion.pairedClients() });
    }
    catch (error)
    {
      this.setState({ clients: null });
      this.showError(error);
    }
  }

  private async reloadPairings(): Promise<void>
  {
    const pairings = await Companion.pendingPairings();
    const selectedStillWaiting = pairings?.some((pairing) => pairing.id === this.state.selectedPairingId) ?? false;
    let selectedPairingId = selectedStillWaiting ? this.state.selectedPairingId : null;
    if (!selectedPairingId && pairings && pairings.length === 1)
    {
      selectedPairingId = pairings[0].id;
    }
    const pickedPairing = pairings?.find((pairing) => pairing.id === selectedPairingId);
    const deviceNameUntouched = this.state.deviceName === "Steam Deck" || this.state.deviceName === "";
    this.setState({
      pairings,
      selectedPairingId,
      deviceName: pickedPairing?.name && deviceNameUntouched ? pickedPairing.name : this.state.deviceName,
    });
  }

  public selectPairing(pairingId: string): void
  {
    this.setState({ selectedPairingId: pairingId });
  }

  public setPin(pin: string): void
  {
    this.setState({ pin: pin.replace(/\D/g, "").slice(0, 4) });
  }

  public setDeviceName(deviceName: string): void
  {
    this.setState({ deviceName });
  }

  public async pair(): Promise<void>
  {
    const deviceName = this.state.deviceName.trim() || "Moonlight";
    await this.runBusy(async () =>
    {
      await Companion.pair(this.state.pin, deviceName, this.state.selectedPairingId);
      this.setState({ pin: "" });
      this.showToast(UiText.current.devices.paired(deviceName));
      await this.reloadDevices();
    });
  }

  /** First press asks, the second removes. */
  public async unpair(client: PairedClient): Promise<void>
  {
    if (this.state.confirmUnpairUuid !== client.uuid)
    {
      this.setState({ confirmUnpairUuid: client.uuid });
      return;
    }
    this.setState({ confirmUnpairUuid: null });
    await this.runBusy(async () =>
    {
      await Companion.unpair(client.uuid);
      this.showToast(UiText.current.devices.unpaired(client.name));
      await this.reloadDevices();
    });
  }

  public cancelUnpair(): void
  {
    this.setState({ confirmUnpairUuid: null });
  }

  // ------------------------------------------------------------ status and settings

  public setLoginUser(loginUser: string): void
  {
    this.setState({ loginUser });
  }

  public setLoginPassword(loginPassword: string): void
  {
    this.setState({ loginPassword });
  }

  public async saveSunshineLogin(): Promise<void>
  {
    await this.runBusy(async () =>
    {
      await Companion.setSunshineLogin(this.state.loginUser.trim(), this.state.loginPassword);
      this.setState({ loginPassword: "" });
      this.showToast(UiText.current.status.loginSaved);
      await this.reloadLibrary();
    });
  }

  public changeLanguage(language: UiLanguage | ""): void
  {
    UiText.use(language);
    // Names, groups and errors from the companion come in the new language, so a group filter
    // ("Nicht-Steam" → "Non-Steam") would no longer match.
    this.setState({ language, groupFilter: FILTER_ALL });
    Companion.saveLanguageSetting(language).catch((error) => this.showToast(String(error), true));
    void Companion.setLanguage(UiText.language).then(() => this.reloadAll());
  }

  public async changeBetaUpdates(betaUpdates: boolean): Promise<void>
  {
    if (betaUpdates === this.state.betaUpdates)
    {
      return;
    }
    try
    {
      const update = await Companion.setBetaUpdates(betaUpdates);
      this.setState({ update, betaUpdates: update.betaUpdates });
      // The check asks GitHub in the background; its answer is there a moment later.
      window.setTimeout(() => void this.reloadUpdate(), PcApp.CHANNEL_CHECK_MILLISECONDS);
    }
    catch (error)
    {
      this.showToast(String(error), true);
    }
  }

  /** Which key the companion holds (shared with the Deck); the key itself never comes back. */
  public async reloadSteamGridDbKey(): Promise<string | null>
  {
    let keyHint: string | null = null;
    try
    {
      keyHint = await Companion.steamGridDbKeyHint();
    }
    catch
    {
      // Stays null: the companion is not answering.
    }
    this.setState({ steamGridDbKeyHint: keyHint });
    return keyHint;
  }

  public changeSteamGridDbKeyDraft(draft: string): void
  {
    this.setState({ steamGridDbKeyDraft: draft, steamGridDbKeyCheck: "" });
    // Stored and checked once typing pauses, not on every key press; an empty field keeps the stored key.
    window.clearTimeout(this.keyCheckTimer);
    if (draft !== "")
    {
      this.keyCheckTimer = window.setTimeout(() => void this.saveSteamGridDbKey(draft), PcApp.KEY_CHECK_DELAY_MILLISECONDS);
    }
  }

  private async saveSteamGridDbKey(key: string): Promise<void>
  {
    try
    {
      await Companion.setSteamGridDbKey(key);
    }
    catch (error)
    {
      this.setState({ steamGridDbKeyCheck: String(error) });
      return;
    }
    await this.checkSteamGridDbKey(await this.reloadSteamGridDbKey());
  }

  public async removeSteamGridDbKey(): Promise<void>
  {
    window.clearTimeout(this.keyCheckTimer);
    try
    {
      await Companion.setSteamGridDbKey("");
      this.setState({ steamGridDbKeyDraft: "", steamGridDbKeyCheck: "" });
    }
    catch (error)
    {
      this.showToast(String(error), true);
    }
    await this.reloadSteamGridDbKey();
  }

  /**
   * One real request through the companion with its stored key; the result shows under the key field.
   * `checkedHint` comes from `reloadSteamGridDbKey`, since right after it `this.state` may not have it yet.
   */
  public async checkSteamGridDbKey(checkedHint: string | null): Promise<void>
  {
    if (!checkedHint)
    {
      this.setState({ steamGridDbKeyCheck: "" });
      return;
    }
    this.setState({ steamGridDbKeyCheck: "checking" });
    let result: string;
    try
    {
      await Companion.testSteamGridDbKey();
      result = "ok";
    }
    catch (error)
    {
      result = String(error);
    }
    // A newer key may have been stored meanwhile; only its own check counts.
    if (this.state.steamGridDbKeyHint === checkedHint)
    {
      this.setState({ steamGridDbKeyCheck: result });
    }
  }

  public openSteamGridDbKeyPage(): void
  {
    void Companion.openSteamGridDbKeyPage();
  }

  // ------------------------------------------------------------ helpers

  private async runBusy(action: () => Promise<void>): Promise<void>
  {
    if (this.state.busy)
    {
      return;
    }
    this.setState({ busy: true });
    try
    {
      await action();
    }
    catch (error)
    {
      this.showError(error);
    }
    finally
    {
      this.setState({ busy: false });
    }
  }

  private showError(error: unknown): void
  {
    this.showToast(String(error), true);
  }

  private showToast(text: string, error: boolean = false): void
  {
    window.clearTimeout(this.toastTimer);
    this.setState({ toast: { text, error } });
    this.toastTimer = window.setTimeout(() => this.setState({ toast: null }), PcApp.TOAST_MILLISECONDS);
  }
}

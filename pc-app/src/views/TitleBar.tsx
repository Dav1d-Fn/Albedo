import { UiText } from "../i18n/UiText";
import PcApp, { PcAppState } from "../PcApp";
import appIcon from "../../src-tauri/icons/128x128.png";

/** Glyphs of the three window buttons (12×12 view box). */
const minimizePath = "M2 6h8";
const maximizePath = "M2.5 2.5h7v7h-7z";
const restorePath = "M2.5 4.5h5v5h-5zM4.5 4.5v-2h5v5h-2";
const closePath = "M2.5 2.5l7 7M9.5 2.5l-7 7";

function WindowGlyph({ path }: { path: string })
{
  return (
    <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.4"
      strokeLinejoin="round" aria-hidden="true">
      <path d={path} />
    </svg>
  );
}

/**
 * Own title bar instead of the system decoration: the whole bar drags the window and a
 * double click maximizes (Tauri's data-tauri-drag-region), the buttons don't drag.
 */
export function TitleBar({ app, state }: { app: PcApp; state: PcAppState })
{
  const texts = UiText.current.windowButtons;
  return (
    <header className="titlebar" data-tauri-drag-region="deep">
      <img className="ticon" src={appIcon} alt="" />
      <span className="tname">Albedo <span>{UiText.current.appSubtitle}</span></span>
      <div className="wbtns">
        <button type="button" className="wbtn" title={texts.minimize} aria-label={texts.minimize}
          onClick={() => void app.minimizeWindow()}>
          <WindowGlyph path={minimizePath} />
        </button>
        <button type="button" className="wbtn" title={state.windowMaximized ? texts.restore : texts.maximize}
          aria-label={state.windowMaximized ? texts.restore : texts.maximize}
          onClick={() => void app.toggleMaximizeWindow()}>
          <WindowGlyph path={state.windowMaximized ? restorePath : maximizePath} />
        </button>
        <button type="button" className="wbtn close" title={texts.close} aria-label={texts.close}
          onClick={() => void app.closeWindow()}>
          <WindowGlyph path={closePath} />
        </button>
      </div>
    </header>
  );
}

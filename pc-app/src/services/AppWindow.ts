import { getCurrentWindow } from "@tauri-apps/api/window";

/**
 * The app window without system decoration: the title bar's buttons end up here.
 * In a plain browser (npm run dev) every call does nothing.
 */
export class AppWindow
{
  private static readonly IN_TAURI = "__TAURI_INTERNALS__" in window;

  public static async minimize(): Promise<void>
  {
    if (AppWindow.IN_TAURI)
    {
      await getCurrentWindow().minimize();
    }
  }

  public static async toggleMaximize(): Promise<void>
  {
    if (AppWindow.IN_TAURI)
    {
      await getCurrentWindow().toggleMaximize();
    }
  }

  /** Closes the window like the system button did: the app keeps running in the tray. */
  public static async close(): Promise<void>
  {
    if (AppWindow.IN_TAURI)
    {
      await getCurrentWindow().close();
    }
  }

  /** Calls `onChange` now and after every resize with whether the window is maximized. */
  public static async watchMaximized(onChange: (maximized: boolean) => void): Promise<void>
  {
    if (!AppWindow.IN_TAURI)
    {
      return;
    }
    const appWindow = getCurrentWindow();
    onChange(await appWindow.isMaximized());
    await appWindow.onResized(async () =>
    {
      onChange(await appWindow.isMaximized());
    });
  }
}

import { UiText } from "../i18n/UiText";
import { StreamMode } from "./Types";

/** Formats stream modes and devices for display, e.g. "1440p · 120 FPS · 60 Mbit/s". */
export class ModeText
{

  /** "2560x1440" -> "1440p", "3840x2160" -> "4K". */
  public static shortResolution(resolution: string): string
  {
    const height = ModeText.size(resolution).height;
    return height >= 2160 ? "4K" : height + "p";
  }

  /** "2560x1440" -> "2560 × 1440". */
  public static prettyResolution(resolution: string): string
  {
    return resolution.replace("x", " × ");
  }

  public static size(resolution: string): { width: number; height: number }
  {
    const [width, height] = resolution.split("x").map(Number);
    return { width, height };
  }

  /** "1440p · 120" */
  public static label(mode: StreamMode): string
  {
    return ModeText.shortResolution(mode.resolution) + " · " + mode.fps;
  }

  /** "1440p · 120 FPS · 60 Mbit/s" or "1440p · 120 FPS · Automatisch" */
  public static spec(mode: StreamMode): string
  {
    return ModeText.label(mode) + " FPS · " + ModeText.bitrateSetting(mode);
  }

  /** "60 Mbit/s" (German) or "60 Mbps" (English). */
  public static bitrate(bitrateMbps: number): string
  {
    return bitrateMbps + " " + UiText.current.units.mbps;
  }

  /** What the profile is set to: "60 Mbit/s" or "Automatisch". */
  public static bitrateSetting(mode: StreamMode): string
  {
    return mode.automaticBitrate ? UiText.current.common.automaticBitrate : ModeText.bitrate(mode.bitrateMbps);
  }

  /** What a stream really starts with: "60 Mbit/s" or "35 Mbit/s (automatisch)". */
  public static startedBitrate(mode: StreamMode): string
  {
    const bitrateText = ModeText.bitrate(mode.bitrateMbps);
    return mode.automaticBitrate ? UiText.current.common.pickedAutomatically(bitrateText) : bitrateText;
  }

  /** `spec` with the bitrate the stream really starts with. */
  public static startedSpec(mode: StreamMode): string
  {
    return ModeText.label(mode) + " FPS · " + ModeText.startedBitrate(mode);
  }

  /** "HEVC · HDR" */
  public static extra(mode: StreamMode): string
  {
    return mode.codec + " · " + (mode.hdr ? "HDR" : "SDR");
  }
}

import { ModeText } from "./ModeText";
import { StreamMode } from "./Types";

/** Picks the bitrate for a profile on "Automatisch" from the measured network speed. */
export class AutomaticBitrate
{
  /**
   * Share of the measured speed a stream may use; the rest is for fluctuations and other devices.
   * Sunshine takes its error correction out of the bitrate, so nothing comes on top of it.
   */
  public static readonly networkShare = 0.75;

  /** Same limits and steps as the bitrate row in the editor. */
  public static readonly minimumMbps = 5;
  public static readonly maximumMbps = 150;
  public static readonly stepMbps = 5;

  /**
   * The upper limit starts from 25 Mbit/s for 1080p60 SDR in HEVC. More pixels and more frames need
   * less than proportionally more; the exponents give the fixed values of `DefaultSettings`
   * (4K60 HDR 80, 1440p120 HDR 60, 1080p120 40, 1280x800@60 15).
   */
  private static readonly referenceMbps = 25;
  private static readonly referencePixels = 1920 * 1080;
  private static readonly referenceFps = 60;
  private static readonly pixelExponent = 0.8;
  private static readonly fpsExponent = 0.6;
  private static readonly hdrFactor = 1.03;
  private static readonly codecFactors: Record<StreamMode["codec"], number> = { "H.264": 1.5, "HEVC": 1, "AV1": 0.8 };

  /** The bitrate for this profile on a network with this speed. */
  public static pick(mode: StreamMode, networkMbps: number): number
  {
    const allowedByNetwork = networkMbps * AutomaticBitrate.networkShare;
    const bitrateMbps = Math.min(allowedByNetwork, AutomaticBitrate.upperLimit(mode));
    // Whole Mbit/s instead of the editor's steps: on a slow network a step of 5 would waste a lot.
    return AutomaticBitrate.clamp(Math.floor(bitrateMbps));
  }

  /** More than this no longer looks better at the profile's resolution, FPS, HDR and codec. */
  public static upperLimit(mode: StreamMode): number
  {
    const size = ModeText.size(mode.resolution);
    const pixelFactor = Math.pow(size.width * size.height / AutomaticBitrate.referencePixels, AutomaticBitrate.pixelExponent);
    const fpsFactor = Math.pow(mode.fps / AutomaticBitrate.referenceFps, AutomaticBitrate.fpsExponent);
    const hdrFactor = mode.hdr ? AutomaticBitrate.hdrFactor : 1;
    const limitMbps = AutomaticBitrate.referenceMbps * pixelFactor * fpsFactor * hdrFactor * AutomaticBitrate.codecFactors[mode.codec];
    return AutomaticBitrate.clamp(Math.round(limitMbps / AutomaticBitrate.stepMbps) * AutomaticBitrate.stepMbps);
  }

  private static clamp(bitrateMbps: number): number
  {
    return Math.max(AutomaticBitrate.minimumMbps, Math.min(AutomaticBitrate.maximumMbps, bitrateMbps));
  }
}

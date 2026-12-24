// npm test – Vite loads the TypeScript classes, Node's own test runner runs them.
import assert from "node:assert/strict";
import { test } from "node:test";
import { runnerImport } from "vite";

const { AutomaticBitrate } = (await runnerImport("./src/model/AutomaticBitrate.ts")).module;
const { DefaultSettings } = (await runnerImport("./src/model/DefaultSettings.ts")).module;
const { EditorRows } = (await runnerImport("./src/views/EditorRows.ts")).module;

const mode = (resolution, fps, hdr = false, codec = "HEVC") => ({ resolution, fps, hdr, codec, bitrateMbps: 30, displayTarget: "auto" });
const bitrateRow = EditorRows.rows.findIndex((row) => row.key === "bitrateMbps");

test("upper limits fit the default profiles", () =>
{
  assert.equal(AutomaticBitrate.upperLimit(mode("3840x2160", 60, true)), 80);
  assert.equal(AutomaticBitrate.upperLimit(mode("2560x1440", 120, true)), 60);
  assert.equal(AutomaticBitrate.upperLimit(mode("1920x1080", 120)), 40);
  assert.equal(AutomaticBitrate.upperLimit(mode("1920x1080", 60)), 25);
  assert.equal(AutomaticBitrate.upperLimit(mode("1280x800", 60)), 15);
});

test("codec changes the upper limit, 5 and 150 are never left", () =>
{
  assert.ok(AutomaticBitrate.upperLimit(mode("1920x1080", 120, false, "H.264")) > 40);
  assert.ok(AutomaticBitrate.upperLimit(mode("1920x1080", 120, false, "AV1")) < 40);
  assert.equal(AutomaticBitrate.upperLimit(mode("7680x4320", 360, true, "H.264")), 150);
  assert.equal(AutomaticBitrate.upperLimit(mode("320x200", 10)), 5);
});

test("a slow network lowers the bitrate, a fast one stops at the upper limit", () =>
{
  assert.equal(AutomaticBitrate.pick(mode("3840x2160", 60, true), 1000), 80);
  assert.equal(AutomaticBitrate.pick(mode("3840x2160", 60, true), 79), 35);
  assert.equal(AutomaticBitrate.pick(mode("3840x2160", 60, true), 0.4), 5);
});

test("the bitrate row has \"automatic\" below its smallest value", () =>
{
  const step = (bitrateMode, direction) =>
  {
    const profile = { ...DefaultSettings.create().profiles.handheld, modes: [bitrateMode] };
    const value = EditorRows.step(bitrateRow, profile, 0, direction, false, null);
    return EditorRows.apply(bitrateRow, profile, 0, value).modes[0];
  };
  assert.equal(step({ ...mode("1280x800", 60), bitrateMbps: 10 }, -1).bitrateMbps, 5);
  const automatic = step({ ...mode("1280x800", 60), bitrateMbps: 5 }, -1);
  assert.equal(automatic.automaticBitrate, true);
  assert.equal(step(automatic, -1).automaticBitrate, true);
  // Back to the right: the fixed value kept underneath.
  const fixed = step({ ...automatic, bitrateMbps: 25 }, 1);
  assert.equal(fixed.automaticBitrate, false);
  assert.equal(fixed.bitrateMbps, 25);
});

test("old settings load unchanged with their fixed bitrate", () =>
{
  const merged = DefaultSettings.merge(DefaultSettings.create());
  assert.equal(merged.profiles.tv.modes[0].bitrateMbps, 80);
  assert.equal(merged.profiles.tv.modes[0].automaticBitrate, undefined);
});

use std::process::Command;

use serde_json::{json, Value};

use crate::display_backend::DisplayBackend;
use crate::display_mode::DisplayMode;
use crate::display_output::DisplayOutput;
use crate::display_step::DisplayStep;
use crate::host_environment::HostEnvironment;
use crate::request_language::RequestLanguage;

/// GNOME (mutter) on Wayland, through mutter's D-Bus interface `org.gnome.Mutter.DisplayConfig`
/// with `busctl` (part of systemd, nothing to install):
///   - `GetCurrentState` reads the layout (busctl prints it as JSON),
///   - `ApplyMonitorsConfig` with the method "temporary" switches. Temporary configurations are
///     not written to monitors.xml, so a crash or reboot during a stream brings the user's own
///     layout back, and GNOME asks no "keep these settings?" question.
/// `gdctl` (mutter 48+) has no machine-readable output and sets the whole configuration the
/// same way, so it would only add a Python dependency and leave out GNOME 46/47.
///
/// ApplyMonitorsConfig always sets the whole configuration: monitors left out go off. So every
/// step is a full configuration, and mutter only takes one in which the monitors touch without
/// overlapping and exactly one is primary.
///
/// The layout is kept in a simpler form than the D-Bus reply (see `layout_from_reply`); a
/// configuration (one step) is a list of logical monitors
/// `{ "x", "y", "scale", "transform", "primary", "monitors": [{ "connector", "mode" }] }`.
pub struct GnomeDisplayBackend;

impl GnomeDisplayBackend
{
    const BUS_NAME: &'static str = "org.gnome.Mutter.DisplayConfig";
    const OBJECT_PATH: &'static str = "/org/gnome/Mutter/DisplayConfig";
    const APPLY_SIGNATURE: &'static str = "uua(iiduba(ssa{sv}))a{sv}";
    /// 0 = verify, 1 = temporary, 2 = persistent.
    const TEMPORARY_METHOD: &'static str = "1";
    /// ApplyMonitorsConfig refuses a configuration based on an old serial, and every switch makes
    /// a new one. The steps are built before anything runs, so `run` puts the fresh serial in.
    const SERIAL_PLACEHOLDER: &'static str = "{serial}";
    /// Short, so a hanging mutter is noticed and the layout rolled back instead of waiting.
    const TIMEOUT_ARGUMENT: &'static str = "--timeout=15";
    /// mutter's "layout-mode" property: 1 = logical (positions in scaled pixels), 2 = physical.
    const LOGICAL_LAYOUT_MODE: u64 = 1;

    /// True when mutter's display service answers on the session bus, i.e. GNOME runs.
    pub fn is_running() -> bool
    {
        let command = vec![
            "busctl".to_string(),
            "--user".to_string(),
            "--timeout=3".to_string(),
            "call".to_string(),
            "org.freedesktop.DBus".to_string(),
            "/org/freedesktop/DBus".to_string(),
            "org.freedesktop.DBus".to_string(),
            "NameHasOwner".to_string(),
            "s".to_string(),
            Self::BUS_NAME.to_string(),
        ];
        Self::host_command(&command)
            .output()
            .map(|output| output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "b true")
            .unwrap_or(false)
    }

    /// The program and its arguments with the session bus the services may lack, and without
    /// the AppImage's libraries.
    fn host_command(program_and_arguments: &[String]) -> Command
    {
        let mut command = Command::new(&program_and_arguments[0]);
        command.args(&program_and_arguments[1..]);
        HostEnvironment::apply_to(&mut command);
        command.env("XDG_RUNTIME_DIR", <dyn DisplayBackend>::runtime_directory());
        command
    }

    fn busctl_call(method: &str) -> Vec<String>
    {
        vec![
            "busctl".to_string(),
            "--user".to_string(),
            Self::TIMEOUT_ARGUMENT.to_string(),
            "call".to_string(),
            Self::BUS_NAME.to_string(),
            Self::OBJECT_PATH.to_string(),
            Self::BUS_NAME.to_string(),
            method.to_string(),
        ]
    }

    /// busctl's JSON of GetCurrentState (`{ "data": [serial, monitors, logical monitors,
    /// properties] }`, structs as arrays, variants as `{ "type", "data" }`) in a simpler form:
    /// `{ "serial", "logicalLayout", "monitors": [{ "connector", "modes": [{ "id", "width",
    /// "height", "refreshRate", "preferredScale", "supportedScales", "current", "preferred" }] }],
    /// "logicalMonitors": [{ "x", "y", "scale", "transform", "primary", "connectors" }] }`.
    /// Only connected monitors are listed; enabled = part of a logical monitor.
    fn layout_from_reply(reply: &Value) -> Value
    {
        let data = &reply["data"];
        let monitors: Vec<Value> = data[1]
            .as_array()
            .into_iter()
            .flatten()
            .map(|monitor| json!({
                "connector": monitor[0][0],
                "modes": monitor[1].as_array().into_iter().flatten().map(Self::mode_from_reply).collect::<Vec<Value>>()
            }))
            .collect();
        let logical_monitors: Vec<Value> = data[2]
            .as_array()
            .into_iter()
            .flatten()
            .map(|logical_monitor| json!({
                "x": logical_monitor[0],
                "y": logical_monitor[1],
                "scale": logical_monitor[2],
                "transform": logical_monitor[3],
                "primary": logical_monitor[4],
                "connectors": logical_monitor[5].as_array().into_iter().flatten().map(|monitor_spec| monitor_spec[0].clone()).collect::<Vec<Value>>()
            }))
            .collect();
        let layout_mode = Self::property(&data[3], "layout-mode").as_u64().unwrap_or(0);
        json!({
            "serial": data[0],
            "logicalLayout": layout_mode == Self::LOGICAL_LAYOUT_MODE,
            "monitors": monitors,
            "logicalMonitors": logical_monitors
        })
    }

    /// One mode `(id, width, height, refresh rate, preferred scale, supported scales, properties)`.
    fn mode_from_reply(mode: &Value) -> Value
    {
        json!({
            "id": mode[0],
            "width": mode[1],
            "height": mode[2],
            "refreshRate": mode[3],
            "preferredScale": mode[4],
            "supportedScales": mode[5],
            "current": Self::property(&mode[6], "is-current") == true,
            "preferred": Self::property(&mode[6], "is-preferred") == true
        })
    }

    fn property(properties: &Value, key: &str) -> Value
    {
        properties[key]["data"].clone()
    }

    fn monitor<'a>(layout: &'a Value, connector: &str) -> Option<&'a Value>
    {
        layout["monitors"].as_array()?.iter().find(|monitor| monitor["connector"] == connector)
    }

    fn mode<'a>(layout: &'a Value, connector: &str, mode_id: &str) -> Option<&'a Value>
    {
        Self::monitor(layout, connector)?["modes"].as_array()?.iter().find(|mode| mode["id"] == mode_id)
    }

    fn current_mode_id(layout: &Value, connector: &str) -> String
    {
        Self::monitor(layout, connector)
            .and_then(|monitor| monitor["modes"].as_array())
            .and_then(|modes| modes.iter().find(|mode| mode["current"] == true))
            .and_then(|mode| mode["id"].as_str())
            .unwrap_or_default()
            .to_string()
    }

    fn has_connector(logical_monitor: &Value, connector: &str) -> bool
    {
        logical_monitor["monitors"].as_array().into_iter().flatten().any(|monitor| monitor["connector"] == connector)
    }

    /// The live layout as a configuration, every monitor in its current mode.
    fn current_config(layout: &Value) -> Vec<Value>
    {
        layout["logicalMonitors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|logical_monitor|
            {
                let monitors: Vec<Value> = logical_monitor["connectors"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|connector| connector.as_str())
                    .map(|connector| json!({ "connector": connector, "mode": Self::current_mode_id(layout, connector) }))
                    .collect();
                json!({
                    "x": logical_monitor["x"],
                    "y": logical_monitor["y"],
                    "scale": logical_monitor["scale"],
                    "transform": logical_monitor["transform"],
                    "primary": logical_monitor["primary"],
                    "monitors": monitors
                })
            })
            .collect()
    }

    fn logical_monitor(x: i64, y: i64, scale: f64, transform: u64, primary: bool, connector: &str, mode_id: &str) -> Value
    {
        json!({
            "x": x,
            "y": y,
            "scale": scale,
            "transform": transform,
            "primary": primary,
            "monitors": [{ "connector": connector, "mode": mode_id }]
        })
    }

    /// Width and height in layout coordinates: rotated by 90/270 degrees (odd transforms) the
    /// sides swap, in the logical layout mode they shrink by the scale (mutter rounds).
    fn layout_size(layout: &Value, logical_monitor: &Value) -> (i64, i64)
    {
        let first_monitor = &logical_monitor["monitors"][0];
        let mode = Self::mode(layout, first_monitor["connector"].as_str().unwrap_or_default(), first_monitor["mode"].as_str().unwrap_or_default());
        let mut width = mode.and_then(|mode| mode["width"].as_f64()).unwrap_or(0.0);
        let mut height = mode.and_then(|mode| mode["height"].as_f64()).unwrap_or(0.0);
        if logical_monitor["transform"].as_u64().unwrap_or(0) % 2 == 1
        {
            std::mem::swap(&mut width, &mut height);
        }
        if layout["logicalLayout"] == true
        {
            let scale = logical_monitor["scale"].as_f64().unwrap_or(1.0);
            width /= scale;
            height /= scale;
        }
        (width.round() as i64, height.round() as i64)
    }

    fn right_edge(layout: &Value, logical_monitor: &Value) -> i64
    {
        logical_monitor["x"].as_i64().unwrap_or(0) + Self::layout_size(layout, logical_monitor).0
    }

    /// Right next to the rightmost logical monitor, at its height: touching it, overlapping nothing.
    fn docking_position(layout: &Value, config: &[Value]) -> (i64, i64)
    {
        config
            .iter()
            .max_by_key(|logical_monitor| Self::right_edge(layout, logical_monitor))
            .map(|logical_monitor| (Self::right_edge(layout, logical_monitor), logical_monitor["y"].as_i64().unwrap_or(0)))
            .unwrap_or((0, 0))
    }

    /// `wanted` when the mode supports it, else the mode's preferred scale (mutter refuses
    /// scales a mode doesn't list).
    fn scale_for(layout: &Value, connector: &str, mode_id: &str, wanted: f64) -> f64
    {
        let Some(mode) = Self::mode(layout, connector, mode_id) else
        {
            return wanted;
        };
        let supported = mode["supportedScales"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|scale| scale.as_f64())
            .any(|scale| (scale - wanted).abs() < 0.01);
        if supported
        {
            wanted
        }
        else
        {
            mode["preferredScale"].as_f64().unwrap_or(1.0)
        }
    }

    /// The live mode with the saved mode's size and the closest refresh rate (mode ids carry the
    /// exact rate, which can differ after a reboot), else the live preferred mode.
    fn matching_live_mode(saved: &Value, live: &Value, connector: &str) -> Option<String>
    {
        let live_modes = Self::monitor(live, connector)?["modes"].as_array()?;
        let saved_mode = Self::mode(saved, connector, &Self::current_mode_id(saved, connector)).cloned();
        let matching = saved_mode.and_then(|saved_mode|
        {
            let saved_rate = saved_mode["refreshRate"].as_f64().unwrap_or(0.0);
            live_modes
                .iter()
                .filter(|mode| mode["width"] == saved_mode["width"] && mode["height"] == saved_mode["height"])
                .min_by(|first, second|
                {
                    let first_distance = (first["refreshRate"].as_f64().unwrap_or(0.0) - saved_rate).abs();
                    let second_distance = (second["refreshRate"].as_f64().unwrap_or(0.0) - saved_rate).abs();
                    first_distance.total_cmp(&second_distance)
                })
        });
        matching
            .or_else(|| live_modes.iter().find(|mode| mode["preferred"] == true))
            .and_then(|mode| mode["id"].as_str())
            .map(String::from)
    }

    /// One ApplyMonitorsConfig call that sets `config`, as busctl arguments.
    fn apply_step(config: &[Value], expected: Vec<(String, bool, Option<String>)>) -> DisplayStep
    {
        let mut command = Self::busctl_call("ApplyMonitorsConfig");
        command.push(Self::APPLY_SIGNATURE.to_string());
        command.push(Self::SERIAL_PLACEHOLDER.to_string());
        command.push(Self::TEMPORARY_METHOD.to_string());
        command.push(config.len().to_string());
        for logical_monitor in config
        {
            for field in ["x", "y", "scale", "transform", "primary"]
            {
                command.push(logical_monitor[field].to_string());
            }
            let monitors = logical_monitor["monitors"].as_array().cloned().unwrap_or_default();
            command.push(monitors.len().to_string());
            for monitor in monitors
            {
                command.push(monitor["connector"].as_str().unwrap_or_default().to_string());
                command.push(monitor["mode"].as_str().unwrap_or_default().to_string());
                // No monitor properties.
                command.push("0".to_string());
            }
        }
        // No global properties (the layout mode stays).
        command.push("0".to_string());
        DisplayStep { command, expected }
    }

    fn turned_on(config: &[Value]) -> Vec<(String, bool, Option<String>)>
    {
        config
            .iter()
            .flat_map(|logical_monitor| logical_monitor["monitors"].as_array().cloned().unwrap_or_default())
            .map(|monitor| (monitor["connector"].as_str().unwrap_or_default().to_string(), true, monitor["mode"].as_str().map(String::from)))
            .collect()
    }

    fn with_serial(command: &[String], serial: &Value) -> Vec<String>
    {
        command
            .iter()
            .map(|argument| if argument == Self::SERIAL_PLACEHOLDER { serial.to_string() } else { argument.clone() })
            .collect()
    }
}

impl DisplayBackend for GnomeDisplayBackend
{
    fn name(&self) -> &'static str
    {
        "gnome"
    }

    fn read_layout(&self) -> Result<Value, String>
    {
        let mut command = Self::busctl_call("GetCurrentState");
        command.insert(1, "--json=short".to_string());
        let output = Self::host_command(&command)
            .output()
            .map_err(|error| format!("{}: {}", RequestLanguage::pick("busctl nicht startbar", "Cannot start busctl"), error))?;
        if !output.status.success()
        {
            return Err(format!(
                "{}: {}",
                RequestLanguage::pick("GNOME (mutter) antwortet nicht", "GNOME (mutter) doesn't answer"),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let reply: Value = serde_json::from_slice(&output.stdout)
            .map_err(|error| format!("{}: {}", RequestLanguage::pick("mutter-Antwort unlesbar", "Cannot read mutter's answer"), error))?;
        Ok(Self::layout_from_reply(&reply))
    }

    fn outputs(&self, layout: &Value) -> Vec<DisplayOutput>
    {
        let config = Self::current_config(layout);
        layout["monitors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|monitor|
            {
                let name = monitor["connector"].as_str().unwrap_or_default().to_string();
                let logical_monitor = config.iter().find(|logical_monitor| Self::has_connector(logical_monitor, &name));
                DisplayOutput {
                    connected: true,
                    enabled: logical_monitor.is_some(),
                    primary: logical_monitor.map(|logical_monitor| logical_monitor["primary"] == true).unwrap_or(false),
                    current_mode_id: if logical_monitor.is_some() { Self::current_mode_id(layout, &name) } else { String::new() },
                    right_edge: logical_monitor.map(|logical_monitor| Self::right_edge(layout, logical_monitor)).unwrap_or(0),
                    modes: monitor["modes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|mode| DisplayMode {
                            id: mode["id"].as_str().unwrap_or_default().to_string(),
                            width: mode["width"].as_u64().unwrap_or(0) as u32,
                            height: mode["height"].as_u64().unwrap_or(0) as u32,
                            refresh_rate: mode["refreshRate"].as_f64().unwrap_or(0.0),
                        })
                        .collect(),
                    name,
                }
            })
            .collect()
    }

    /// 1. the current layout plus the stream output docked on the right (skipped when it is on
    /// already), 2. only the stream output, at 0,0 and primary (plus `kept` as it is, docked on
    /// its right).
    fn show_only_steps(&self, layout: &Value, output: &DisplayOutput, mode: &DisplayMode, outputs: &[DisplayOutput], kept: Option<&DisplayOutput>) -> Vec<DisplayStep>
    {
        let name = &output.name;
        let current = Self::current_config(layout);
        let own_logical_monitor = current.iter().find(|logical_monitor| Self::has_connector(logical_monitor, name));
        let transform = own_logical_monitor.and_then(|logical_monitor| logical_monitor["transform"].as_u64()).unwrap_or(0);
        let current_scale = own_logical_monitor.and_then(|logical_monitor| logical_monitor["scale"].as_f64()).unwrap_or(1.0);
        let scale = Self::scale_for(layout, name, &mode.id, current_scale);
        let stream_on = (name.clone(), true, Some(mode.id.clone()));

        let mut steps = Vec::new();
        if own_logical_monitor.is_none()
        {
            let (x, y) = Self::docking_position(layout, &current);
            let mut with_stream_output = current.clone();
            with_stream_output.push(Self::logical_monitor(x, y, scale, transform, false, name, &mode.id));
            steps.push(Self::apply_step(&with_stream_output, vec![stream_on.clone()]));
        }
        let kept_name = kept.map(|kept| kept.name.as_str());
        let mut alone_expected = vec![stream_on];
        alone_expected.extend(
            outputs
                .iter()
                .filter(|other| other.enabled && other.name != *name && Some(other.name.as_str()) != kept_name)
                .map(|other| (other.name.clone(), false, None)),
        );
        let mut alone = vec![Self::logical_monitor(0, 0, scale, transform, true, name, &mode.id)];
        let kept_logical_monitor = kept_name.and_then(|kept_name| current.iter().find(|logical_monitor| Self::has_connector(logical_monitor, kept_name)));
        if let (Some(kept_name), Some(kept_logical_monitor)) = (kept_name, kept_logical_monitor)
        {
            let mut docked = kept_logical_monitor.clone();
            docked["x"] = json!(Self::right_edge(layout, &alone[0]));
            docked["y"] = json!(0);
            docked["primary"] = json!(false);
            alone.push(docked);
            alone_expected.push((kept_name.to_string(), true, None));
        }
        steps.push(Self::apply_step(&alone, alone_expected));
        steps
    }

    /// The current layout with the new mode; monitors right of the changed one move along so
    /// they keep touching it.
    fn set_mode_steps(&self, layout: &Value, output: &DisplayOutput, mode: &DisplayMode) -> Vec<DisplayStep>
    {
        let name = &output.name;
        let mut config = Self::current_config(layout);
        let expected = vec![(name.clone(), true, Some(mode.id.clone()))];
        let Some(index) = config.iter().position(|logical_monitor| Self::has_connector(logical_monitor, name)) else
        {
            // Off: the unchanged layout, the expected state then fails and the switcher rolls back.
            return vec![Self::apply_step(&config, expected)];
        };
        let old_right_edge = Self::right_edge(layout, &config[index]);
        let current_scale = config[index]["scale"].as_f64().unwrap_or(1.0);
        config[index]["scale"] = json!(Self::scale_for(layout, name, &mode.id, current_scale));
        for monitor in config[index]["monitors"].as_array_mut().into_iter().flatten()
        {
            if monitor["connector"] == name.as_str()
            {
                monitor["mode"] = json!(mode.id);
            }
        }
        // ponytail: only a row side by side is moved along; monitors stacked above/below a
        // narrower one may stop touching it, mutter then refuses and the switcher rolls back.
        let shift = Self::right_edge(layout, &config[index]) - old_right_edge;
        for (other_index, logical_monitor) in config.iter_mut().enumerate()
        {
            let x = logical_monitor["x"].as_i64().unwrap_or(0);
            if other_index != index && x >= old_right_edge
            {
                logical_monitor["x"] = json!(x + shift);
            }
        }
        vec![Self::apply_step(&config, expected)]
    }

    /// 1. the saved monitors back, with the stream output (and any new one) docked on the right,
    /// 2. only the saved monitors. Saved monitors that are gone are left out; if the rest no
    /// longer touch, mutter refuses and the layout stays as it is.
    fn restore_steps(&self, saved: &Value, live: &Value) -> Result<Vec<DisplayStep>, String>
    {
        let mut saved_config = Vec::new();
        for saved_logical_monitor in saved["logicalMonitors"].as_array().into_iter().flatten()
        {
            let monitors: Vec<Value> = saved_logical_monitor["connectors"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|connector| connector.as_str())
                .filter_map(|connector| Self::matching_live_mode(saved, live, connector).map(|mode_id| json!({ "connector": connector, "mode": mode_id })))
                .collect();
            let Some(first_monitor) = monitors.first() else
            {
                continue;
            };
            let saved_scale = saved_logical_monitor["scale"].as_f64().unwrap_or(1.0);
            let scale = Self::scale_for(live, first_monitor["connector"].as_str().unwrap_or_default(), first_monitor["mode"].as_str().unwrap_or_default(), saved_scale);
            saved_config.push(json!({
                "x": saved_logical_monitor["x"],
                "y": saved_logical_monitor["y"],
                "scale": scale,
                "transform": saved_logical_monitor["transform"],
                "primary": saved_logical_monitor["primary"],
                "monitors": monitors
            }));
        }
        if saved_config.is_empty()
        {
            return Err("saved layout has no monitor that is still connected, refusing an all-off state".into());
        }
        if !saved_config.iter().any(|logical_monitor| logical_monitor["primary"] == true)
        {
            saved_config[0]["primary"] = json!(true);
        }

        let saved_on = Self::turned_on(&saved_config);
        let extra_outputs: Vec<DisplayOutput> = self
            .outputs(live)
            .into_iter()
            .filter(|output| output.enabled && !saved_on.iter().any(|(name, _, _)| *name == output.name))
            .collect();
        if extra_outputs.is_empty()
        {
            return Ok(vec![Self::apply_step(&saved_config, saved_on)]);
        }

        let live_config = Self::current_config(live);
        let mut with_extra_outputs = saved_config.clone();
        for extra_output in &extra_outputs
        {
            let live_logical_monitor = live_config.iter().find(|logical_monitor| Self::has_connector(logical_monitor, &extra_output.name));
            let scale = live_logical_monitor.and_then(|logical_monitor| logical_monitor["scale"].as_f64()).unwrap_or(1.0);
            let transform = live_logical_monitor.and_then(|logical_monitor| logical_monitor["transform"].as_u64()).unwrap_or(0);
            let (x, y) = Self::docking_position(live, &with_extra_outputs);
            with_extra_outputs.push(Self::logical_monitor(x, y, scale, transform, false, &extra_output.name, &extra_output.current_mode_id));
        }
        let extras_off = extra_outputs.iter().map(|output| (output.name.clone(), false, None)).collect();
        Ok(vec![Self::apply_step(&with_extra_outputs, saved_on), Self::apply_step(&saved_config, extras_off)])
    }

    fn run(&self, command: &[String]) -> Result<(), String>
    {
        let serial = self.read_layout()?["serial"].clone();
        let command = Self::with_serial(command, &serial);
        let output = Self::host_command(&command).output().map_err(|error| error.to_string())?;
        if output.status.success()
        {
            Ok(())
        }
        else
        {
            Err(format!("{} failed: {}", command.join(" "), String::from_utf8_lossy(&output.stderr).trim()))
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    const APPLY: &str = "busctl --user --timeout=15 call org.gnome.Mutter.DisplayConfig /org/gnome/Mutter/DisplayConfig \
                         org.gnome.Mutter.DisplayConfig ApplyMonitorsConfig uua(iiduba(ssa{sv}))a{sv} {serial} 1";

    fn flag(value: bool) -> Value
    {
        json!({ "type": "b", "data": value })
    }

    /// GetCurrentState as `busctl --json=short` prints it, in the logical layout mode:
    /// DP-2 (3440x1440 at 1.25 = 2752 wide) primary at 0,0, HDMI-A-1 rotated (1920x1200 → 1200
    /// wide) right of it, DP-3 (the virtual monitor) connected but off.
    fn reply() -> Value
    {
        json!({ "type": "ua((ssss)a(siiddada{sv})a{sv})a(iiduba(ssss)a{sv})a{sv}", "data": [
            7,
            [
                [["DP-2", "DEL", "AW3423", "1"], [
                    ["3440x1440@164.900", 3440, 1440, 164.9, 1.25, [1.0, 1.25, 1.5], { "is-current": flag(true), "is-preferred": flag(true) }],
                    ["2560x1440@59.951", 2560, 1440, 59.951, 1.0, [1.0, 1.25], {}]
                ], { "display-name": { "type": "s", "data": "Dell 34\"" } }],
                [["HDMI-A-1", "GSM", "LG", "2"], [
                    ["1920x1200@59.950", 1920, 1200, 59.95, 1.0, [1.0, 2.0], { "is-current": flag(true) }]
                ], {}],
                [["DP-3", "ALB", "Virtual", "3"], [
                    ["1280x800@90.000", 1280, 800, 90.0, 1.0, [1.0, 2.0], { "is-preferred": flag(true) }],
                    ["1920x1080@60.000", 1920, 1080, 60.0, 1.0, [1.0, 2.0], {}]
                ], {}]
            ],
            [
                [0, 0, 1.25, 0, true, [["DP-2", "DEL", "AW3423", "1"]], {}],
                [2752, 0, 1.0, 1, false, [["HDMI-A-1", "GSM", "LG", "2"]], {}]
            ],
            { "layout-mode": { "type": "u", "data": 1 }, "supports-changing-layout-mode": flag(true) }
        ] })
    }

    fn layout() -> Value
    {
        GnomeDisplayBackend::layout_from_reply(&reply())
    }

    fn texts(steps: &[DisplayStep]) -> Vec<String>
    {
        steps.iter().map(|step| step.text()).collect()
    }

    #[test]
    fn reads_outputs_and_the_primary_one()
    {
        let outputs = GnomeDisplayBackend.outputs(&layout());
        assert_eq!(outputs.iter().map(|output| output.name.as_str()).collect::<Vec<_>>(), vec!["DP-2", "HDMI-A-1", "DP-3"]);
        assert_eq!(outputs.iter().filter(|output| output.primary).map(|output| output.name.as_str()).collect::<Vec<_>>(), vec!["DP-2"]);
        assert!(outputs[1].enabled);
        assert!(!outputs[2].enabled);
        assert_eq!(outputs[0].current_mode_id, "3440x1440@164.900");
        assert_eq!(outputs[2].current_mode_id, "");
        // Rotated: 2752 + 1200.
        assert_eq!(outputs[1].right_edge, 3952);
        assert_eq!(outputs[2].modes[0].text(), "1280x800@90");
    }

    #[test]
    fn docks_the_stream_output_before_turning_the_others_off()
    {
        let layout = layout();
        let outputs = GnomeDisplayBackend.outputs(&layout);
        let steps = GnomeDisplayBackend.show_only_steps(&layout, &outputs[2], &outputs[2].modes[0], &outputs, None);
        assert_eq!(texts(&steps), vec![
            format!("{} 3 0 0 1.25 0 true 1 DP-2 3440x1440@164.900 0 2752 0 1.0 1 false 1 HDMI-A-1 1920x1200@59.950 0 \
                     3952 0 1.0 0 false 1 DP-3 1280x800@90.000 0 0", APPLY),
            format!("{} 1 0 0 1.0 0 true 1 DP-3 1280x800@90.000 0 0", APPLY),
        ]);
        assert_eq!(steps[0].expected, vec![("DP-3".to_string(), true, Some("1280x800@90.000".to_string()))]);
        assert_eq!(steps[1].expected, vec![
            ("DP-3".to_string(), true, Some("1280x800@90.000".to_string())),
            ("DP-2".to_string(), false, None),
            ("HDMI-A-1".to_string(), false, None),
        ]);
    }

    #[test]
    fn a_kept_monitor_docks_right_of_the_stream_output()
    {
        let layout = layout();
        let outputs = GnomeDisplayBackend.outputs(&layout);
        let steps = GnomeDisplayBackend.show_only_steps(&layout, &outputs[2], &outputs[2].modes[0], &outputs, Some(&outputs[0]));
        assert_eq!(steps[1].text(), format!("{} 2 0 0 1.0 0 true 1 DP-3 1280x800@90.000 0 1280 0 1.25 0 false 1 DP-2 3440x1440@164.900 0 0", APPLY));
        assert_eq!(steps[1].expected.last(), Some(&("DP-2".to_string(), true, None)));
    }

    #[test]
    fn an_output_that_is_on_already_goes_alone_in_one_step()
    {
        let layout = layout();
        let outputs = GnomeDisplayBackend.outputs(&layout);
        let steps = GnomeDisplayBackend.show_only_steps(&layout, &outputs[0], &outputs[0].modes[1], &outputs, None);
        assert_eq!(texts(&steps), vec![format!("{} 1 0 0 1.25 0 true 1 DP-2 2560x1440@59.951 0 0", APPLY)]);
    }

    #[test]
    fn a_mode_change_moves_the_monitors_on_the_right_along()
    {
        let layout = layout();
        let outputs = GnomeDisplayBackend.outputs(&layout);
        // 2560 / 1.25 = 2048, so HDMI-A-1 moves from 2752 to 2048.
        let steps = GnomeDisplayBackend.set_mode_steps(&layout, &outputs[0], &outputs[0].modes[1]);
        assert_eq!(texts(&steps), vec![format!(
            "{} 2 0 0 1.25 0 true 1 DP-2 2560x1440@59.951 0 2048 0 1.0 1 false 1 HDMI-A-1 1920x1200@59.950 0 0",
            APPLY
        )]);
    }

    #[test]
    fn restores_the_saved_monitors_before_turning_the_stream_output_off()
    {
        let saved = layout();
        // During the stream: only DP-3 on; mutter measured DP-2's rate a bit differently since.
        let mut live_reply = reply();
        live_reply["data"][1][0][1][0][0] = json!("3440x1440@164.901");
        live_reply["data"][1][0][1][0][3] = json!(164.901);
        live_reply["data"][1][2][1][0][6] = json!({ "is-current": flag(true) });
        live_reply["data"][2] = json!([[0, 0, 1.0, 0, true, [["DP-3", "ALB", "Virtual", "3"]], {}]]);
        let live = GnomeDisplayBackend::layout_from_reply(&live_reply);

        let steps = GnomeDisplayBackend.restore_steps(&saved, &live).unwrap();
        assert_eq!(texts(&steps), vec![
            format!("{} 3 0 0 1.25 0 true 1 DP-2 3440x1440@164.901 0 2752 0 1.0 1 false 1 HDMI-A-1 1920x1200@59.950 0 \
                     3952 0 1.0 0 false 1 DP-3 1280x800@90.000 0 0", APPLY),
            format!("{} 2 0 0 1.25 0 true 1 DP-2 3440x1440@164.901 0 2752 0 1.0 1 false 1 HDMI-A-1 1920x1200@59.950 0 0", APPLY),
        ]);
        assert_eq!(steps[1].expected, vec![("DP-3".to_string(), false, None)]);
    }

    #[test]
    fn refuses_to_turn_everything_off()
    {
        let saved = layout();
        let mut live_reply = reply();
        live_reply["data"][1] = json!([live_reply["data"][1][2].clone()]);
        live_reply["data"][2] = json!([[0, 0, 1.0, 0, true, [["DP-3", "ALB", "Virtual", "3"]], {}]]);
        let live = GnomeDisplayBackend::layout_from_reply(&live_reply);
        assert!(GnomeDisplayBackend.restore_steps(&saved, &live).is_err());
    }

    #[test]
    fn puts_the_fresh_serial_in()
    {
        let step = GnomeDisplayBackend::apply_step(&[], Vec::new());
        let command = GnomeDisplayBackend::with_serial(&step.command, &json!(12));
        assert_eq!(command[9], "12");
        assert!(!command.contains(&"{serial}".to_string()));
    }
}

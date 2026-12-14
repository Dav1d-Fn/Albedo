use std::process::Command;

use crate::host_environment::HostEnvironment;

/// Puts a real monitor into standby and back through DDC/CI (`ddcutil`, VCP 0xD6 "power mode").
/// The monitor itself goes dark while the GPU and KWin keep driving it: measured 2026-12-13, the
/// GPU kept its full clock that way, unlike with the output disabled (or KWin's DPMS, which stops
/// presenting on it). Best effort: without ddcutil or DDC support the monitor just stays lit.
pub struct MonitorPower;

impl MonitorPower
{
    const PROGRAM: &'static str = "ddcutil";
    const POWER_MODE_CODE: &'static str = "D6";
    const POWER_ON: &'static str = "1";
    const POWER_STANDBY: &'static str = "4";

    /// Ok(()) or the reason it didn't work, for the log.
    pub fn standby(connector: &str) -> Result<(), String>
    {
        Self::set_power_mode(connector, Self::POWER_STANDBY)
    }

    pub fn wake(connector: &str) -> Result<(), String>
    {
        Self::set_power_mode(connector, Self::POWER_ON)
    }

    fn set_power_mode(connector: &str, power_mode: &str) -> Result<(), String>
    {
        let detected = Self::run(&["detect", "--brief"])?;
        let bus = Self::bus_of(&detected, connector).ok_or_else(|| format!("ddcutil finds no DDC monitor on {}", connector))?;
        Self::run(&["setvcp", Self::POWER_MODE_CODE, power_mode, "--bus", &bus]).map(|_| ())
    }

    fn run(arguments: &[&str]) -> Result<String, String>
    {
        let mut command = Command::new("timeout");
        command.arg("20").arg(Self::PROGRAM).args(arguments);
        HostEnvironment::apply_to(&mut command);
        let output = command.output().map_err(|error| format!("cannot start ddcutil: {}", error))?;
        if !output.status.success()
        {
            return Err(format!("ddcutil {} failed: {}", arguments.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// The I2C bus number of `connector` in `ddcutil detect --brief` output, whose blocks read
    /// "I2C bus: /dev/i2c-10" and then "DRM connector: card1-DP-2".
    fn bus_of(detected: &str, connector: &str) -> Option<String>
    {
        let mut current_bus: Option<String> = None;
        for line in detected.lines()
        {
            let line = line.trim();
            if let Some(device) = line.strip_prefix("I2C bus:")
            {
                current_bus = device.trim().strip_prefix("/dev/i2c-").map(String::from);
            }
            else if let Some(drm_connector) = line.strip_prefix("DRM connector:")
            {
                // "card1-DP-2": the card prefix differs between PCs, the connector name doesn't.
                let drm_connector = drm_connector.trim();
                let name = drm_connector.split_once('-').map(|(_, name)| name).unwrap_or(drm_connector);
                if name == connector
                {
                    return current_bus;
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn finds_the_bus_of_a_connector()
    {
        let detected = "Display 1\n   I2C bus:          /dev/i2c-8\n   DRM connector:    card1-HDMI-A-1\n\n\
                        Display 2\n   I2C bus:          /dev/i2c-10\n   DRM connector:    card1-DP-2\n";
        assert_eq!(MonitorPower::bus_of(detected, "DP-2").as_deref(), Some("10"));
        assert_eq!(MonitorPower::bus_of(detected, "HDMI-A-1").as_deref(), Some("8"));
        assert_eq!(MonitorPower::bus_of(detected, "DP-3"), None);
    }
}

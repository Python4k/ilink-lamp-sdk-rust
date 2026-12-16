//! Local state cache for the lamp

use crate::commands::{Effect, RgbColor};

/// Cached lamp state (write-only protocol, no BLE reads)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LampState {
    /// Power state
    pub power: bool,
    /// Current RGB color
    pub rgb: RgbColor,
    /// Active effect (if any)
    pub effect: Option<Effect>,
    /// White mode active
    pub white_mode: bool,
}

impl LampState {
    /// Create new default state (off, black, no effect)
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a command to update local state
    pub fn apply_command(&mut self, command: &crate::commands::Command) {
        use crate::commands::Command;
        match command {
            Command::Power(p) => {
                self.power = matches!(p, crate::commands::Power::On);
                if !self.power {
                    // Turning off clears effect and white mode
                    self.effect = None;
                    self.white_mode = false;
                }
            }
            Command::Rgb(c) => {
                self.rgb = *c;
                self.effect = None;
                self.white_mode = false;
                self.power = true; // Setting color implies on
            }
            Command::White => {
                self.white_mode = true;
                self.effect = None;
                self.power = true;
            }
            Command::Effect(e) => {
                self.effect = Some(*e);
                self.white_mode = false;
                self.power = true;
            }
        }
    }

    /// Check if lamp is on (any mode)
    pub fn is_on(&self) -> bool {
        self.power
    }

    /// Get current color as RGB (if in RGB mode)
    pub fn current_rgb(&self) -> Option<RgbColor> {
        if self.white_mode {
            Some(RgbColor::WHITE)
        } else if self.effect.is_some() {
            None // Effect mode, no static color
        } else {
            Some(self.rgb)
        }
    }

    /// Get human-readable description
    pub fn describe(&self) -> String {
        if !self.power {
            return "Off".into();
        }
        if self.white_mode {
            return "White".into();
        }
        if let Some(effect) = self.effect {
            return match effect {
                Effect::Rainbow => "Rainbow effect".into(),
                Effect::Alarm => "Alarm effect".into(),
            };
        }
        format!("RGB({}, {}, {})", self.rgb.r, self.rgb.g, self.rgb.b)
    }
}

impl core::fmt::Display for LampState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.describe())
    }
}

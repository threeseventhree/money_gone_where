use serde::{Deserialize, Serialize};

use crate::styling::themes::{ThemeStyles, LIGHT, DARK};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub is_dark: bool,
    pub currency: String,
    pub threshold: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            is_dark: false,
            currency: "MDL".to_string(),
            threshold: 500,
        }
    }
}

impl Settings {
    pub fn theme(&self) -> &'static ThemeStyles {
        if self.is_dark {
            &DARK
        } else {
            &LIGHT
        }
    }
}
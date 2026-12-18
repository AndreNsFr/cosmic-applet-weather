// Copyright 2026 Andre <usuario@exemplo.com>
// SPDX-License-Identifier: GPL-3.0-only

use cosmic_config::{CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, CosmicConfigEntry)]
#[version = 1]
pub struct WeatherAppletConfig {
    /// Latitude for weather location (auto-detected if 0.0)
    #[serde(default)]
    pub latitude: f64,
    /// Longitude for weather location (auto-detected if 0.0)
    #[serde(default)]
    pub longitude: f64,
    /// Custom location name (empty = auto from coordinates)
    pub location_name: String,
    /// Temperature unit: "celsius" or "fahrenheit"
    pub temperature_unit: String,
    /// Wind speed unit: "kmh", "ms", "mph", "kn"
    pub wind_speed_unit: String,
    /// Precipitation unit: "mm", "inch"
    pub precipitation_unit: String,
    /// Update interval in minutes
    pub update_interval_minutes: u32,
    /// Show weather icon in panel
    pub show_icon_in_panel: bool,
    /// Show temperature in panel
    pub show_temperature_in_panel: bool,
    /// Show condition text in panel
    pub show_condition_in_panel: bool,
    /// Use 24h time format
    pub time_format_24h: bool,
    /// Enable weather notifications for severe conditions
    pub enable_notifications: bool,
}

impl WeatherAppletConfig {
    pub fn default_location() -> (f64, f64) {
        // Default to São Paulo, Brazil
        (-23.5505, -46.6333)
    }
}

impl Default for WeatherAppletConfig {
    fn default() -> Self {
        Self {
            latitude: 0.0,
            longitude: 0.0,
            location_name: String::new(),
            temperature_unit: "celsius".to_string(),
            wind_speed_unit: "kmh".to_string(),
            precipitation_unit: "mm".to_string(),
            update_interval_minutes: 30,
            show_icon_in_panel: true,
            show_temperature_in_panel: true,
            show_condition_in_panel: false,
            time_format_24h: true,
            enable_notifications: false,
        }
    }
}
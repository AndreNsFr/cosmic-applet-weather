// Copyright 2026 Andre <usuario@exemplo.com>
// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherResponse {
    pub latitude: f64,
    pub longitude: f64,
    pub generationtime_ms: f64,
    pub utc_offset_seconds: i32,
    pub timezone: String,
    pub timezone_abbreviation: String,
    pub elevation: f64,
    pub current_weather: CurrentWeather,
    #[serde(default)]
    pub hourly: HourlyData,
    #[serde(default)]
    pub hourly_units: HourlyUnits,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CurrentWeather {
    pub temperature: f64,
    pub windspeed: f64,
    pub winddirection: f64,
    pub weathercode: i32,
    pub time: String,
    pub is_day: i32,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct HourlyData {
    pub time: Vec<String>,
    pub temperature_2m: Vec<f64>,
    pub relative_humidity_2m: Vec<i32>,
    pub precipitation_probability: Vec<i32>,
    pub precipitation: Vec<f64>,
    pub weathercode: Vec<i32>,
    pub windspeed_10m: Vec<f64>,
    pub winddirection_10m: Vec<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct HourlyUnits {
    pub time: String,
    pub temperature_2m: String,
    pub relative_humidity_2m: String,
    pub precipitation_probability: String,
    pub precipitation: String,
    pub weathercode: String,
    pub windspeed_10m: String,
    pub winddirection_10m: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GeocodingResponse {
    pub results: Vec<GeocodingResult>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GeocodingResult {
    pub id: i32,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: f64,
    pub feature_code: String,
    pub country_code: String,
    pub admin1_id: Option<i32>,
    pub admin2_id: Option<i32>,
    pub admin3_id: Option<i32>,
    pub admin4_id: Option<i32>,
    pub timezone: String,
    pub population: i32,
    pub postcodes: Option<Vec<String>>,
    pub country_id: i32,
    pub country: String,
    pub admin1: Option<String>,
    pub admin2: Option<String>,
    pub admin3: Option<String>,
    pub admin4: Option<String>,
}

impl GeocodingResult {
    pub fn display_name(&self) -> String {
        let mut parts = vec![self.name.clone()];
        if let Some(admin1) = &self.admin1 {
            parts.push(admin1.clone());
        }
        parts.push(self.country.clone());
        parts.join(", ")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum WeatherError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("API error: {0}")]
    Api(String),
    #[error("Parse error: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("Location not found")]
    LocationNotFound,
    #[error("Invalid coordinates")]
    InvalidCoordinates,
}

pub type WeatherResult<T> = Result<T, WeatherError>;

/// Weather condition codes from open-meteo.com (WMO codes)
pub fn weather_code_to_condition(code: i32) -> WeatherCondition {
    match code {
        0 => WeatherCondition::Clear,
        1 | 2 | 3 => WeatherCondition::PartlyCloudy,
        45 | 48 => WeatherCondition::Fog,
        51 | 53 | 55 => WeatherCondition::Drizzle,
        56 | 57 => WeatherCondition::FreezingDrizzle,
        61 | 63 | 65 => WeatherCondition::Rain,
        66 | 67 => WeatherCondition::FreezingRain,
        71 | 73 | 75 => WeatherCondition::Snow,
        77 => WeatherCondition::SnowGrains,
        80 | 81 | 82 => WeatherCondition::RainShowers,
        85 | 86 => WeatherCondition::SnowShowers,
        95 => WeatherCondition::Thunderstorm,
        96 | 99 => WeatherCondition::ThunderstormHail,
        _ => WeatherCondition::Unknown,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeatherCondition {
    Clear,
    PartlyCloudy,
    Fog,
    Drizzle,
    FreezingDrizzle,
    Rain,
    FreezingRain,
    Snow,
    SnowGrains,
    RainShowers,
    SnowShowers,
    Thunderstorm,
    ThunderstormHail,
    Unknown,
}

impl WeatherCondition {
    pub fn icon(&self) -> &'static str {
        match self {
            WeatherCondition::Clear => "☀️",
            WeatherCondition::PartlyCloudy => "⛅",
            WeatherCondition::Fog => "🌫️",
            WeatherCondition::Drizzle => "🌦️",
            WeatherCondition::FreezingDrizzle => "🌧️",
            WeatherCondition::Rain => "🌧️",
            WeatherCondition::FreezingRain => "🌧️",
            WeatherCondition::Snow => "❄️",
            WeatherCondition::SnowGrains => "❄️",
            WeatherCondition::RainShowers => "🌦️",
            WeatherCondition::SnowShowers => "🌨️",
            WeatherCondition::Thunderstorm => "⛈️",
            WeatherCondition::ThunderstormHail => "⛈️",
            WeatherCondition::Unknown => "❓",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            WeatherCondition::Clear => "Céu limpo",
            WeatherCondition::PartlyCloudy => "Parcialmente nublado",
            WeatherCondition::Fog => "Nevoeiro",
            WeatherCondition::Drizzle => "Chuvisco",
            WeatherCondition::FreezingDrizzle => "Chuvisco congelante",
            WeatherCondition::Rain => "Chuva",
            WeatherCondition::FreezingRain => "Chuva congelante",
            WeatherCondition::Snow => "Neve",
            WeatherCondition::SnowGrains => "Grãos de neve",
            WeatherCondition::RainShowers => "Pancadas de chuva",
            WeatherCondition::SnowShowers => "Pancadas de neve",
            WeatherCondition::Thunderstorm => "Tempestade",
            WeatherCondition::ThunderstormHail => "Tempestade com granizo",
            WeatherCondition::Unknown => "Desconhecido",
        }
    }

    pub fn is_severe(&self) -> bool {
        matches!(
            self,
            WeatherCondition::Thunderstorm
                | WeatherCondition::ThunderstormHail
                | WeatherCondition::FreezingRain
                | WeatherCondition::FreezingDrizzle
        )
    }
}

impl fmt::Display for WeatherCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}

pub struct WeatherClient {
    client: reqwest::Client,
    base_url: String,
}

impl Clone for WeatherClient {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            base_url: self.base_url.clone(),
        }
    }
}

impl WeatherClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: "https://api.open-meteo.com/v1/forecast".to_string(),
        }
    }

    pub async fn get_weather(
        &self,
        latitude: f64,
        longitude: f64,
        temperature_unit: &str,
        wind_speed_unit: &str,
        precipitation_unit: &str,
    ) -> WeatherResult<WeatherResponse> {
        let url = format!(
            "{}?latitude={}&longitude={}&current_weather=true&hourly=temperature_2m,relative_humidity_2m,precipitation_probability,precipitation,weathercode,windspeed_10m,winddirection_10m&temperature_unit={}&wind_speed_unit={}&precipitation_unit={}&timezone=auto",
            self.base_url, latitude, longitude, temperature_unit, wind_speed_unit, precipitation_unit
        );

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Err(WeatherError::Api(format!(
                "API returned status: {}",
                response.status()
            )));
        }

        let weather: WeatherResponse = response.json().await?;
        Ok(weather)
    }

    pub async fn search_location(&self, query: &str) -> WeatherResult<Vec<GeocodingResult>> {
        let url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?name={}&count=10&language=pt&format=json",
            urlencoding::encode(query)
        );

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Err(WeatherError::Api(format!(
                "Geocoding API returned status: {}",
                response.status()
            )));
        }

        let geo: GeocodingResponse = response.json().await?;
        Ok(geo.results)
    }

    pub async fn reverse_geocode(&self, latitude: f64, longitude: f64) -> WeatherResult<Option<String>> {
        let url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?latitude={}&longitude={}&count=1&language=pt&format=json",
            latitude, longitude
        );

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Ok(None);
        }

        let geo: GeocodingResponse = response.json().await?;
        Ok(geo.results.first().map(|r| r.display_name()))
    }
}

impl Default for WeatherClient {
    fn default() -> Self {
        Self::new()
    }
}
// Copyright 2026 Andre <usuario@exemplo.com>
// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    Element, Task,
    applet::{cosmic_panel_config::PanelAnchor, menu_button, padded_control},
    cosmic_theme::Spacing,
    iced::stream,
    iced::{
        Alignment, Length, Rectangle, Subscription,
        futures::{SinkExt, StreamExt, channel::mpsc},
        widget::{column, container, row, Space, Column},
        window,
    },
    theme,
    widget::{autosize, button, divider, rectangle_tracker::*, text, space},
};
use std::hash::Hash;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::{sync::watch, time};

use crate::{config::WeatherAppletConfig, fl, weather::{WeatherClient, WeatherCondition}};

static AUTOSIZE_MAIN_ID: LazyLock<cosmic::widget::Id> = LazyLock::new(|| cosmic::widget::Id::new("autosize-main"));

pub struct Window {
    core: cosmic::app::Core,
    popup: Option<window::Id>,
    rectangle_tracker: Option<cosmic::widget::rectangle_tracker::RectangleTracker<u32>>,
    rectangle: Rectangle,
    config: WeatherAppletConfig,
    weather_client: WeatherClient,
    current_weather: Option<crate::weather::WeatherResponse>,
    last_update: Option<std::time::Instant>,
    update_tx: watch::Sender<bool>,
    show_seconds_tx: watch::Sender<bool>,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    CloseRequested(window::Id),
    WeatherUpdated(Result<crate::weather::WeatherResponse, String>),
    Tick,
    ConfigChanged(WeatherAppletConfig),
    RefreshWeather,
    OpenLocationSettings,
    Rectangle(cosmic::widget::rectangle_tracker::RectangleUpdate<u32>),
}

impl Window {
    fn weather_subscription(&self) -> Subscription<Message> {
        let interval_secs = self.config.update_interval_minutes as u64 * 60;

        struct Wrapper {
            interval_secs: u64,
            id: &'static str,
        }

        impl Hash for Wrapper {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                self.id.hash(state);
            }
        }

        Subscription::run_with(
            Wrapper { interval_secs, id: "weather-sub" },
            |wrapper| {
                let interval_secs = wrapper.interval_secs;
                stream::channel(1, move |mut output: mpsc::Sender<Message>| async move {
                    let secs = interval_secs;
                    let mut timer = time::interval(Duration::from_secs(secs));
                    timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);

                    loop {
                        timer.tick().await;
                        let _ = output.send(Message::RefreshWeather).await;
                    }
                })
            }
        )
    }

    fn fetch_weather(&self) -> cosmic::app::Task<Message> {
        let client = self.weather_client.clone();
        let lat = self.config.latitude;
        let lon = self.config.longitude;
        let temp_unit = self.config.temperature_unit.clone();
        let wind_unit = self.config.wind_speed_unit.clone();
        let precip_unit = self.config.precipitation_unit.clone();

        cosmic::app::Task::perform(
            async move {
                match client
                    .get_weather(lat, lon, &temp_unit, &wind_unit, &precip_unit)
                    .await
                {
                    Ok(weather) => Ok(weather),
                    Err(e) => Err(e.to_string()),
                }
            },
            |result| cosmic::Action::App(Message::WeatherUpdated(result)),
        )
    }

    fn weather_popup_content(&self, weather: &crate::weather::WeatherResponse) -> Element<Message> {
        let current = &weather.current_weather;
        let condition = crate::weather::weather_code_to_condition(current.weathercode);
        let is_day = current.is_day == 1;

        let location_name = if self.config.location_name.is_empty() {
            weather.timezone.clone()
        } else {
            self.config.location_name.clone()
        };

        let temp_unit = if self.config.temperature_unit == "fahrenheit" { "°F" } else { "°C" };
        let wind_unit = match self.config.wind_speed_unit.as_str() {
            "ms" => "m/s",
            "mph" => "mph",
            "kn" => "kn",
            _ => "km/h",
        };

        let rows: Vec<Element<Message>> = vec![
            self.detail_row(fl!("condition").to_string(), condition.description().to_string()),
            self.detail_row(fl!("temperature").to_string(), format!("{:.1}{}", current.temperature, temp_unit)),
            self.detail_row(fl!("feels-like").to_string(), format!("{:.1}{}", current.temperature, temp_unit)),
            self.detail_row(fl!("wind").to_string(), format!("{:.1} {} ({}°)", current.windspeed, wind_unit, current.winddirection)),
            self.detail_row(fl!("humidity").to_string(), format!("{}%", weather.hourly.relative_humidity_2m.first().unwrap_or(&0))),
            self.detail_row(fl!("pressure").to_string(), "—".to_string()),
            self.detail_row(fl!("visibility").to_string(), "—".to_string()),
        ];

        // Add forecast
        let mut rows = rows;
        rows.push(space::vertical().height(Length::Fixed(10.0)).into());
        rows.push(text::body(fl!("forecast")).size(14).into());

        for i in 0..6.min(weather.hourly.time.len()) {
            if let (Some(time_str), Some(temp), Some(wcode)) = (
                weather.hourly.time.get(i),
                weather.hourly.temperature_2m.get(i),
                weather.hourly.weathercode.get(i),
            ) {
                let forecast_condition = crate::weather::weather_code_to_condition(*wcode);
                let time = time_str.split('T').nth(1).unwrap_or(time_str);
                rows.push(self.forecast_row(time.to_string(), forecast_condition, *temp, temp_unit.to_string()));
            }
        }

        let content = Column::with_children(rows)
            .spacing(8)
            .padding(16)
            .width(Length::Fixed(320.0));

        content.into()
    }

    fn detail_row(&self, label: String, value: String) -> Element<Message> {
        row![
            text::body(label).size(12),
            Space::new().width(Length::Fill),
            text::body(value).size(12),
        ]
        .into()
    }

    fn forecast_row(&self, time: String, condition: WeatherCondition, temp: f64, unit: String) -> Element<Message> {
        row![
            text::body(time).size(12).width(Length::Fixed(50.0)),
            text::body(condition.icon()).size(16),
            text::body(condition.description()).size(12).width(Length::Fill),
            text::body(format!("{:.0}{}", temp, unit)).size(12),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }
}

impl cosmic::Application for Window {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &str = "com.github.usuario.cosmic-applet-weather";

    fn init(core: cosmic::app::Core, _flags: Self::Flags) -> (Self, cosmic::app::Task<Self::Message>) {
        let config = WeatherAppletConfig::default();
        let (update_tx, _update_rx) = watch::channel(false);
        let (show_seconds_tx, _show_seconds_rx) = watch::channel(false);

        let window = Self {
            core,
            popup: None,
            rectangle_tracker: None,
            rectangle: Rectangle::default(),
            config: config.clone(),
            weather_client: WeatherClient::new(),
            current_weather: None,
            last_update: None,
            update_tx,
            show_seconds_tx,
        };

        let fetch_task = window.fetch_weather();
        (window, fetch_task)
    }

    fn core(&self) -> &cosmic::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::app::Core {
        &mut self.core
    }

    fn update(&mut self, message: Message) -> cosmic::app::Task<Message> {
        match message {
            Message::TogglePopup => {
                if let Some(p) = self.popup.take() {
                    cosmic::surface::surface_task(cosmic::surface::action::destroy_popup(p))
                } else {
                    cosmic::surface::surface_task(cosmic::surface::action::app_popup(
                        |_| Default::default(),
                        |app: &mut Self| {
                            let new_id = window::Id::unique();
                            app.popup = Some(new_id);

                            let mut popup_settings = app.core.applet.get_popup_settings(
                                app.core.main_window_id().unwrap(),
                                new_id,
                                None,
                                None,
                                None,
                            );

                            let Rectangle { x, y, width, height } = app.rectangle;
                            popup_settings.positioner.anchor_rect = Rectangle::<i32> {
                                x: x.max(1.) as i32,
                                y: y.max(1.) as i32,
                                width: width.max(1.) as i32,
                                height: height.max(1.) as i32,
                            };
                            popup_settings.positioner.size = None;
                            popup_settings
                        },
                        None,
                    ))
                }
            }
            Message::CloseRequested(id) => {
                if Some(id) == self.popup {
                    self.popup = None;
                }
                Task::none()
            }
            Message::WeatherUpdated(result) => {
                match result {
                    Ok(weather) => {
                        self.current_weather = Some(weather);
                        self.last_update = Some(std::time::Instant::now());
                    }
                    Err(e) => {
                        tracing::error!("Failed to fetch weather: {}", e);
                    }
                }
                Task::none()
            }
            Message::Tick => Task::none(),
            Message::ConfigChanged(new_config) => {
                let needs_refresh = new_config.latitude != self.config.latitude
                    || new_config.longitude != self.config.longitude
                    || new_config.temperature_unit != self.config.temperature_unit;
                self.config = new_config;
                if needs_refresh {
                    self.fetch_weather()
                } else {
                    Task::none()
                }
            }
            Message::RefreshWeather => self.fetch_weather(),
            Message::OpenLocationSettings => {
                Task::none()
            }
            Message::Rectangle(u) => {
                match u {
                    cosmic::widget::rectangle_tracker::RectangleUpdate::Rectangle(r) => {
                        self.rectangle = r.1;
                    }
                    cosmic::widget::rectangle_tracker::RectangleUpdate::Init(tracker) => {
                        self.rectangle_tracker = Some(tracker);
                    }
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let horizontal = matches!(
            self.core.applet.anchor,
            PanelAnchor::Top | PanelAnchor::Bottom
        );

        let (icon_text, temp_text) = if let Some(weather) = &self.current_weather {
            let current = &weather.current_weather;
            let condition = crate::weather::weather_code_to_condition(current.weathercode);
            let icon = condition.icon();
            let temp = format!("{:.0}°", current.temperature);
            (icon.to_string(), temp)
        } else {
            ("🌤️".to_string(), "--°".to_string())
        };

        let mut content = row![
            text(icon_text).size(16),
        ];

        if self.config.show_temperature_in_panel {
            content = content.push(text(temp_text).size(13));
        }

        if self.config.show_condition_in_panel {
            if let Some(weather) = &self.current_weather {
                let condition = crate::weather::weather_code_to_condition(weather.current_weather.weathercode);
                content = content.push(text(condition.description()).size(11));
            }
        }

        let button = button::custom(content)
            .padding(if horizontal {
                [0, self.core.applet.suggested_padding(true).0]
            } else {
                [self.core.applet.suggested_padding(true).0, 0]
            })
            .on_press(Message::TogglePopup)
            .class(cosmic::theme::Button::AppletIcon);

        autosize::autosize(
            if let Some(tracker) = self.rectangle_tracker.as_ref() {
                Element::from(tracker.container(0, button).ignore_bounds(true))
            } else {
                button.into()
            },
            AUTOSIZE_MAIN_ID.clone(),
        )
        .into()
    }

    fn view_window(&self, _id: window::Id) -> Element<Message> {
        let Spacing { space_xxs, space_s, .. } = theme::active().cosmic().spacing;

        let content: Element<Message> = if let Some(weather) = &self.current_weather {
            self.weather_popup_content(weather)
        } else {
            column![
                text::body(fl!("loading-weather")).size(14),
                space::vertical().height(Length::Fixed(20.0)),
                text::body("Carregando...").size(12),
            ]
            .spacing(10)
            .padding(20)
            .align_x(Alignment::Center)
            .into()
        };

        let content_list = column![
            container(content).padding([8, 0]),
            padded_control(divider::horizontal::default()).padding([space_xxs, space_s]),
            menu_button(text::body(fl!("location-settings")).size(13))
                .on_press(Message::OpenLocationSettings),
        ]
        .padding([8, 0]);

        self.core
            .applet
            .popup_container(container(content_list))
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            self.weather_subscription(),
        ])
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        if Some(id) == self.popup {
            Some(Message::CloseRequested(id))
        } else {
            None
        }
    }
}

// Popup window for the applet
pub struct Popup {
    core: cosmic::app::Core,
}

impl cosmic::Application for Popup {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &str = "com.github.usuario.cosmic-applet-weather.popup";

    fn init(core: cosmic::app::Core, _flags: Self::Flags) -> (Self, cosmic::app::Task<Self::Message>) {
        (Self { core }, cosmic::Task::none())
    }

    fn core(&self) -> &cosmic::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::app::Core {
        &mut self.core
    }

    fn view(&self) -> Element<Message> {
        text("Weather Popup").into()
    }
}
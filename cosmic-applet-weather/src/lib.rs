// Copyright 2026 Andre <usuario@exemplo.com>
// SPDX-License-Identifier: GPL-3.0-only

pub use cosmic_applets_config::weather as config;

mod localize;
mod weather;
mod window;

use window::Window;

pub fn run() -> cosmic::iced::Result {
    localize::localize();

    cosmic::applet::run::<Window>(())
}
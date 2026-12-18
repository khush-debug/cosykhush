mod app;
mod applications;
mod components;
mod core;
mod desktop;
mod room;
mod services;
mod utils;
mod windows;

use app::App;
use leptos::prelude::*;

fn main() {
    mount_to_body(App);
}

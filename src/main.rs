mod utils;
use anyhow::{Error, Result};
use chrono::Local;
use std::{fs, thread};
use utils::{config, general, notify};

fn main() -> Result<()> {
    let content = fs::read_to_string(general::check_path())?;
    let config: config::Config = toml::from_str(&content)?;

    libnotify::init("remindr").map_err(Error::msg)?;
    loop {
        let now = Local::now();
        let tasks = general::check_day(&config, &now);

        notify::notify_user(tasks, &now, &config);
        thread::sleep(notify::until_next_task(tasks, &now));
    }
}

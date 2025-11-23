mod utils;
use anyhow::{Error, Result};
use chrono::Local;
use std::{fs, thread};

fn main() -> Result<()> {
    let content = fs::read_to_string("config.toml")?;
    let config: utils::Config = toml::from_str(&content)?;

    libnotify::init("remindr").map_err(Error::msg)?;

    loop {
        let now = Local::now();
        let tasks = utils::check_day(&config, &now);

        utils::notify_user(tasks, &now, &config);
        // thread::sleep(utils::wait_time(&now));
        thread::sleep(utils::until_next_task(tasks, &now));
    }
}

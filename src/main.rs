mod utils;
use anyhow::{Error, Result};
use chrono::Local;
use libnotify::init;
use std::thread::sleep;
use utils::*;

fn main() -> Result<()> {
    let content = std::fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&content)?;

    init("remindr").map_err(Error::msg)?;

    loop {
        let rn = Local::now();

        check_day(&config, &rn);
        sleep(wait_time(&rn));
    }
}

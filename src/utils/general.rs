use std::{env, path::PathBuf};

use crate::utils::config::{Config, Task};
use chrono::{DateTime, Datelike, Local, Weekday};

pub fn check_day<'a>(config: &'a Config, now: &DateTime<Local>) -> &'a Vec<Task> {
    return match now.weekday() {
        Weekday::Mon => &config.schedule.monday,
        Weekday::Tue => &config.schedule.tuesday,
        Weekday::Wed => &config.schedule.wednesday,
        Weekday::Thu => &config.schedule.thursday,
        Weekday::Fri => &config.schedule.friday,
        Weekday::Sat => &config.schedule.saturday,
        Weekday::Sun => &config.schedule.sunday,
    };
}

pub fn check_path() -> PathBuf {
    env::home_dir()
        .map(|home| home.join(".config/remindr/config.toml"))
        .filter(|path| path.exists())
        .unwrap_or_else(|| PathBuf::from("config.toml"))
}

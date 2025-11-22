#![allow(unused)]

use chrono::{DateTime, Datelike, Local, Timelike, Weekday};
use libnotify::Notification;
use serde::Deserialize;
use std::time::Duration;
use toml::value::Time;

#[derive(Deserialize)]
pub struct Config {
    pub general: General,
    pub schedule: Schedule,
}

#[derive(Deserialize)]
pub struct General {
    pub user: String,

    #[allow(unused)]
    pub bell: bool,
}

#[derive(Deserialize)]
pub struct Schedule {
    pub monday: Vec<Task>,
    pub tuesday: Vec<Task>,
    pub wednesday: Vec<Task>,
    pub thursday: Vec<Task>,
    pub friday: Vec<Task>,
    pub saturday: Vec<Task>,
    pub sunday: Vec<Task>,
}

#[derive(Deserialize, Debug)]
pub struct Task {
    pub name: String,
    pub time: Time,
}

pub fn wait_time(rn: &DateTime<Local>) -> Duration {
    let wait = (60 - rn.second()) as u64;
    Duration::from_secs(wait)
}

pub fn check_day(config: &Config, rn: &DateTime<Local>) {
    let tasks = match rn.weekday() {
        Weekday::Mon => &config.schedule.monday,
        Weekday::Tue => &config.schedule.tuesday,
        Weekday::Wed => &config.schedule.wednesday,
        Weekday::Thu => &config.schedule.thursday,
        Weekday::Fri => &config.schedule.friday,
        Weekday::Sat => &config.schedule.saturday,
        Weekday::Sun => &config.schedule.sunday,
    };

    tasks
        .iter()
        .filter(|task| {
            let time = task.time;
            rn.hour() == time.hour.into() && rn.minute() == time.minute.into()
        })
        .for_each(|task| {
            let msg = format!("{}, it's time to do {}", &config.general.user, task.name);
            let n = Notification::new("remindr", Some(msg.as_str()), None);
            if n.show().is_err() {
                eprintln!("Unable to show notification");
            }
        });
}

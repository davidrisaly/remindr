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

#[allow(unused)]
pub fn until_next_task(tasks: &Vec<Task>, now: &DateTime<Local>) -> Duration {
    let next_task = tasks
        .iter()
        .filter(|task| {
            u32::from(task.time.hour) >= now.hour() && u32::from(task.time.minute) == now.minute()
        })
        .min_by_key(|task| task.time.hour);

    let duration = next_task
        .map(|task| {
            let secs_h = task.time.hour as u64 * 3600;
            let secs_m = task.time.minute as u64 * 60;
            Duration::from_secs(secs_h + secs_m)
        })
        .unwrap_or_else(|| Duration::from_secs(60 - now.second() as u64));

    duration
}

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

pub fn notify_user(tasks: &Vec<Task>, now: &DateTime<Local>, config: &Config) {
    tasks
        .iter()
        .filter(|task| {
            let time = task.time;
            now.hour() == time.hour.into() && now.minute() == time.minute.into()
        })
        .for_each(|task| {
            let msg = format!("{}, it's time to do {}", &config.general.user, task.name);
            let n = Notification::new("remindr", Some(msg.as_str()), None);
            if n.show().is_err() {
                eprintln!("Unable to show notification");
            }
            if config.general.bell == true {
                println!("everybody, bell is on!");
            }
        });
}

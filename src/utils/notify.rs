use crate::utils::config::{Config, Task};
use anyhow::Result;
use chrono::{DateTime, Local, Timelike};
use libnotify::Notification;
use rodio::{Decoder, OutputStreamBuilder, Sink};
use std::fs::File;
use std::time::Duration;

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
                play_sound(&config.general.ringtone)
                    .unwrap_or_else(|e| eprintln!("Unable to play notification sound: {e}"));
            }
        });
}

pub fn play_sound(filename: &str) -> Result<()> {
    let stream_handle = OutputStreamBuilder::open_default_stream()?;
    let sink = Sink::connect_new(stream_handle.mixer());
    let file = File::open(filename)?;

    sink.append(Decoder::try_from(file)?);
    sink.sleep_until_end();

    Ok(())
}

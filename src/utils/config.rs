use serde::Deserialize;
use toml::value::Time;

#[derive(Deserialize)]
pub struct Config {
    pub general: General,
    pub schedule: Schedule,
}

#[derive(Deserialize)]
pub struct General {
    pub user: String,
    pub bell: bool,
    pub ringtone: String,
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

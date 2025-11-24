# remindr

A program that reminds you with your daily tasks.
You can set your daily task in the config file, you can also customizing the ringtone in the config file!

Build it with cargo:
```
cargo build --release
```
And, run it!
```
./target/debug/remindr
```

## QnA
1. Where's the config file? and how do i configure it?
> The config file is located on `~/.config/remindr/config.toml` or fallback to the relative path (`./config.toml`).  
> The configuration uses toml as it's format. This is the example what the configuration looks like:
```toml
[general]
user = "hyprviel"
bell = true # for enable/disable ringtone
ringtone = "default.mp3"

[schedule]
# day-spesific task, in this case is for monday
monday = [
    # this is the format to defining task
    { name = "task", time = 07:15:00 }
]
tuesday = [
    # this' how you define it when you have 2 tasks
    { name = "task", time = 07:15:00 },
    { name = "task", time = 07:20:00 }
]
wednesday = [
    # or even 3 tasks!
    { name = "task", time = 07:15:00 },
    { name = "task", time = 07:20:00 },
    { name = "task", time = 07:25:00 }
]
thursday = []
friday = []
saturday = []
sunday = []
```

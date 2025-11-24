use anyhow::Result;
use rodio::{Decoder, OutputStreamBuilder, Sink};
use std::fs::File;

pub fn play(filename: &str) -> Result<()> {
    let stream_handle = OutputStreamBuilder::open_default_stream()?;
    let sink = Sink::connect_new(stream_handle.mixer());
    let file = File::open(filename)?;

    sink.append(Decoder::try_from(file)?);
    sink.sleep_until_end();

    Ok(())
}

//! Plays the synth through the default output device.

use super::synth::{AudioCommand, Synth};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::mpsc::{self, Receiver, Sender};

/// Handle to the audio stream. If no device is available the game runs silently.
pub struct AudioOut {
    sender: Sender<AudioCommand>,
    _stream: Option<Stream>,
}

impl AudioOut {
    pub fn start() -> AudioOut {
        let (sender, receiver) = mpsc::channel();
        let stream = match open_stream(receiver) {
            Ok(stream) => Some(stream),
            Err(err) => {
                eprintln!("audio disabled: {err}");
                None
            }
        };
        AudioOut {
            sender,
            _stream: stream,
        }
    }

    pub fn send(&self, command: AudioCommand) {
        // If the stream is gone there is nobody to tell; that's fine.
        let _ = self.sender.send(command);
    }
}

fn open_stream(receiver: Receiver<AudioCommand>) -> Result<Stream, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("no audio output device")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    match format {
        SampleFormat::F32 => build::<f32>(&device, config, receiver),
        SampleFormat::I16 => build::<i16>(&device, config, receiver),
        SampleFormat::U16 => build::<u16>(&device, config, receiver),
        SampleFormat::I32 => build::<i32>(&device, config, receiver),
        other => Err(format!("unsupported sample format {other}")),
    }
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    receiver: Receiver<AudioCommand>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let mut synth = Synth::new(config.sample_rate as f32);
    let mut mono = Vec::new();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                while let Ok(command) = receiver.try_recv() {
                    synth.handle(command);
                }
                mono.resize(data.len() / channels, 0.0);
                synth.render(&mut mono);
                for (frame, &value) in data.chunks_mut(channels).zip(&mono) {
                    frame.fill(T::from_sample(value));
                }
            },
            |err| eprintln!("audio stream error: {err}"),
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

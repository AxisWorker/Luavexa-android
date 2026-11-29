//! Android output owns its CPAL stream so it can quiesce callbacks before close.
use rodio::cpal::{
    self,
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SampleFormat, SizedSample,
};
use rodio::mixer::{mixer, Mixer};
use std::time::Duration;

pub(super) struct OutputDevice {
    stream: cpal::Stream,
    mixer: Mixer,
}

impl OutputDevice {
    pub(super) fn mixer(&self) -> &Mixer {
        &self.mixer
    }
}

impl Drop for OutputDevice {
    fn drop(&mut self) {
        // CPAL's AAudio pause requests a pause and waits for the Pausing state
        // to change. Keep the stream and callback-owned mixer alive meanwhile.
        if let Err(error) = self.stream.pause() {
            log::warn!("audio output pause before close failed: {error}");
        }
        // Legacy AAudio can deliver a trailing callback around shutdown.
        // Oboe also allows a settling interval before closing a stopped stream.
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub(super) fn open_default_sink() -> Result<OutputDevice, String> {
    let host = cpal::default_host();
    let default = host
        .default_output_device()
        .ok_or("no default output device")?;
    match open_device(&default) {
        Ok(output) => Ok(output),
        Err(original) => {
            for device in host.output_devices().map_err(|error| error.to_string())? {
                if let Ok(output) = open_device(&device) {
                    return Ok(output);
                }
            }
            Err(original)
        }
    }
}

fn open_device(device: &cpal::Device) -> Result<OutputDevice, String> {
    let default = device
        .default_output_config()
        .map_err(|error| error.to_string())?;
    // Preserve rodio 0.23's default-device buffer policy (about 50 ms,
    // rounded to the nearest power of two). Fallbacks use CPAL defaults.
    let frames = default.sample_rate() / 20;
    let upper = frames.max(1).next_power_of_two();
    let lower = (upper / 2).max(1);
    let buffer = if frames.saturating_sub(lower) <= upper - frames {
        lower
    } else {
        upper
    };
    match open_config(device, &default, cpal::BufferSize::Fixed(buffer)) {
        Ok(output) => Ok(output),
        Err(original) => {
            let alternatives = rodio::stream::supported_output_configs(device)
                .map_err(|error| error.to_string())?;
            for config in alternatives {
                if let Ok(output) = open_config(device, &config, cpal::BufferSize::Default) {
                    return Ok(output);
                }
            }
            Err(original)
        }
    }
}

fn open_config(
    device: &cpal::Device,
    supported: &cpal::SupportedStreamConfig,
    buffer_size: cpal::BufferSize,
) -> Result<OutputDevice, String> {
    let channels = rodio::ChannelCount::new(supported.channels()).ok_or("zero output channels")?;
    let rate = rodio::SampleRate::new(supported.sample_rate()).ok_or("zero output sample rate")?;
    let (mixer, source) = mixer(channels, rate);
    let mut config = supported.config();
    config.buffer_size = buffer_size;
    // The Android AAudio backend accepts PCM float and PCM i16.
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build_stream::<f32>(device, config, source),
        SampleFormat::I16 => build_stream::<i16>(device, config, source),
        format => {
            return Err(format!(
                "unsupported Android output sample format: {format}"
            ))
        }
    }
    .map_err(|error| error.to_string())?;
    let output = OutputDevice { stream, mixer };
    output.stream.play().map_err(|error| error.to_string())?;
    Ok(output)
}

fn build_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut source: rodio::mixer::MixerSource,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            fill_samples(&mut source, data);
        },
        |error| log::warn!("audio stream error: {error}"),
        None,
    )
}

fn fill_samples<T>(source: &mut rodio::mixer::MixerSource, data: &mut [T])
where
    T: SizedSample + FromSample<f32>,
{
    for sample in data {
        *sample = source.next().map(T::from_sample).unwrap_or(T::EQUILIBRIUM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_mixer_fills_the_entire_output_with_silence() {
        let (_, mut source) = mixer(
            rodio::ChannelCount::new(1).unwrap(),
            rodio::SampleRate::new(48000).unwrap(),
        );
        let mut data = [123i16; 16];
        fill_samples(&mut source, &mut data);
        assert_eq!(data, [0; 16]);
    }

    #[test]
    fn mixer_samples_reach_float_and_integer_outputs() {
        fn source() -> rodio::mixer::MixerSource {
            let channels = rodio::ChannelCount::new(1).unwrap();
            let rate = rodio::SampleRate::new(48000).unwrap();
            let (mixer, source) = mixer(channels, rate);
            mixer.add(rodio::buffer::SamplesBuffer::new(
                channels,
                rate,
                vec![0.5; 16],
            ));
            source
        }
        let mut floats = [0.0f32; 4];
        fill_samples(&mut source(), &mut floats);
        assert_eq!(floats, [0.5; 4]);
        let mut integers = [0i16; 4];
        fill_samples(&mut source(), &mut integers);
        assert_eq!(integers, [16384; 4]);
    }
}

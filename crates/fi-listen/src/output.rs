//! The device of the system.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, I24, SampleFormat, SizedSample, SupportedStreamConfig};

use crate::{Control, ListenError, Mix, Pair};

/// Where a pair is heard.
pub trait Sink: Send + Sync {
    /// The rate it would play at, as near as it can to this one.
    fn rate(&self, wanted: u32) -> Result<u32, ListenError>;

    /// Opens it, in silence until the control asks for something.
    fn start(&self, pair: Pair, volume: f32) -> Result<Playing, ListenError>;
}

/// It sounds for as long as this is kept.
pub struct Playing {
    pub control: Arc<Control>,
    _alive: Sender<()>,
}

impl Playing {
    /// With what a sink keeps the other end of, to know when it is over.
    pub fn new(control: Arc<Control>) -> (Self, Receiver<()>) {
        let (alive, over) = channel();
        let playing = Self {
            control,
            _alive: alive,
        };
        (playing, over)
    }
}

/// The device that the system has chosen.
pub struct Device;

/// How long a device may take to open.
const PATIENCE: Duration = Duration::from_secs(5);

impl Sink for Device {
    fn rate(&self, wanted: u32) -> Result<u32, ListenError> {
        Ok(config(&device()?, wanted)?.sample_rate())
    }

    fn start(&self, pair: Pair, volume: f32) -> Result<Playing, ListenError> {
        let control = Arc::new(Control::new(volume));
        let (playing, over) = Playing::new(control.clone());
        let (opened, answer) = channel();
        // A stream stays in the thread that made it.
        let run = move || match open(Arc::new(pair), control) {
            Ok(stream) => {
                let _ = opened.send(Ok(()));
                // Until the other end is dropped.
                let _ = over.recv();
                drop(stream);
            }
            Err(error) => {
                let _ = opened.send(Err(error));
            }
        };
        let thread = thread::Builder::new().name("sound".to_owned()).spawn(run);
        thread.map_err(|error| ListenError::Device(error.to_string()))?;
        match answer.recv_timeout(PATIENCE) {
            Ok(answer) => answer.map(|()| playing),
            Err(_) => Err(ListenError::Device("it does not answer".to_owned())),
        }
    }
}

fn failed(error: cpal::Error) -> ListenError {
    ListenError::Device(error.to_string())
}

fn device() -> Result<cpal::Device, ListenError> {
    let device = cpal::default_host().default_output_device();
    device.ok_or(ListenError::NoDevice)
}

/// What the device would play in anyway, at the rate that is wanted if it has
/// it.
fn config(device: &cpal::Device, wanted: u32) -> Result<SupportedStreamConfig, ListenError> {
    let usual = device.default_output_config().map_err(failed)?;
    let all = device.supported_output_configs().map_err(failed)?;
    let alike = all.filter(|one| {
        one.channels() == usual.channels() && one.sample_format() == usual.sample_format()
    });
    let at_rate = |one: cpal::SupportedStreamConfigRange| one.try_with_sample_rate(wanted);
    Ok(alike.filter_map(at_rate).next().unwrap_or(usual))
}

fn open(pair: Arc<Pair>, control: Arc<Control>) -> Result<cpal::Stream, ListenError> {
    let device = device()?;
    let config = config(&device, pair.rate())?;
    if config.sample_rate() != pair.rate() {
        // It changed since the pair was made for it.
        return Err(ListenError::Device("its rate has changed".to_owned()));
    }
    let mix = Mix::new(pair, control.clone());
    let stream = match config.sample_format() {
        SampleFormat::F32 => stream::<f32>(&device, &config, mix, control),
        SampleFormat::F64 => stream::<f64>(&device, &config, mix, control),
        SampleFormat::I16 => stream::<i16>(&device, &config, mix, control),
        SampleFormat::I24 => stream::<I24>(&device, &config, mix, control),
        SampleFormat::I32 => stream::<i32>(&device, &config, mix, control),
        SampleFormat::U8 => stream::<u8>(&device, &config, mix, control),
        SampleFormat::U16 => stream::<u16>(&device, &config, mix, control),
        other => Err(ListenError::Device(format!("it plays in {other}"))),
    }?;
    stream.play().map_err(failed)?;
    Ok(stream)
}

/// Whether the sound ends with this. A busy computer that comes late, or
/// headphones that are plugged in, end nothing.
fn ends(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
    )
}

fn stream<T: SizedSample + FromSample<f32> + Send + 'static>(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    mut mix: Mix,
    control: Arc<Control>,
) -> Result<cpal::Stream, ListenError> {
    let channels = usize::from(config.channels()).max(1);
    let fill = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
        for frame in out.chunks_mut(channels) {
            let [left, right] = mix.next_frame();
            if let [only] = frame {
                *only = T::from_sample((left + right) / 2.0);
                continue;
            }
            // Beyond the first two there is nobody to hear.
            let ears = [left, right].into_iter().chain(std::iter::repeat(0.0));
            for (out, value) in frame.iter_mut().zip(ears) {
                *out = T::from_sample(value);
            }
        }
    };
    let lost = move |error: cpal::Error| {
        if ends(error.kind()) {
            control.lose();
        }
    };
    let built = device.build_output_stream((*config).into(), fill, lost, None);
    built.map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_that_goes_on_is_not_lost() {
        assert!(!ends(ErrorKind::Xrun));
        assert!(!ends(ErrorKind::DeviceChanged));
        assert!(ends(ErrorKind::DeviceNotAvailable));
        assert!(ends(ErrorKind::StreamInvalidated));
    }
}

//! The versions made from each genuine recording (spec §6.2).

use std::path::Path;
use std::process::Command;

/// Seconds of a recording that a variant is made from.
const LENGTH: u32 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Variant {
    Original,
    Lossy(Encoder),
    /// A lossy version that was changed afterwards, which hides its traces.
    Disguised(Encoder, Disguise),
    /// Raised to this sample rate, in 24 bits.
    Raised(u32, Resampler),
    /// 16 bits stored as 24.
    Padded,
    /// Coded at 48 kHz, as the sound of a video is.
    LossyAt48(Encoder),
    /// A steep low-pass at this frequency, as some masters have, at this
    /// sample rate: raised to it with a steep filter if it is not 44.1 kHz. It must never be more than suspicious.
    Filtered(u32, u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoder {
    /// Constant bitrate, in kbps.
    Mp3(u32),
    /// Variable bitrate, by quality.
    Mp3Vbr(u32),
    Aac(u32),
    Opus(u32),
    /// By quality.
    Vorbis(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disguise {
    /// The start is cut by a number of samples that fits no block.
    Trim,
    /// 2 dB quieter, with dither.
    Gain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resampler {
    /// A long filter, which leaves nothing above the old highest frequency
    /// unless the peaks clip.
    Steep,
    /// The default one of `ffmpeg`: short, it lets a mirror image of the
    /// highest sounds through.
    Simple,
}

impl Variant {
    pub fn all() -> Vec<Self> {
        use Disguise::{Gain, Trim};
        use Encoder::{Aac, Mp3, Mp3Vbr, Opus, Vorbis};
        let lossy = [
            Mp3(128),
            Mp3(192),
            Mp3(256),
            Mp3(320),
            Mp3Vbr(0),
            Mp3Vbr(2),
            Aac(128),
            Aac(192),
            Aac(256),
            Opus(96),
            Opus(128),
            Opus(192),
            Vorbis(5),
            Vorbis(8),
        ];
        let disguised = [Mp3(192), Mp3(320), Aac(256)]
            .into_iter()
            .flat_map(|e| [Self::Disguised(e, Trim), Self::Disguised(e, Gain)]);
        std::iter::once(Self::Original)
            .chain(lossy.into_iter().map(Self::Lossy))
            .chain(disguised)
            .chain([
                Self::Raised(96_000, Resampler::Steep),
                Self::Raised(192_000, Resampler::Steep),
                Self::Raised(96_000, Resampler::Simple),
                Self::Padded,
                Self::LossyAt48(Mp3(320)),
                Self::Filtered(20_000, 44_100),
                Self::Filtered(20_500, 48_000),
            ])
            .collect()
    }

    pub fn name(&self) -> String {
        match self {
            Self::Original => "original".to_owned(),
            Self::Lossy(encoder) => encoder.name(),
            Self::Disguised(encoder, Disguise::Trim) => format!("{}+trim", encoder.name()),
            Self::Disguised(encoder, Disguise::Gain) => format!("{}+gain", encoder.name()),
            Self::Raised(rate, Resampler::Steep) => format!("raised-{rate}"),
            Self::Raised(rate, Resampler::Simple) => format!("raised-{rate}-simple"),
            Self::Padded => "padded-24".to_owned(),
            Self::LossyAt48(encoder) => format!("{}-at-48000", encoder.name()),
            Self::Filtered(hz, 44_100) => format!("filtered-{hz}"),
            Self::Filtered(hz, rate) => format!("filtered-{hz}-at-{rate}"),
        }
    }

    /// Writes this version of a stretch in the middle of `original`, which
    /// lasts `seconds`, to `folder/variant.wav`.
    pub(crate) fn make(&self, original: &Path, seconds: f64, folder: &Path) -> Result<(), String> {
        let start = ((seconds - f64::from(LENGTH)) / 2.0).max(0.0).to_string();
        let length = LENGTH.to_string();
        let cut = ["-ss", &start, "-t", &length];
        let output = folder.join("variant.wav");
        let deep = |more: &[&str]| {
            let arguments = [&["-c:a", "pcm_s24le"], more].concat();
            ffmpeg(&cut, original, &arguments, &output)
        };
        let (encoder, disguise): (_, &[&str]) = match self {
            Self::Original => return Err("the original needs no version".to_owned()),
            Self::Padded => return deep(&[]),
            Self::Raised(rate, Resampler::Simple) => return deep(&["-ar", &rate.to_string()]),
            Self::Raised(rate, Resampler::Steep) => {
                let filter = format!("aresample={rate}:resampler=soxr:precision=28");
                return deep(&["-af", &filter]);
            }
            Self::Filtered(hz, rate) => {
                let filter = format!(
                    "aresample={rate}:resampler=soxr:precision=28,\
                     firequalizer=gain='if(lt(f,{hz}),0,-150)':delay=0.05"
                );
                return deep(&["-af", &filter]);
            }
            Self::Lossy(encoder) | Self::LossyAt48(encoder) => (encoder, &[]),
            Self::Disguised(encoder, Disguise::Trim) => {
                (encoder, &["-af", "atrim=start_sample=777"])
            }
            Self::Disguised(encoder, Disguise::Gain) => (
                encoder,
                &[
                    "-af",
                    "volume=-2dB:precision=float,aresample=osf=s16:dither_method=triangular",
                ],
            ),
        };
        let coded = folder.join(format!("coded.{}", encoder.extension()));
        let rate = match self {
            Self::LossyAt48(_) => "48000",
            _ => "44100",
        };
        let mut arguments = encoder.arguments();
        if matches!(self, Self::LossyAt48(_)) {
            arguments.extend(["-ar".to_owned(), rate.to_owned()]);
        }
        ffmpeg(&cut, original, &arguments, &coded)?;
        let format = ["-ar", rate, "-c:a", "pcm_s16le"];
        ffmpeg(&[], &coded, &[disguise, &format].concat(), &output)
    }
}

impl Encoder {
    fn name(self) -> String {
        match self {
            Self::Mp3(kbps) => format!("mp3-{kbps}"),
            Self::Mp3Vbr(quality) => format!("mp3-v{quality}"),
            Self::Aac(kbps) => format!("aac-{kbps}"),
            Self::Opus(kbps) => format!("opus-{kbps}"),
            Self::Vorbis(quality) => format!("vorbis-q{quality}"),
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Mp3(_) | Self::Mp3Vbr(_) => "mp3",
            Self::Aac(_) => "m4a",
            Self::Opus(_) => "opus",
            Self::Vorbis(_) => "ogg",
        }
    }

    fn arguments(self) -> Vec<String> {
        let (codec, option, value) = match self {
            Self::Mp3(kbps) => ("libmp3lame", "-b:a", format!("{kbps}k")),
            Self::Mp3Vbr(quality) => ("libmp3lame", "-q:a", quality.to_string()),
            Self::Aac(kbps) => ("aac", "-b:a", format!("{kbps}k")),
            Self::Opus(kbps) => ("libopus", "-b:a", format!("{kbps}k")),
            Self::Vorbis(quality) => ("libvorbis", "-q:a", quality.to_string()),
        };
        vec!["-c:a".into(), codec.into(), option.into(), value]
    }
}

fn ffmpeg(
    before: &[&str],
    input: &Path,
    arguments: &[impl AsRef<std::ffi::OsStr>],
    output: &Path,
) -> Result<(), String> {
    let result = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y", "-threads", "1"])
        .args(before)
        .arg("-i")
        .arg(input)
        .args(["-map", "0:a:0", "-map_metadata", "-1"])
        .args(arguments)
        .arg(output)
        .output();
    match result {
        Ok(result) if result.status.success() => Ok(()),
        Ok(result) => Err(format!("ffmpeg stopped with {}", result.status)),
        Err(error) => Err(format!("ffmpeg could not be run: {error}")),
    }
}

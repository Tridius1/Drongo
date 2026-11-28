//

use crate::formats::media_format::MediaSetting;

#[derive(Clone, Copy)]
pub enum Codec {
    Audio(AudioCodec),
    Video(VideoCodec),
}

#[derive(Clone, Copy)]
pub struct AudioCodec {
    pub display_name: &'static str,
    pub encoder: &'static Encoder,
}

#[derive(Clone, Copy)]
pub struct VideoCodec {
    pub display_name: &'static str,
    pub encoders: &'static [Encoder],
}

// Used to specify the hardware used by encoders
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hardware {
    CPU,
    NVIDIA,
    AMD,
}

#[derive(Clone, Copy)]
pub struct Encoder {
    pub hardware: Hardware,
    pub ffmpeg_argument: &'static str,
    pub settings: &'static [MediaSetting],
}


impl Codec {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Audio(codec) => codec.display_name,
            Self::Video(codec) => codec.display_name,
        }
    }

    pub fn encoder(&self, hardware_mode: Option<Hardware>) -> Option<&'static Encoder> {
        match self {
            Self::Audio(codec) => Some(codec.encoder),
            Self::Video(codec) => {
                let hardware = hardware_mode.unwrap_or(Hardware::CPU);

                codec.encoders.iter()
                    .find(|encoder| encoder.hardware == hardware)
            }
        }
    }
}


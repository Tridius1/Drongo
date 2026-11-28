// Defining and implementing media format struct

use crate::formats::Codec;

#[derive(Clone, Copy)]
pub enum MediaFormat {
    Image(ImageFormat),
    Audio(AudioFormat),
    Video(VideoFormat),
}

#[derive(Clone, Copy)]
pub struct ImageFormat {
    pub display_name: &'static str,
    pub extension: &'static str,
    pub settings: &'static [MediaSetting],
}

#[derive(Clone, Copy)]
pub struct AudioFormat {
    pub display_name: &'static str,
    pub extension: &'static str,
    pub codecs: &'static [Codec],
    pub settings: &'static [MediaSetting],
}

#[derive(Clone, Copy)]
pub struct VideoFormat {
    pub display_name: &'static str,
    pub extension: &'static str,
    pub video_codecs: &'static [Codec],
    pub audio_codecs: &'static [Codec],
    pub settings: &'static [MediaSetting],
}


impl MediaFormat {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Image(format) => format.display_name,
            Self::Audio(format) => format.display_name,
            Self::Video(format) => format.display_name,
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Self::Image(format) => format.extension,
            Self::Audio(format) => format.extension,
            Self::Video(format) => format.extension,
        }
    }
}


#[derive(Clone, Copy)]
pub enum MediaSetting {
    Integer(IntegerSetting),
    Float(FloatSetting),
    Boolean(BooleanSetting),
    Choice(ChoiceSetting),
}

#[derive(Clone, Copy)]
pub struct IntegerSetting {
    pub name: &'static str,
    pub ffmpeg_argument: &'static str,
    pub description: Option<&'static str>,
    pub min: i64,
    pub max: i64,
    pub default: i64,
}

#[derive(Clone, Copy)]
pub struct FloatSetting {
    pub name: &'static str,
    pub ffmpeg_argument: &'static str,
    pub description: Option<&'static str>,
    pub min: f64,
    pub max: f64,
    pub default: f64,
}

#[derive(Clone, Copy)]
pub struct BooleanSetting {
    pub name: &'static str,
    pub ffmpeg_argument: &'static str,
    pub description: Option<&'static str>,
    pub default: bool,
}

#[derive(Clone, Copy)]
pub struct ChoiceSetting {
    pub name: &'static str,
    pub ffmpeg_argument: &'static str,
    pub description: Option<&'static str>,
    pub choices: &'static [SettingChoice],
    pub default: usize,
}

#[derive(Clone, Copy)]
pub struct SettingChoice {
    pub display_name: &'static str,
    pub value: &'static str,
}

impl MediaSetting {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Integer(setting) => setting.name,
            Self::Float(setting) => setting.name,
            Self::Boolean(setting) => setting.name,
            Self::Choice(setting) => setting.name,
        }
    }
}

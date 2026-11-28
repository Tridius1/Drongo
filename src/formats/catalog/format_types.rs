// Media format definitions

use crate::formats::media_format::{MediaSetting, IntegerSetting};
use crate::formats::{
    AudioFormat, ImageFormat, MediaFormat, VideoFormat, 
};

use super::audio_codecs::*;
use super::video_codecs::*;

pub const MP4: MediaFormat = MediaFormat::Video(VideoFormat {
    display_name: "MP4",
    extension: "mp4",
    video_codecs: &[H264, H265],
    audio_codecs: &[AAC, MP3],
    settings: &[],
});

pub const MP3_FORMAT: MediaFormat = MediaFormat::Audio(AudioFormat {
    display_name: "MP3",
    extension: "mp3",
    codecs: &[MP3],
    settings: &[],
});

pub const JPEG: MediaFormat = MediaFormat::Image(ImageFormat {
    display_name: "JPEG",
    extension: "jpg",
    settings: &[
        MediaSetting::Integer(IntegerSetting {
            name: "Quality (lower is better)",
            ffmpeg_argument: "q:v",
            description: Some("Sets the JPEG quality scale from 2 (highest quality) to 31 (lowest quality). A value between 2 and 5 is ideal for sharp images."),
            min: 2,
            max: 31,
            default: 3,
        })],
});

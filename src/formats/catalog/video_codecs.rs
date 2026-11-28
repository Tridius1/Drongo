// Video codec definitions

use crate::formats::*;

// -----------------------------------------------------------------------------
// Codecs
// -----------------------------------------------------------------------------

pub const H264: Codec = Codec::Video(VideoCodec {
    display_name: "H.264",
    encoders: H264_ENCODERS,
});

pub const H265: Codec = Codec::Video(VideoCodec {
    display_name: "H.265",
    encoders: H265_ENCODERS,
});

pub const VP9: Codec = Codec::Video(VideoCodec {
    display_name: "VP9",
    encoders: VP9_ENCODERS,
});

// -----------------------------------------------------------------------------
// Encoder definitions
// -----------------------------------------------------------------------------

const H264_ENCODERS: &[Encoder] = &[
    Encoder {
        hardware: Hardware::CPU,
        ffmpeg_argument: "libx264",
        settings: LIBX264_SETTINGS,
    },
    Encoder {
        hardware: Hardware::NVIDIA,
        ffmpeg_argument: "h264_nvenc",
        settings: H264_NVENC_SETTINGS,
    },
    Encoder {
        hardware: Hardware::AMD,
        ffmpeg_argument: "h264_amf",
        settings: H264_AMF_SETTINGS,
    },
];

const H265_ENCODERS: &[Encoder] = &[
    Encoder {
        hardware: Hardware::CPU,
        ffmpeg_argument: "libx265",
        settings: LIBX265_SETTINGS,
    },
    Encoder {
        hardware: Hardware::NVIDIA,
        ffmpeg_argument: "hevc_nvenc",
        settings: H265_NVENC_SETTINGS,
    },
    Encoder {
        hardware: Hardware::AMD,
        ffmpeg_argument: "hevc_amf",
        settings: H265_AMF_SETTINGS,
    },
];

const VP9_ENCODERS: &[Encoder] = &[
    Encoder {
        hardware: Hardware::CPU,
        ffmpeg_argument: "libvpx-vp9",
        settings: LIBVPX_VP9_SETTINGS,
    },
];

// -----------------------------------------------------------------------------
// Shared settings
// -----------------------------------------------------------------------------

const X264_PRESETS: &[SettingChoice] = &[
    SettingChoice { display_name: "Ultrafast", value: "ultrafast" },
    SettingChoice { display_name: "Superfast", value: "superfast" },
    SettingChoice { display_name: "Very Fast", value: "veryfast" },
    SettingChoice { display_name: "Faster", value: "faster" },
    SettingChoice { display_name: "Fast", value: "fast" },
    SettingChoice { display_name: "Medium", value: "medium" },
    SettingChoice { display_name: "Slow", value: "slow" },
    SettingChoice { display_name: "Slower", value: "slower" },
    SettingChoice { display_name: "Very Slow", value: "veryslow" },
];

const NVENC_PRESETS: &[SettingChoice] = &[
    SettingChoice { display_name: "P1 (Fastest)", value: "p1" },
    SettingChoice { display_name: "P2", value: "p2" },
    SettingChoice { display_name: "P3", value: "p3" },
    SettingChoice { display_name: "P4", value: "p4" },
    SettingChoice { display_name: "P5", value: "p5" },
    SettingChoice { display_name: "P6", value: "p6" },
    SettingChoice { display_name: "P7 (Slowest)", value: "p7" },
];

const AMF_QUALITIES: &[SettingChoice] = &[
    SettingChoice { display_name: "Speed", value: "speed" },
    SettingChoice { display_name: "Balanced", value: "balanced" },
    SettingChoice { display_name: "Quality", value: "quality" },
];

// -----------------------------------------------------------------------------
// Software encoder settings
// -----------------------------------------------------------------------------

const LIBX264_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Integer(IntegerSetting {
        name: "Quality",
        ffmpeg_argument: "crf",
        description: Some(
            "Constant Rate Factor. Lower values produce higher quality and larger files. \
             Values around 17–18 are visually near-lossless; increasing the value by 6 \
             roughly halves the bitrate."
        ),
        min: 0,
        max: 51,
        default: 23,
    }),
    MediaSetting::Choice(ChoiceSetting {
        name: "Encoding Speed",
        ffmpeg_argument: "preset",
        description: Some(
            "Trades encoding speed for compression efficiency. Slower presets generally \
             produce smaller files at the same quality."
        ),
        choices: X264_PRESETS,
        default: 5,
    }),
];

const LIBX265_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Integer(IntegerSetting {
        name: "Quality",
        ffmpeg_argument: "crf",
        description: Some(
            "Constant Rate Factor. Lower values produce higher quality and larger files. \
             A default around 28 is a reasonable starting point for H.265."
        ),
        min: 0,
        max: 51,
        default: 28,
    }),
    MediaSetting::Choice(ChoiceSetting {
        name: "Encoding Speed",
        ffmpeg_argument: "preset",
        description: Some(
            "Trades encoding speed for compression efficiency. Slower presets generally \
             produce smaller files at the same quality."
        ),
        choices: X264_PRESETS,
        default: 5,
    }),
];

const LIBVPX_VP9_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Integer(IntegerSetting {
        name: "Quality",
        ffmpeg_argument: "crf",
        description: Some(
            "Constant Rate Factor. Lower values produce higher quality and larger files. \
             VP9 uses a quality range of 0–63."
        ),
        min: 0,
        max: 63,
        default: 31,
    }),
    MediaSetting::Integer(IntegerSetting {
        name: "Bitrate",
        ffmpeg_argument: "b:v",
        description: Some(
            "Set to 0 to enable constant-quality encoding rather than targeting a specific bitrate."
        ),
        min: 0,
        max: 0,
        default: 0,
    }),
];

// -----------------------------------------------------------------------------
// NVIDIA NVENC settings
// -----------------------------------------------------------------------------

const H264_NVENC_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Integer(IntegerSetting {
        name: "Quality",
        ffmpeg_argument: "cq",
        description: Some(
            "Constant quality target for variable bitrate encoding. Lower values produce \
             higher quality and larger files."
        ),
        min: 0,
        max: 51,
        default: 23,
    }),
    MediaSetting::Choice(ChoiceSetting {
        name: "Encoding Speed",
        ffmpeg_argument: "preset",
        description: Some(
            "Controls the NVENC encoding preset. Higher preset numbers generally favor \
             quality over encoding speed."
        ),
        choices: NVENC_PRESETS,
        default: 4,
    }),
];

const H265_NVENC_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Integer(IntegerSetting {
        name: "Quality",
        ffmpeg_argument: "cq",
        description: Some(
            "Constant quality target for variable bitrate encoding. Lower values produce \
             higher quality and larger files."
        ),
        min: 0,
        max: 51,
        default: 28,
    }),
    MediaSetting::Choice(ChoiceSetting {
        name: "Encoding Speed",
        ffmpeg_argument: "preset",
        description: Some(
            "Controls the NVENC encoding preset. Higher preset numbers generally favor \
             quality over encoding speed."
        ),
        choices: NVENC_PRESETS,
        default: 4,
    }),
];

// -----------------------------------------------------------------------------
// AMD AMF settings
// -----------------------------------------------------------------------------

const H264_AMF_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Choice(ChoiceSetting {
        name: "Encoding Speed",
        ffmpeg_argument: "quality",
        description: Some(
            "Controls the tradeoff between encoding speed and compression quality."
        ),
        choices: AMF_QUALITIES,
        default: 1,
    }),
];

const H265_AMF_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Choice(ChoiceSetting {
        name: "Encoding Speed",
        ffmpeg_argument: "quality",
        description: Some(
            "Controls the tradeoff between encoding speed and compression quality."
        ),
        choices: AMF_QUALITIES,
        default: 1,
    }),
];
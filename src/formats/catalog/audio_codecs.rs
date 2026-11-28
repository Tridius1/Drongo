// Audio codec definitions

use crate::formats::*;

// -----------------------------------------------------------------------------
// Codecs
// -----------------------------------------------------------------------------

pub const AAC: Codec = Codec::Audio(AudioCodec {
    display_name: "AAC",
    encoder: &AAC_ENCODER,
});

pub const MP3: Codec = Codec::Audio(AudioCodec {
    display_name: "MP3",
    encoder: &MP3_ENCODER,
});

pub const FLAC: Codec = Codec::Audio(AudioCodec {
    display_name: "FLAC",
    encoder: &FLAC_ENCODER,
});

// -----------------------------------------------------------------------------
// Encoders
// -----------------------------------------------------------------------------

const AAC_ENCODER: Encoder = Encoder {
    hardware: Hardware::CPU,
    ffmpeg_argument: "aac",
    settings: AAC_SETTINGS,
};

const MP3_ENCODER: Encoder = Encoder {
    hardware: Hardware::CPU,
    ffmpeg_argument: "libmp3lame",
    settings: MP3_SETTINGS,
};

const FLAC_ENCODER: Encoder = Encoder {
    hardware: Hardware::CPU,
    ffmpeg_argument: "flac",
    settings: FLAC_SETTINGS,
};

// -----------------------------------------------------------------------------
// Shared settings
// -----------------------------------------------------------------------------

const AUDIO_BITRATES: &[SettingChoice] = &[
    SettingChoice { display_name: "96 kbps", value: "96k" },
    SettingChoice { display_name: "128 kbps", value: "128k" },
    SettingChoice { display_name: "160 kbps", value: "160k" },
    SettingChoice { display_name: "192 kbps", value: "192k" },
    SettingChoice { display_name: "224 kbps", value: "224k" },
    SettingChoice { display_name: "256 kbps", value: "256k" },
    SettingChoice { display_name: "320 kbps", value: "320k" },
];

// -----------------------------------------------------------------------------
// AAC settings
// -----------------------------------------------------------------------------

const AAC_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Choice(ChoiceSetting {
        name: "Bitrate",
        ffmpeg_argument: "b:a",
        description: Some("Target audio bitrate. Higher bitrates generally provide better quality."),
        choices: AUDIO_BITRATES,
        default: 3,
    }),
];

// -----------------------------------------------------------------------------
// MP3 settings
// -----------------------------------------------------------------------------

const MP3_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Choice(ChoiceSetting {
        name: "Bitrate",
        ffmpeg_argument: "b:a",
        description: Some("Target audio bitrate. Higher bitrates generally provide better quality."),
        choices: AUDIO_BITRATES,
        default: 3,
    }),
];

// -----------------------------------------------------------------------------
// FLAC settings
// -----------------------------------------------------------------------------

const FLAC_SETTINGS: &[MediaSetting] = &[
    MediaSetting::Integer(IntegerSetting {
        name: "Compression Level",
        ffmpeg_argument: "compression_level",
        description: Some(
            "Controls encoding speed versus compression. Higher levels produce smaller files \
             but take longer to encode. Does not affect audio quality."
        ),
        min: 0,
        max: 12,
        default: 5,
    }),
];

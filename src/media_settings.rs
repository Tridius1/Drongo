
use crate::formats::{
    AudioCodec,
    AudioFormat,
    Codec,
    Encoder,
    Hardware,
    ImageFormat,
    MediaFormat,
    MediaSetting,
    VideoCodec,
    VideoFormat,
};

use std::collections::HashMap;


// ============================================================
// Configuration manager
// ============================================================

pub struct ConfigManager {
    pub selection: OutputSelection,
    selected_settings: HashMap<&'static str, SettingValue>,
}

pub enum OutputSelection {
    Image(ImageSelection),
    Audio(AudioSelection),
    Video(VideoSelection),
}

pub struct ImageSelection {
    pub format: ImageFormat,
}

pub struct AudioSelection {
    pub format: AudioFormat,
    pub codec: AudioCodec,
    pub encoder: &'static Encoder,
}

pub struct VideoSelection {
    pub format: VideoFormat,
    pub video_codec: VideoCodec,
    pub video_encoder: &'static Encoder,
    pub audio_codec: AudioCodec,
    pub audio_encoder: &'static Encoder,
}


// ============================================================
// Selected setting values
// ============================================================

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Choice(&'static str),
}

pub struct SettingDefinition {
    pub setting: &'static MediaSetting,
    pub value: SettingValue,
}


// ============================================================
// Initialization
// ============================================================

impl ConfigManager {
    pub fn new(format: MediaFormat) -> Self {
        let selection = match format {
            MediaFormat::Image(format) => {
                OutputSelection::Image(ImageSelection { format })
            }

            MediaFormat::Audio(format) => {
                let codec = match format.codecs.first() {
                    Some(Codec::Audio(codec)) => *codec,
                    _ => panic!("Audio format has no valid audio codec"),
                };

                let encoder = codec.encoder(None)
                    .expect("Audio codec has no encoder");

                OutputSelection::Audio(AudioSelection {
                    format,
                    codec,
                    encoder,
                })
            }

            MediaFormat::Video(format) => {
                let video_codec = match format.video_codecs.first() {
                    Some(Codec::Video(codec)) => *codec,
                    _ => panic!("Video format has no valid video codec"),
                };

                let audio_codec = match format.audio_codecs.first() {
                    Some(Codec::Audio(codec)) => *codec,
                    _ => panic!("Video format has no valid audio codec"),
                };

                let video_encoder = video_codec
                    .encoder(Some(Hardware::CPU))
                    .expect("Video codec has no CPU encoder");

                let audio_encoder = audio_codec
                    .encoder(None)
                    .expect("Audio codec has no encoder");

                OutputSelection::Video(VideoSelection {
                    format,
                    video_codec,
                    video_encoder,
                    audio_codec,
                    audio_encoder,
                })
            }
        };

        let mut manager = Self {
            selection,
            selected_settings: HashMap::new(),
        };

        manager.reconcile_settings();
        manager
    }
}


// ============================================================
// Available setting definitions
// ============================================================

impl ConfigManager {
    pub fn available_settings(&self) -> Vec<SettingDefinition> {
        let mut definitions = Vec::new();

        let mut add_settings = |settings: &'static [MediaSetting]| {
            for setting in settings {
                let id = setting.id();

                let value = self.selected_settings
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| setting.default_value());

                definitions.push(SettingDefinition {
                    setting,
                    value,
                });
            }
        };

        match &self.selection {
            OutputSelection::Image(selection) => {
                add_settings(selection.format.settings);
            }

            OutputSelection::Audio(selection) => {
                add_settings(selection.format.settings);
                add_settings(selection.encoder.settings);
            }

            OutputSelection::Video(selection) => {
                add_settings(selection.format.settings);
                add_settings(selection.video_encoder.settings);
                add_settings(selection.audio_encoder.settings);
            }
        }

        definitions
    }

    fn reconcile_settings(&mut self) {
        let definitions = self.available_setting_definitions();

        // Remove values that no longer have an applicable definition.
        self.selected_settings.retain(|id, _| {
            definitions.iter().any(|setting| setting.id() == *id)
        });

        // Initialize defaults for newly applicable settings.
        for setting in definitions {
            self.selected_settings
                .entry(setting.id())
                .or_insert_with(|| setting.default_value());
        }
    }

    fn available_setting_definitions(&self) -> Vec<&'static MediaSetting> {
        let mut definitions = Vec::new();

        match &self.selection {
            OutputSelection::Image(selection) => {
                definitions.extend_from_slice(selection.format.settings);
            }

            OutputSelection::Audio(selection) => {
                definitions.extend_from_slice(selection.format.settings);
                definitions.extend_from_slice(selection.encoder.settings);
            }

            OutputSelection::Video(selection) => {
                definitions.extend_from_slice(selection.format.settings);
                definitions.extend_from_slice(selection.video_encoder.settings);
                definitions.extend_from_slice(selection.audio_encoder.settings);
            }
        }

        definitions
    }
}


// ============================================================
// Updating selections
// ============================================================

impl ConfigManager {
    pub fn set_video_codec(&mut self, codec: VideoCodec) {
        let OutputSelection::Video(selection) = &mut self.selection else {
            return;
        };

        let Some(encoder) = codec.encoder(Some(
            selection.video_encoder.hardware
        )) else {
            return;
        };

        selection.video_codec = codec;
        selection.video_encoder = encoder;

        self.reconcile_settings();
    }

    pub fn set_audio_codec(&mut self, codec: AudioCodec) {
        match &mut self.selection {
            OutputSelection::Audio(selection) => {
                selection.codec = codec;
                selection.encoder = codec.encoder(None)
                    .expect("Audio codec has no encoder");
            }

            OutputSelection::Video(selection) => {
                selection.audio_codec = codec;
                selection.audio_encoder = codec.encoder(None)
                    .expect("Audio codec has no encoder");
            }

            _ => return,
        }

        self.reconcile_settings();
    }

    pub fn set_video_hardware(&mut self, hardware: Hardware) {
        let OutputSelection::Video(selection) = &mut self.selection else {
            return;
        };

        let Some(encoder) = selection.video_codec.encoder(Some(hardware)) else {
            return;
        };

        selection.video_encoder = encoder;
        self.reconcile_settings();
    }
}


// ============================================================
// Updating setting values
// ============================================================

impl ConfigManager {
    pub fn set_setting(
        &mut self,
        id: &'static str,
        value: SettingValue,
    ) -> Result<(), String> {
        let definitions = self.available_setting_definitions();

        let Some(definition) = definitions.iter()
            .find(|setting| setting.id() == id)
        else {
            return Err(format!("Unknown setting: {id}"));
        };

        if !definition.validate_value(&value) {
            return Err(format!("Invalid value for setting: {id}"));
        }

        self.selected_settings.insert(id, value);

        Ok(())
    }

    pub fn get_setting(&self, id: &str) -> Option<&SettingValue> {
        self.selected_settings.get(id)
    }
}

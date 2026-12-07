#![forbid(unsafe_code)]
//! Craft multi-track audio mixer and gain/pan engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SoundError {
    #[error("sample rate must be >= 8000 Hz")]
    InvalidSampleRate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioTrack {
    pub name: String,
    pub gain_db: f32,
    pub pan: f32,
    pub muted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mixer {
    pub sample_rate: u32,
    pub tracks: Vec<AudioTrack>,
}

impl Mixer {
    pub fn new(sample_rate: u32) -> Result<Self, SoundError> {
        if sample_rate < 8000 {
            return Err(SoundError::InvalidSampleRate);
        }
        Ok(Self {
            sample_rate,
            tracks: Vec::new(),
        })
    }

    pub fn add_track(&mut self, name: impl Into<String>, gain_db: f32, pan: f32) {
        self.tracks.push(AudioTrack {
            name: name.into(),
            gain_db: gain_db.clamp(-60.0, 12.0),
            pan: pan.clamp(-1.0, 1.0),
            muted: false,
        });
    }

    pub fn active_track_count(&self) -> usize {
        self.tracks.iter().filter(|t| !t.muted).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mixer_tracks_and_clamping_aaa() {
        // Arrange
        let mut m = Mixer::new(48000).unwrap();

        // Act
        m.add_track("Vocals", -3.0, -2.0);
        m.tracks[0].muted = true;
        m.add_track("Synth", 0.0, 0.5);

        // Assert
        assert_eq!(m.tracks[0].pan, -1.0);
        assert_eq!(m.active_track_count(), 1);
    }

    #[test]
    fn test_low_sample_rate_fails_fast_aaa() {
        // Arrange & Act
        let res = Mixer::new(4000);

        // Assert
        assert_eq!(res.err(), Some(SoundError::InvalidSampleRate));
    }
}

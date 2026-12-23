//! Audio/video capture formats used by Sega Genesis and arcade emulators.
//!
//! VGM and VGZ are binary formats capturing PCM audio and video frames from games.
//! This module documents the formats and their metadata structure.

/// A video game audio/video capture format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Standard VGM format (Video Game Music).
    Vgm,
    /// Variant VGZ format (Video Game Zone), used by some emulators.
    Vgz,
}

impl Format {
    /// Human-readable description of the format.
    pub fn description(self) -> &'static str {
        match self {
            Format::Vgm => "VGM (Video Game Music) - audio/video capture format",
            Format::Vgz => "VGZ (Video Game Zone) - variant VGM format",
        }
    }

    /// Returns true if the format is VGM.
    pub fn is_vgm(self) -> bool {
        matches!(self, Format::Vgm)
    }

    /// Returns true if the format is VGZ.
    pub fn is_vgz(self) -> bool {
        matches!(self, Format::Vgz)
    }
}

/// All known VGM/VGZ formats.
pub const KNOWN_FORMATS: [Format; 2] = [Format::Vgm, Format::Vgz];

/// Count of known formats (kept for tests).
pub fn format_count() -> usize {
    KNOWN_FORMATS.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_list() {
        assert!(KNOWN_FORMATS.contains(&Format::Vgm));
        assert!(KNOWN_FORMATS.contains(&Format::Vgz));
        assert_eq!(format_count(), 2);
    }

    #[test]
    fn format_names() {
        assert_eq!(
            Format::Vgm.description(),
            "VGM (Video Game Music) - audio/video capture format"
        );
        assert_eq!(
            Format::Vgz.description(),
            "VGZ (Video Game Zone) - variant VGM format"
        );
    }
}

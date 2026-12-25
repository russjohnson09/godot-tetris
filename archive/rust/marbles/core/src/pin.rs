//! Pin obstacle: position and size.

/// Pin size setting (affects pin radius).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinSize {
    /// X-Small pins (smallest).
    XSmall,
    /// Medium pins.
    Medium,
    /// Big pins (default, 48px wide in original at 1024x768).
    Big,
}

impl PinSize {
    /// Pin radius for this size (scaled relative to a 1024x768 screen).
    pub fn radius(&self) -> f32 {
        match self {
            PinSize::XSmall => 8.0,
            PinSize::Medium => 16.0,
            PinSize::Big => 24.0,
        }
    }
}

/// A pin obstacle that marbles bounce off.
#[derive(Clone, Debug)]
pub struct Pin {
    /// Centre position (x, y).
    pub pos: (f32, f32),
    /// Radius of the pin.
    pub radius: f32,
}

impl Pin {
    /// Create a new pin at the given position with the given radius.
    pub fn new(pos: (f32, f32), radius: f32) -> Pin {
        Pin { pos, radius }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_sizes_ordered() {
        assert!(PinSize::XSmall.radius() < PinSize::Medium.radius());
        assert!(PinSize::Medium.radius() < PinSize::Big.radius());
    }
}

use crate::{AdmissionCode, Diagnostic};

/// Exact scenario-local tick offset.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Tick(i64);

impl Tick {
    #[must_use]
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    pub fn checked_add(self, duration: Duration) -> Result<Self, Diagnostic> {
        self.checked_add_ticks(duration.get())
    }

    pub fn checked_add_ticks(self, ticks: u64) -> Result<Self, Diagnostic> {
        let delta = i64::try_from(ticks).map_err(|_| Diagnostic::numeric_overflow())?;
        self.0
            .checked_add(delta)
            .map(Self)
            .ok_or_else(Diagnostic::numeric_overflow)
    }

    pub fn checked_sub(self, duration: Duration) -> Result<Self, Diagnostic> {
        let delta = i64::try_from(duration.get()).map_err(|_| Diagnostic::numeric_overflow())?;
        self.0
            .checked_sub(delta)
            .map(Self)
            .ok_or_else(Diagnostic::numeric_overflow)
    }

    pub fn checked_difference(self, other: Self) -> Result<i64, Diagnostic> {
        self.0
            .checked_sub(other.0)
            .ok_or_else(Diagnostic::numeric_overflow)
    }
}

/// Positive duration for an occupying operation.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Duration(u64);

impl Duration {
    pub fn new(value: u64) -> Result<Self, Diagnostic> {
        if value == 0 {
            return Err(Diagnostic::leaf(AdmissionCode::ZeroDuration));
        }
        Ok(Self(value))
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Positive exact integer scale.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Scale(u64);

impl Scale {
    pub fn new(value: u64) -> Result<Self, Diagnostic> {
        if value == 0 {
            return Err(Diagnostic::leaf(AdmissionCode::ZeroScale));
        }
        Ok(Self(value))
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Nonnegative hard quantity with an explicit unit and scale.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ExactQuantity {
    value: u64,
    unit: crate::ValidatedText,
    scale: Scale,
}

impl ExactQuantity {
    #[must_use]
    pub const fn value(&self) -> u64 {
        self.value
    }

    #[must_use]
    pub fn unit(&self) -> &str {
        self.unit.as_str()
    }

    #[must_use]
    pub const fn scale(&self) -> Scale {
        self.scale
    }

    pub fn new(
        value: u64,
        unit: impl TryInto<crate::ValidatedText, Error = Diagnostic>,
        scale: Scale,
    ) -> Result<Self, Diagnostic> {
        Ok(Self {
            value,
            unit: unit.try_into()?,
            scale,
        })
    }

    #[must_use]
    pub fn same_dimension(&self, other: &Self) -> bool {
        self.unit == other.unit && self.scale == other.scale
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self, Diagnostic> {
        self.require_same_dimension(other)?;
        let value = self
            .value
            .checked_add(other.value)
            .ok_or_else(Diagnostic::numeric_overflow)?;
        Ok(Self {
            value,
            unit: self.unit.clone(),
            scale: self.scale,
        })
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self, Diagnostic> {
        self.require_same_dimension(other)?;
        let value = self
            .value
            .checked_sub(other.value)
            .ok_or_else(Diagnostic::numeric_overflow)?;
        Ok(Self {
            value,
            unit: self.unit.clone(),
            scale: self.scale,
        })
    }

    #[must_use]
    pub fn scaled_value(&self) -> u128 {
        u128::from(self.value) * u128::from(self.scale.get())
    }

    fn require_same_dimension(&self, other: &Self) -> Result<(), Diagnostic> {
        if self.same_dimension(other) {
            Ok(())
        } else {
            Err(Diagnostic::leaf(AdmissionCode::QuantityDimensionMismatch))
        }
    }
}

/// Half-open interval `[start, end)` with checked end construction.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct HalfOpenInterval {
    start: Tick,
    end: Tick,
}

impl HalfOpenInterval {
    pub fn new(start: Tick, end: Tick) -> Result<Self, Diagnostic> {
        if start >= end {
            return Err(Diagnostic::leaf(AdmissionCode::EmptyInterval));
        }
        Ok(Self { start, end })
    }

    pub fn from_duration(start: Tick, duration: Duration) -> Result<Self, Diagnostic> {
        Self::new(start, start.checked_add(duration)?)
    }

    #[must_use]
    pub const fn start(self) -> Tick {
        self.start
    }

    #[must_use]
    pub const fn end(self) -> Tick {
        self.end
    }

    #[must_use]
    pub fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    #[must_use]
    pub fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

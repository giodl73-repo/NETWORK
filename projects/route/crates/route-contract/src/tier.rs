//! Shared route tier and stop classification policy.

pub const T1_SCORE_THRESHOLD: f64 = 70.0;
pub const T2_SCORE_THRESHOLD: f64 = 50.0;
pub const T3_SCORE_THRESHOLD: f64 = 30.0;

pub const T1_BACKBONE_ROUTES: &[&str] = &["I5", "I10", "I35", "I40", "I75", "I80", "I90", "I95"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RouteTier {
    T1,
    T2,
    T3,
    T4,
}

impl RouteTier {
    pub fn from_score(score: f64) -> Self {
        if score >= T1_SCORE_THRESHOLD {
            Self::T1
        } else if score >= T2_SCORE_THRESHOLD {
            Self::T2
        } else if score >= T3_SCORE_THRESHOLD {
            Self::T3
        } else {
            Self::T4
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::T1 => "T1",
            Self::T2 => "T2",
            Self::T3 => "T3",
            Self::T4 => "T4",
        }
    }

    pub fn is_backbone(self) -> bool {
        self == Self::T1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StopServiceClass {
    S1,
    S2,
    S3,
    S4,
    S5,
}

impl StopServiceClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::S1 => "S1",
            Self::S2 => "S2",
            Self::S3 => "S3",
            Self::S4 => "S4",
            Self::S5 => "S5",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim_end_matches('?').to_ascii_uppercase().as_str() {
            "S1" => Some(Self::S1),
            "S2" => Some(Self::S2),
            "S3" => Some(Self::S3),
            "S4" => Some(Self::S4),
            "S5" => Some(Self::S5),
            _ => None,
        }
    }

    pub fn is_transfer_grade(self) -> bool {
        matches!(self, Self::S1 | Self::S2 | Self::S3)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StopNodeClass {
    NationalTransferHub,
    NationalTerminal,
    TransferHub,
    ServiceStop,
}

impl StopNodeClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NationalTransferHub => "national_transfer_hub",
            Self::NationalTerminal => "national_terminal",
            Self::TransferHub => "transfer_hub",
            Self::ServiceStop => "service_stop",
        }
    }

    pub fn is_system_contact(self) -> bool {
        !matches!(self, Self::ServiceStop)
    }

    pub fn qualifies_for_route_endpoint(self, tier: RouteTier) -> bool {
        match tier {
            RouteTier::T1 => self.is_system_contact(),
            RouteTier::T2 => self.is_system_contact(),
            RouteTier::T3 => true,
            RouteTier::T4 => true,
        }
    }

    pub fn qualifies_for_route_contact(self, tier: RouteTier) -> bool {
        match tier {
            RouteTier::T1 => true,
            RouteTier::T2 => self.is_system_contact(),
            RouteTier::T3 => true,
            RouteTier::T4 => true,
        }
    }
}

pub fn minimum_system_contacts_for_tier(tier: RouteTier) -> usize {
    match tier {
        RouteTier::T1 => 2,
        RouteTier::T2 => 2,
        RouteTier::T3 => 1,
        RouteTier::T4 => 0,
    }
}

pub fn endpoint_rule_label(tier: RouteTier) -> &'static str {
    match tier {
        RouteTier::T1 => "T1 endpoints must be terminals or transfer hubs",
        RouteTier::T2 => "T2 routes must touch at least two system-contact stops",
        RouteTier::T3 => "T3 routes must connect into local T1/T2 context",
        RouteTier::T4 => "T4 routes are local access/spur candidates",
    }
}

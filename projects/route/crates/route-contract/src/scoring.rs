//! Scored dimensions and confidence records shared by ROUTE consumers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    A1ThroughputGap,
    A2FreightIntensity,
    A3SpeedReliability,
    A4InternationalTrade,
    A5SafetyRecord,
    B1Redundancy,
    B2NetworkCentrality,
    B3PortBorderAccess,
    B4MilitaryStrategic,
    C1PopulationReach,
    C2RuralConnectivity,
    C3EconomicOpportunity,
    C4AgriculturalExport,
    D1ClimateResilience,
    D2MultimodalIntegration,
    D3InfrastructureVintage,
}

impl Dimension {
    pub const ALL: [Dimension; 16] = [
        Dimension::A1ThroughputGap,
        Dimension::A2FreightIntensity,
        Dimension::A3SpeedReliability,
        Dimension::A4InternationalTrade,
        Dimension::A5SafetyRecord,
        Dimension::B1Redundancy,
        Dimension::B2NetworkCentrality,
        Dimension::B3PortBorderAccess,
        Dimension::B4MilitaryStrategic,
        Dimension::C1PopulationReach,
        Dimension::C2RuralConnectivity,
        Dimension::C3EconomicOpportunity,
        Dimension::C4AgriculturalExport,
        Dimension::D1ClimateResilience,
        Dimension::D2MultimodalIntegration,
        Dimension::D3InfrastructureVintage,
    ];

    pub fn code(&self) -> &'static str {
        match self {
            Dimension::A1ThroughputGap => "A1",
            Dimension::A2FreightIntensity => "A2",
            Dimension::A3SpeedReliability => "A3",
            Dimension::A4InternationalTrade => "A4",
            Dimension::A5SafetyRecord => "A5",
            Dimension::B1Redundancy => "B1",
            Dimension::B2NetworkCentrality => "B2",
            Dimension::B3PortBorderAccess => "B3",
            Dimension::B4MilitaryStrategic => "B4",
            Dimension::C1PopulationReach => "C1",
            Dimension::C2RuralConnectivity => "C2",
            Dimension::C3EconomicOpportunity => "C3",
            Dimension::C4AgriculturalExport => "C4",
            Dimension::D1ClimateResilience => "D1",
            Dimension::D2MultimodalIntegration => "D2",
            Dimension::D3InfrastructureVintage => "D3",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Dimension::A1ThroughputGap => "Throughput Gap",
            Dimension::A2FreightIntensity => "Freight Intensity",
            Dimension::A3SpeedReliability => "Speed Reliability",
            Dimension::A4InternationalTrade => "International Trade Corridor",
            Dimension::A5SafetyRecord => "Safety Record",
            Dimension::B1Redundancy => "Redundancy",
            Dimension::B2NetworkCentrality => "Network Centrality",
            Dimension::B3PortBorderAccess => "Port/Border Access",
            Dimension::B4MilitaryStrategic => "Military/Strategic",
            Dimension::C1PopulationReach => "Population Reach",
            Dimension::C2RuralConnectivity => "Rural Connectivity",
            Dimension::C3EconomicOpportunity => "Economic Opportunity Access",
            Dimension::C4AgriculturalExport => "Agricultural Export Access",
            Dimension::D1ClimateResilience => "Climate Resilience",
            Dimension::D2MultimodalIntegration => "Multimodal Integration",
            Dimension::D3InfrastructureVintage => "Infrastructure Vintage",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScoredDimension {
    pub dim: Dimension,
    /// 0.0–10.0
    pub score: f64,
    /// One-sentence justification with data cited
    pub justification: String,
    pub sources: Vec<String>,
    /// 0.0–1.0 data confidence. This measures source/coverage quality, not score magnitude.
    pub confidence: f32,
    /// true → mark with † in corpus entry (estimated value used)
    pub estimated: bool,
}

impl ScoredDimension {
    pub fn quality_label(&self) -> &'static str {
        confidence_label(self.confidence)
    }
}

pub fn confidence_label(confidence: f32) -> &'static str {
    if confidence >= 0.85 {
        "High"
    } else if confidence >= 0.60 {
        "Medium"
    } else if confidence > 0.0 {
        "Low"
    } else {
        "Missing"
    }
}

#[derive(Debug, Clone)]
pub struct DimensionScores {
    pub a1: ScoredDimension,
    pub a2: ScoredDimension,
    pub a3: ScoredDimension,
    pub a4: ScoredDimension, // v1.2
    pub a5: ScoredDimension, // v1.4
    pub b1: ScoredDimension,
    pub b2: ScoredDimension,
    pub b3: ScoredDimension,
    pub b4: ScoredDimension, // v1.2
    pub c1: ScoredDimension,
    pub c2: ScoredDimension,
    pub c3: ScoredDimension,
    pub c4: ScoredDimension, // v1.2
    pub d1: ScoredDimension,
    pub d2: ScoredDimension,
    pub d3: ScoredDimension,
    /// Rubric version these scores were computed under
    pub rubric_version: String,
}

impl DimensionScores {
    pub fn dimensions(&self) -> [&ScoredDimension; 16] {
        [
            &self.a1, &self.a2, &self.a3, &self.a4, &self.a5, &self.b1, &self.b2, &self.b3,
            &self.b4, &self.c1, &self.c2, &self.c3, &self.c4, &self.d1, &self.d2, &self.d3,
        ]
    }

    pub fn band_a(&self) -> f64 {
        self.a1.score + self.a2.score + self.a3.score + self.a4.score + self.a5.score
    }
    pub fn band_b(&self) -> f64 {
        self.b1.score + self.b2.score + self.b3.score + self.b4.score
    }
    pub fn band_c(&self) -> f64 {
        self.c1.score + self.c2.score + self.c3.score + self.c4.score
    }
    pub fn band_d(&self) -> f64 {
        self.d1.score + self.d2.score + self.d3.score
    }
    pub fn total(&self) -> f64 {
        self.band_a() + self.band_b() + self.band_c() + self.band_d()
    }
    pub fn mean_confidence(&self) -> f32 {
        self.dimensions().iter().map(|d| d.confidence).sum::<f32>() / 16.0
    }
    pub fn score_weighted_confidence(&self) -> f32 {
        let total = self.total();
        if total <= f64::EPSILON {
            return self.mean_confidence();
        }
        (self
            .dimensions()
            .iter()
            .map(|d| d.score * d.confidence as f64)
            .sum::<f64>()
            / total) as f32
    }
    pub fn any_estimated(&self) -> bool {
        self.dimensions().iter().any(|d| d.estimated)
    }
}

#[derive(Debug, Clone)]
pub struct BundleScores {
    pub segment_bundle_id: String,
    pub bundle_role: String,
    pub member_count: usize,
    pub route_labels: Vec<String>,
    pub scores: DimensionScores,
}

impl BundleScores {
    pub fn total(&self) -> f64 {
        self.scores.total()
    }
}

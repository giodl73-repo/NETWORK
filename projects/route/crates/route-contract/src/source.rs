//! Source records shared by feed readers and network assembly.

use geo_types::LineString;
use serde::Deserialize;

/// A single HPMS summary record joined to an NHS route segment.
/// PCT_TRUCK is stored as proportion (0.0–1.0).
#[derive(Debug, Clone, Deserialize)]
pub struct HpmsRecord {
    #[serde(rename = "STATE")]
    pub state: String,
    #[serde(rename = "ROUTE_ID")]
    pub route_id: String,
    /// Annual Average Daily Traffic (vehicles/day)
    #[serde(rename = "AADT")]
    pub aadt: Option<u32>,
    /// Truck proportion 0.0–1.0 (aadt_combination / aadt)
    #[serde(rename = "PCT_TRUCK", deserialize_with = "deserialize_pct")]
    pub pct_truck: Option<f32>,
    /// Lane count (both directions combined)
    #[serde(rename = "LANE_COUNT")]
    pub lane_count: Option<u8>,
    /// International Roughness Index source value; HPMS cache values are commonly inches/mile.
    #[serde(rename = "IRI")]
    pub iri: Option<f32>,
    /// Posted speed limit (mph)
    #[serde(rename = "SPEED_LIMIT", default)]
    pub speed_limit: Option<u8>,
}

/// FHWA Freight Performance Measures — Travel Time reliability by route.
#[derive(Debug, Clone, Deserialize)]
pub struct HpmsFpmRecord {
    #[serde(rename = "ROUTE_ID")]
    pub route_id: String,
    /// Travel Time Index — mean travel time / free-flow travel time
    #[serde(rename = "TTI")]
    pub tti: Option<f32>,
    /// Planning Time Index — 95th-pct travel time / free-flow travel time
    #[serde(rename = "PTI")]
    pub pti: Option<f32>,
}

fn deserialize_pct<'de, D>(deserializer: D) -> Result<Option<f32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt: Option<f32> = Option::deserialize(deserializer)?;
    // Cached fetch output stores proportions (0.0-1.0). Some manually curated
    // HPMS files store percentages (0-100). Normalize both to proportions.
    Ok(opt.map(|v| if v > 1.0 { v / 100.0 } else { v }))
}

/// Road classification — drives corpus entry type and scoring interpretation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoadClass {
    /// Existing interstate — score as-is
    Interstate,
    /// US numbered highway — score as upgrade candidate
    UsHighway,
    /// State highway — score as upgrade candidate (lower priority)
    StateHighway,
    /// Other
    Other,
}

impl RoadClass {
    pub fn from_rttyp(rttyp: &str) -> Self {
        match rttyp {
            "I" => RoadClass::Interstate,
            "U" => RoadClass::UsHighway,
            "S" => RoadClass::StateHighway,
            _ => RoadClass::Other,
        }
    }

    pub fn corpus_type(&self) -> &'static str {
        match self {
            RoadClass::Interstate => "existing-corridor",
            RoadClass::UsHighway | RoadClass::StateHighway => "upgrade-candidate",
            RoadClass::Other => "upgrade-candidate",
        }
    }

    pub fn prefix(&self) -> &'static str {
        match self {
            RoadClass::Interstate => "I",
            RoadClass::UsHighway => "US",
            RoadClass::StateHighway => "SR",
            RoadClass::Other => "",
        }
    }
}

/// A single segment record from a road shapefile (FHWA NHS or TIGER Primary Roads).
#[derive(Debug, Clone)]
pub struct NhsSegment {
    /// Normalised route identifier, e.g. "I80", "US30", "SR97"
    pub route_id: String,
    /// Two-letter state code (empty for TIGER national file)
    pub state: String,
    /// Road classification
    pub road_class: RoadClass,
    /// Segment length in miles
    pub length_miles: f64,
    /// Geometry in EPSG:4269 (NAD83 geographic)
    pub geometry: LineString<f64>,
    // nhs_type kept for FHWA NHS format compatibility
    pub nhs_type: u8,
}

/// A US county with its internal point centroid and basic attributes.
#[derive(Debug, Clone)]
pub struct CountyCentroid {
    /// 2-letter state abbreviation
    pub state: String,
    /// 5-digit FIPS code (SS + CCC)
    pub geoid: String,
    /// County name
    pub name: String,
    /// Land area in square miles
    pub aland_sqmi: f64,
    /// Internal point latitude (Census-computed, guaranteed to be on land)
    pub lat: f64,
    /// Internal point longitude
    pub lon: f64,
    /// ACS population (joined separately; 0 if not yet joined)
    pub population: u64,
    /// ACS median household income (B19013_001E, joined separately; 0 if not joined)
    pub median_hhi: u64,
    /// USDA rural-urban continuum code (1–9; ≥4 = rural; 0 = not assigned)
    pub rucc: u8,
}

/// A bridge record from the FHWA National Bridge Inventory CSV.
/// Joined to corridor by coordinate proximity (R-tree, ≤0.002° with route-name check).
#[derive(Debug, Clone, Deserialize)]
pub struct NbiRecord {
    /// Latitude (decimal degrees, EPSG:4269)
    #[serde(rename = "LAT_016")]
    pub lat: f64,
    /// Longitude (decimal degrees, negative = West)
    #[serde(rename = "LONG_017")]
    pub lon: f64,
    /// Route carried on bridge (used for route-name similarity check)
    #[serde(rename = "FACILITY_CARRIED_007")]
    pub route_on_bridge: String,
    /// Sufficiency rating (0–100; <50 = poor, <25 = critical)
    #[serde(rename = "SUFFICIENCY_RATING")]
    pub sufficiency_rating: Option<f32>,
    /// Year built
    #[serde(rename = "YEAR_BUILT_027")]
    pub year_built: Option<u16>,
    /// Overall condition rating (N=Not applicable, G=Good, F=Fair, P=Poor, C=Critical)
    #[serde(rename = "BRIDGE_CONDITION")]
    pub condition: Option<String>,
}

impl NbiRecord {
    /// True if condition is rated Poor or Critical.
    pub fn is_poor(&self) -> bool {
        matches!(self.condition.as_deref(), Some("P") | Some("C"))
    }
}

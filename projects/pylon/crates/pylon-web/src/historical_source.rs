//! Historical document arithmetic; no operating grid or completion inference.
use serde::{Deserialize, Serialize};
use serde_json::json;
const FIXTURE: &str = include_str!("../../../data/bpa-historical-transfer.v1.json");
#[derive(Debug)]
pub enum SourceError {
    TooLarge,
    Json(serde_json::Error),
    Contract(&'static str),
}
impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => write!(f, "Source query exceeds 4 KiB"),
            Self::Json(e) => write!(f, "Invalid source JSON: {e}"),
            Self::Contract(e) => write!(f, "Historical source contract: {e}"),
        }
    }
}
impl std::error::Error for SourceError {}
#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum View {
    #[default]
    Summary,
    Before,
    Proposal,
    Change,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    view: Option<View>,
}
#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Label {
    ConfidenceLimited,
    Planned,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    schema: String,
    source_id: String,
    publisher: String,
    document_title: String,
    document_id: String,
    document_vintage: String,
    document_pages: u32,
    locator: String,
    original_pdf: String,
    pdf_sha256: String,
    pdf_bytes: u32,
    retrieved_at_utc: String,
    source_url: String,
    unit: String,
    direction: String,
    before_mw: u32,
    proposed_mw: u32,
    source_label: Label,
    proposal_label: Label,
    interpretation: String,
}
impl Source {
    fn validate(&self) -> Result<(), SourceError> {
        if self.schema != "pylon.bpa-historical-transfer.v1"
            || self.source_id != "SRC-BPA-PDCI-FONSI-2014"
            || self.document_id != "DOE/EA-1937"
            || self.document_vintage != "2014-08"
            || self.document_pages != 20
            || self.unit != "MW"
            || self.direction != "north-to-south"
            || self.before_mw != 3100
            || self.proposed_mw != 3220
            || self.source_label != Label::ConfidenceLimited
            || self.proposal_label != Label::Planned
        {
            return Err(SourceError::Contract(
                "identity, units, labels or transcription changed",
            ));
        }
        if self.pdf_sha256 != "a5cf652cb62c6745a7f743716d89069c0743146d2e9337ae85dcb539b7975e3c"
            || self.pdf_bytes != 520555
            || !self.source_url.starts_with("https://www.bpa.gov/")
            || self.locator.is_empty()
            || self.retrieved_at_utc.is_empty()
        {
            return Err(SourceError::Contract("original PDF custody is incomplete"));
        }
        Ok(())
    }
    fn rows(&self, view: View) -> Vec<serde_json::Value> {
        let before = json!({"id":"before","mw":self.before_mw,"label":self.source_label,"basis":"described pre-project capability in the historical document","source_id":self.source_id});
        let proposal = json!({"id":"proposal","mw":self.proposed_mw,"label":self.proposal_label,"basis":"proposed capability in the historical document; completion not verified","source_id":self.source_id});
        match view {
            View::Summary => vec![before, proposal],
            View::Before => vec![before],
            View::Proposal => vec![proposal],
            View::Change => vec![],
        }
    }
    fn comparison(&self, view: View) -> Option<serde_json::Value> {
        if !matches!(view, View::Summary | View::Change) {
            return None;
        }
        let difference = self.proposed_mw - self.before_mw;
        Some(
            json!({"proposed_increment_mw":difference,"percent_of_before":100. * f64::from(difference) / f64::from(self.before_mw),"denominator_mw":self.before_mw,"basis":"derived proposal arithmetic from one historical document; not a measured or completed gain"}),
        )
    }
}
pub fn evaluate(input: &str) -> Result<String, SourceError> {
    if input.len() > 4096 {
        return Err(SourceError::TooLarge);
    }
    let query: Query = serde_json::from_str(input).map_err(SourceError::Json)?;
    let source: Source = serde_json::from_str(FIXTURE).map_err(SourceError::Json)?;
    source.validate()?;
    let view = query.view.unwrap_or_default();
    let rows = source.rows(view);
    let comparison = source.comparison(view);
    serde_json::to_string(&json!({"schema":"pylon.historical-source-inspection.v1","query":{"view":view},"source":source,"rows":rows,"comparison":comparison,
        "scope":{"document_count":1,"historical_document_transcription_only":true,"measured_time_series":false,"old_reference_capture_reverified":false,"synthetic_grid_populated":false,"first_public_run_promoted":false,"last_modified_is_publication_date":false},
        "authority":{"power_flow_validated":false,"reliability_validated":false,"nerc_compliance":false,"current_operating_rating":false,"commissioned_upgrade":false,"cost_or_savings":false,"agency_endorsement":false},
        "unobserved":{"current_limit_mw":null,"actual_completed_increment_mw":null,"congestion_savings":null}})).map_err(SourceError::Json)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn historical_pair_and_denominator_survive_all_views() {
        for (view, count) in [
            ("summary", 2),
            ("before", 1),
            ("proposal", 1),
            ("change", 0),
        ] {
            let d: serde_json::Value =
                serde_json::from_str(&evaluate(&json!({"view":view}).to_string()).unwrap())
                    .unwrap();
            assert_eq!(d["rows"].as_array().unwrap().len(), count);
            assert_eq!(d["source"]["document_vintage"], "2014-08");
            assert_eq!(d["scope"]["document_count"], 1);
            assert!(
                d["authority"]
                    .as_object()
                    .unwrap()
                    .values()
                    .all(|v| v == false)
            );
            assert!(
                d["unobserved"]
                    .as_object()
                    .unwrap()
                    .values()
                    .all(serde_json::Value::is_null)
            );
            if view == "summary" || view == "change" {
                assert_eq!(d["comparison"]["proposed_increment_mw"], 120);
                assert_eq!(d["comparison"]["denominator_mw"], 3100);
            } else {
                assert!(d["comparison"].is_null());
            }
        }
        assert_eq!(
            crate::inspect_source_json("{}").unwrap(),
            evaluate("{}").unwrap()
        );
        assert_eq!(
            evaluate("{}").unwrap(),
            evaluate(r#"{"view":"summary"}"#).unwrap()
        );
    }
    #[test]
    fn unsupported_current_grid_and_large_queries_fail_closed() {
        for input in [
            r#"{"view":"current"}"#,
            r#"{"date":"2026"}"#,
            r#"{"view":"before","demand_mw":1}"#,
        ] {
            assert!(evaluate(input).is_err());
        }
        assert!(matches!(
            evaluate(&"x".repeat(4097)),
            Err(SourceError::TooLarge)
        ));
    }
    #[test]
    fn changed_units_labels_identity_and_bytes_are_rejected() {
        for field in ["unit", "source_id", "pdf_sha256", "document_vintage"] {
            let mut data: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
            data[field] = json!("changed");
            let s: Source = serde_json::from_value(data).unwrap();
            assert!(s.validate().is_err());
        }
        let mut s: Source = serde_json::from_str(FIXTURE).unwrap();
        s.proposal_label = Label::ConfidenceLimited;
        assert!(s.validate().is_err());
        let mut s: Source = serde_json::from_str(FIXTURE).unwrap();
        s.proposed_mw = 3099;
        assert!(s.validate().is_err());
    }
}

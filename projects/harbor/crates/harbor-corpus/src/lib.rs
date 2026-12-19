//! Compatibility imports for the HARBOR corpus record contract.

pub use harbor_contract::{
    corpus::{
        CorpusEntry, CorpusError, EvidenceLabel, Quantity, Scale, ValidationIssue,
        ValidationReport, ValidationSeverity,
    },
    DemandBasis,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_id_is_rejected() {
        let entry = CorpusEntry {
            id: None,
            scale: Some(Scale::National),
            element_type: Some("port".to_string()),
            ..CorpusEntry::default()
        };
        let report = entry.validate();
        assert_eq!(report.rejected().count(), 1);
        assert!(report
            .issues
            .iter()
            .any(|issue| issue.reason == "missing stable element id"));
    }

    #[test]
    fn uncited_quantity_without_label_is_held() {
        let entry = CorpusEntry {
            id: Some("port:long-beach".to_string()),
            scale: Some(Scale::National),
            quantities: vec![Quantity {
                value: 9_000_000.0,
                unit: "TEU".to_string(),
                label: None,
                source_id: None,
                demand_basis: Some(DemandBasis::PeakSeason),
            }],
            ..CorpusEntry::default()
        };
        let report = entry.validate();
        assert_eq!(report.held().count(), 1);
        assert!(report
            .issues
            .iter()
            .any(|issue| issue.reason.contains("lacks source id or evidence label")));
    }

    #[test]
    fn missing_scale_is_held() {
        let entry = CorpusEntry {
            id: Some("port:long-beach".to_string()),
            scale: None,
            ..CorpusEntry::default()
        };
        let report = entry.validate();
        assert_eq!(report.held().count(), 1);
        assert!(report
            .issues
            .iter()
            .any(|issue| issue.reason == "missing scale tag"));
    }

    #[test]
    fn label_and_scale_are_preserved_from_markdown_frontmatter_entry() {
        let entry = CorpusEntry::from_markdown(
            "---\nid: port:long-beach\ntype: port\nscale: national\nmarket: us-pacific\ntermini: [long-beach]\ntier: T1\nsla: gateway-critical\n---\n\nquantity: 9000000 | TEU | source-needed | - | peak-season\n",
        )
        .expect("fixture should parse");
        assert_eq!(entry.id.as_deref(), Some("port:long-beach"));
        assert_eq!(entry.scale, Some(Scale::National));
        assert_eq!(entry.market.as_deref(), Some("us-pacific"));
        assert_eq!(entry.quantities[0].label, Some(EvidenceLabel::SourceNeeded));
        assert_eq!(
            entry.quantities[0].demand_basis,
            Some(DemandBasis::PeakSeason)
        );
        assert_eq!(entry.validate().held().count(), 0);
    }

    #[test]
    fn score_rows_are_parsed_from_body() {
        let entry = CorpusEntry::from_markdown(
            "---\nid: port:houston\ntype: port\nscale: national\n---\n\nscore: DIM-01 | 2.0\nquantity: 45 | feet-channel-depth | implemented | usace | average\n",
        )
        .expect("fixture should parse");
        assert_eq!(entry.scores.get("DIM-01").copied(), Some(2.0));
        assert_eq!(entry.quantities[0].value, 45.0);
    }

    #[test]
    fn malformed_score_row_is_rejected() {
        let err = CorpusEntry::from_markdown(
            "---\nid: port:houston\nscale: national\n---\n\nscore: DIM-01 | not-a-number\n",
        )
        .expect_err("non-numeric score should fail");
        assert!(matches!(err, CorpusError::MalformedScore(_)));
    }
}

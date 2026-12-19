//! Compatibility imports for the DRAIN corpus record contract.

pub use drain_contract::{
    corpus::{CorpusEntry, CorpusError, DemandBasis, HoldReason, Quantity, Scale},
    EvidenceLabel,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_id_is_rejected() {
        let entry = CorpusEntry::default();
        let result = entry.validate();
        assert!(matches!(result, Err(CorpusError::MissingId)));
    }

    #[test]
    fn missing_scale_is_held() {
        let entry = CorpusEntry {
            id: "drain-001".to_string(),
            ..Default::default()
        };
        let reasons = entry.validate().unwrap();
        assert!(reasons.contains(&HoldReason::MissingScale));
    }

    #[test]
    fn uncited_quantity_is_held() {
        let entry = CorpusEntry {
            id: "drain-002".to_string(),
            scale: Some(Scale::Local),
            quantities: vec![Quantity {
                value: 12.5,
                unit: "ML/day".to_string(),
                label: EvidenceLabel::Estimated,
                source_id: None,
            }],
            ..Default::default()
        };
        let reasons = entry.validate().unwrap();
        assert!(reasons.contains(&HoldReason::UncitedQuantity("ML/day".to_string())));
    }

    #[test]
    fn evidence_label_unchanged_after_validate() {
        let entry = CorpusEntry {
            id: "drain-003".to_string(),
            scale: Some(Scale::National),
            quantities: vec![Quantity {
                value: 3.0,
                unit: "m3/s".to_string(),
                label: EvidenceLabel::Validated,
                source_id: Some("src-1".to_string()),
            }],
            ..Default::default()
        };
        let _ = entry.validate().unwrap();
        assert_eq!(entry.quantities[0].label, EvidenceLabel::Validated);
    }

    #[test]
    fn from_markdown_parses_frontmatter() {
        let input =
            "---\nid: drain-010\nkind: catchment\nscale: regional\nmarket: water\n---\nbody text\n";
        let entry = CorpusEntry::from_markdown(input).unwrap();
        assert_eq!(entry.id, "drain-010");
        assert_eq!(entry.scale, Some(Scale::Regional));
    }
}

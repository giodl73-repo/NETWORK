//! Compatibility imports for the SLATE corpus contract.

pub use slate_contract::corpus::{
    CorpusEntry, CorpusError, DemandBasis, EvidenceLabel, HoldReason, Quantity, Scale,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_id_rejected() {
        let entry = CorpusEntry::default();
        match entry.validate() {
            Err(CorpusError::MissingId) => {}
            other => panic!("expected MissingId, got {:?}", other),
        }
    }

    #[test]
    fn none_scale_held() {
        let entry = CorpusEntry {
            id: "e1".to_string(),
            ..Default::default()
        };
        let reasons = entry.validate().unwrap();
        assert!(reasons.contains(&HoldReason::MissingScale));
    }

    #[test]
    fn uncited_quantity_held() {
        let entry = CorpusEntry {
            id: "e1".to_string(),
            scale: Some(Scale::National),
            quantities: vec![Quantity {
                value: 10.0,
                unit: "beds".to_string(),
                label: EvidenceLabel::Estimated,
                source_id: None,
            }],
            ..Default::default()
        };
        let reasons = entry.validate().unwrap();
        assert!(reasons.contains(&HoldReason::UncitedQuantity("beds".to_string())));
    }

    #[test]
    fn evidence_label_unchanged_after_validate() {
        let entry = CorpusEntry {
            id: "e1".to_string(),
            scale: Some(Scale::National),
            quantities: vec![Quantity {
                value: 10.0,
                unit: "beds".to_string(),
                label: EvidenceLabel::Validated,
                source_id: None,
            }],
            ..Default::default()
        };
        let _ = entry.validate().unwrap();
        assert_eq!(entry.quantities[0].label, EvidenceLabel::Validated);
    }

    #[test]
    fn from_markdown_parses_frontmatter() {
        let input =
            "---\nid: e1\nkind: facility\nscale: national\njurisdiction: us\n---\nbody text\n";
        let entry = CorpusEntry::from_markdown(input).unwrap();
        assert_eq!(entry.id, "e1");
        assert_eq!(entry.scale, Some(Scale::National));
    }

    #[test]
    fn from_markdown_missing_id_rejected() {
        let input = "---\nkind: facility\nscale: national\n---\n";
        match CorpusEntry::from_markdown(input) {
            Err(CorpusError::MissingId) => {}
            other => panic!("expected MissingId, got {:?}", other),
        }
    }
}

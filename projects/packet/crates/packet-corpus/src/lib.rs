//! Compatibility imports for the PACKET corpus contract.

pub use packet_contract::corpus::{
    CorpusEntry, CorpusError, EvidenceLabel, HoldReason, LoadBasis, Quantity, Scale,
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
            id: "e1".to_string(),
            scale: None,
            ..Default::default()
        };
        let reasons = entry.validate().unwrap();
        assert!(reasons.contains(&HoldReason::MissingScale));
    }

    #[test]
    fn uncited_quantity_is_held() {
        let entry = CorpusEntry {
            id: "e1".to_string(),
            scale: Some(Scale::Regional),
            quantities: vec![Quantity {
                value: 12.5,
                unit: "kW".to_string(),
                label: EvidenceLabel::Estimated,
                source_id: None,
            }],
            ..Default::default()
        };
        let reasons = entry.validate().unwrap();
        assert!(reasons.contains(&HoldReason::UncitedQuantity("kW".to_string())));
    }

    #[test]
    fn validate_does_not_change_evidence_label() {
        let entry = CorpusEntry {
            id: "e1".to_string(),
            scale: Some(Scale::Local),
            quantities: vec![Quantity {
                value: 3.0,
                unit: "MW".to_string(),
                label: EvidenceLabel::Estimated,
                source_id: None,
            }],
            ..Default::default()
        };
        let _ = entry.validate().unwrap();
        assert_eq!(entry.quantities[0].label, EvidenceLabel::Estimated);
    }

    #[test]
    fn from_markdown_parses_frontmatter() {
        let input = "---\nid: e1\nkind: datacenter\nscale: regional\nmarket: us\ntier: gold\n---\nbody text\n";
        let entry = CorpusEntry::from_markdown(input).unwrap();
        assert_eq!(entry.id, "e1");
        assert_eq!(entry.scale, Some(Scale::Regional));
    }

    #[test]
    fn from_markdown_parses_scores_and_quantities() {
        let input = "---\nid: us-ms\nscale: regional\nmarket: Mississippi\n\
            score.DIM-01: 2.0\n\
            quantity: 86.5 | percent | cited | acs-s2801-2023\n\
            quantity: 50.0 | percent | estimated |\n---\n";
        let entry = CorpusEntry::from_markdown(input).unwrap();
        assert_eq!(entry.scores.get("DIM-01"), Some(&2.0));
        assert_eq!(entry.quantities.len(), 2);
        assert_eq!(entry.quantities[0].value, 86.5);
        assert_eq!(entry.quantities[0].label, EvidenceLabel::Cited);
        assert_eq!(
            entry.quantities[0].source_id.as_deref(),
            Some("acs-s2801-2023")
        );
        // An empty source id yields an uncited quantity.
        assert!(entry.quantities[1].source_id.is_none());
    }
}

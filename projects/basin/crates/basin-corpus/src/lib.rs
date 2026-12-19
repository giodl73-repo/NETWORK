//! Compatibility imports for the BASIN corpus record contract.

pub use basin_contract::{
    corpus::{
        CorpusEntry, CorpusError, EvidenceLabel, Quantity, Scale, ValidationIssue,
        ValidationReport, ValidationSeverity,
    },
    HydroBasis,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_id_is_rejected() {
        let entry = CorpusEntry {
            id: None,
            element_type: Some("reservoir".to_string()),
            scale: Some(Scale::Regional),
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
    fn missing_scale_is_held() {
        let entry = CorpusEntry {
            id: Some("reservoir:shasta".to_string()),
            scale: None,
            ..CorpusEntry::default()
        };

        let report = entry.validate();

        assert_eq!(report.held().count(), 1);
        assert!(report
            .issues
            .iter()
            .any(|issue| issue.reason.contains("missing scale tag")));
    }

    #[test]
    fn uncited_quantity_without_label_is_held() {
        let entry = CorpusEntry {
            id: Some("reservoir:shasta".to_string()),
            scale: Some(Scale::Regional),
            quantities: vec![Quantity {
                value: 4_500_000.0,
                unit: "AF".to_string(),
                label: None,
                source_id: None,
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
    fn label_and_scale_are_preserved_from_markdown_frontmatter_entry() {
        let entry = CorpusEntry::from_markdown(
            "---
id: reservoir:shasta
type: reservoir
scale: regional
basin: sacramento
termini: [shasta]
tier: T1
sla: supply-critical
---

quantity: 4500000 | AF | source-needed | -
",
        )
        .expect("fixture should parse");

        assert_eq!(entry.id.as_deref(), Some("reservoir:shasta"));
        assert_eq!(entry.scale, Some(Scale::Regional));
        assert_eq!(entry.basin.as_deref(), Some("sacramento"));
        assert_eq!(entry.quantities[0].label, Some(EvidenceLabel::SourceNeeded));
        assert_eq!(entry.validate().held().count(), 0);
    }

    #[test]
    fn hydro_basis_is_reexported() {
        assert_ne!(HydroBasis::FirmYield, HydroBasis::AverageYear);
    }
}

//! Compatibility imports for the PYLON corpus contract.

pub use pylon_contract::corpus::{
    CorpusEntry, CorpusError, EvidenceLabel, Quantity, ValidationIssue, ValidationReport,
    ValidationSeverity,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_id_is_rejected() {
        let entry = CorpusEntry {
            id: None,
            element_type: Some("line".to_string()),
            ..CorpusEntry::default()
        };

        let report = entry.validate();

        assert_eq!(report.rejected().count(), 1);
        assert!(
            report
                .issues
                .iter()
                .any(|issue| issue.reason == "missing stable element id")
        );
    }

    #[test]
    fn uncited_quantity_without_label_is_held() {
        let entry = CorpusEntry {
            id: Some("line:palo-verde-devers-500kv".to_string()),
            quantities: vec![Quantity {
                value: 1200.0,
                unit: "MW".to_string(),
                label: None,
                source_id: None,
            }],
            ..CorpusEntry::default()
        };

        let report = entry.validate();

        assert_eq!(report.held().count(), 1);
        assert!(
            report
                .issues
                .iter()
                .any(|issue| issue.reason.contains("lacks source id or evidence label"))
        );
    }

    #[test]
    fn label_is_preserved_from_markdown_frontmatter_entry() {
        let entry = CorpusEntry::from_markdown(
            "---
id: line:palo-verde-devers-500kv
type: line
termini: [palo-verde, devers]
states: [AZ, CA]
tier: T1
sla: transfer-critical
---

quantity: 1200 | MW | source-needed | -
",
        )
        .expect("fixture should parse");

        assert_eq!(entry.id.as_deref(), Some("line:palo-verde-devers-500kv"));
        assert_eq!(entry.termini, vec!["palo-verde", "devers"]);
        assert_eq!(entry.states, vec!["AZ", "CA"]);
        assert_eq!(entry.quantities[0].label, Some(EvidenceLabel::SourceNeeded));
        assert_eq!(entry.validate().held().count(), 0);
    }
}

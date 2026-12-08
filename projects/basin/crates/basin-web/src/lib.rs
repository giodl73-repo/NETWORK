//! Independent frozen streamflow and fictional conveyance tasks.
mod public_source;
use basin_network::{Conveyance, HydroBasis, Network, Node};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_INPUT_BYTES: usize = 65_536;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub id: String,
    pub from: String,
    pub to: String,
    pub capacity_af: f64,
    pub basis: HydroBasis,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub scale: String,
    pub jurisdiction: String,
    pub comparison_window: String,
    pub selected_node: String,
    pub nodes: Vec<Site>,
    pub links: Vec<Link>,
}

fn safe_id(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
}

/// Dispatch a bounded source query or evaluate the independent fictional graph.
pub fn evaluate(input: &str) -> Result<String, String> {
    if input.len() > MAX_INPUT_BYTES {
        return Err("Use at most 64 KiB of source-query or graph JSON".into());
    }
    let envelope: serde_json::Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    if envelope.get("view").is_some() {
        return public_source::evaluate(input);
    }
    let input: Input = serde_json::from_str(input).map_err(|error| error.to_string())?;
    if input.scale != "local"
        || input.jurisdiction != "fictional-cedar"
        || input.comparison_window != "synthetic-one-year-firm-yield"
    {
        return Err("Keep the local fictional Cedar scope and common firm-yield window".into());
    }
    if input.nodes.is_empty() || input.nodes.len() > 16 || input.links.len() > 32 {
        return Err("Use 1–16 nodes and at most 32 links".into());
    }
    let mut graph = Network::new();
    for site in &input.nodes {
        if !safe_id(&site.id) || !safe_id(&site.name) || !safe_id(&site.kind) {
            return Err("Use short fictional identifiers for nodes, names and kinds".into());
        }
        graph
            .add_node(Node {
                id: site.id.clone(),
                name: site.name.clone(),
                kind: site.kind.clone(),
            })
            .map_err(|error| error.to_string())?;
    }
    let mut links = HashSet::new();
    for link in &input.links {
        if !safe_id(&link.id)
            || !links.insert(&link.id)
            || link.from == link.to
            || !input.nodes.iter().any(|node| node.id == link.from)
            || !input.nodes.iter().any(|node| node.id == link.to)
        {
            return Err("Each link needs a unique safe id and two distinct known nodes".into());
        }
        if !link.capacity_af.is_finite()
            || link.capacity_af <= 0.0
            || link.capacity_af > 1_000_000_000.0
        {
            return Err("Link ratings must be finite, positive and at most 1 billion AF".into());
        }
        if link.basis != HydroBasis::FirmYield {
            return Err(
                "Mixed or average-year basis is not comparable in this firm-yield example".into(),
            );
        }
        if link.enabled {
            graph
                .add_conveyance(
                    &link.from,
                    &link.to,
                    Conveyance {
                        id: link.id.clone(),
                        capacity_af: link.capacity_af,
                        basis: link.basis,
                    },
                )
                .map_err(|error| error.to_string())?;
        }
    }
    let degree = graph
        .degree(&input.selected_node)
        .map_err(|error| error.to_string())?;
    let incident = graph
        .incident_capacity_af(&input.selected_node)
        .map_err(|error| error.to_string())?;
    let remaining = graph
        .redundant_capacity_af(&input.selected_node)
        .map_err(|error| error.to_string())?;
    // Canonical object keys are sorted by serde_json's default map implementation.
    serde_json::to_string(&serde_json::json!({
        "schema":"basin.synthetic-incident-rating.v1", "evidence":"simulated",
        "scope":{"scale":input.scale,"jurisdiction":input.jurisdiction,"window":input.comparison_window,"unit":"acre-feet"},
        "selected_node":input.selected_node,
        "metrics":{"enabled_incident_links":degree,"incident_rating_af":incident,"remaining_after_largest_incident_loss_af":remaining},
        "nodes":input.nodes,"links":input.links,
        "not_assessed":{"hydraulic_flow":null,"source_yield":null,"demand_satisfaction":null,"water_quality":null,"water_rights":null,"ecological_flows":null,"affordability_access":null},
        "authority":{"engineering":false,"allocation":false,"rights":false,"savings":false,"rate_change":false}
    })).map_err(|error|error.to_string())
}

pub fn response(input: &str) -> String {
    match evaluate(input) {
        Ok(canonical) => serde_json::json!({"ok":true,"canonical":canonical,"result":serde_json::from_str::<serde_json::Value>(&canonical).expect("serialized result")}).to_string(),
        Err(error) => serde_json::json!({"ok":false,"error":error}).to_string(),
    }
}

#[cfg(target_arch = "wasm32")]
mod abi;

#[cfg(test)]
mod tests {
    use super::*;
    const RESET: &str = include_str!("../../../fixtures/browser-reset.json");
    #[test]
    fn compares_native_adjacent_ratings_with_null_constraints() {
        let result: serde_json::Value = serde_json::from_str(&evaluate(RESET).unwrap()).unwrap();
        assert_eq!(result["metrics"]["incident_rating_af"], 1200.0);
        assert_eq!(
            result["metrics"]["remaining_after_largest_incident_loss_af"],
            300.0
        );
        assert!(result["not_assessed"]["water_rights"].is_null());
        assert_eq!(result["authority"]["allocation"], false);
    }
    #[test]
    fn outage_changes_native_remaining_rating() {
        let input = RESET.replace("\"enabled\": true", "\"enabled\": false");
        let result: serde_json::Value = serde_json::from_str(&evaluate(&input).unwrap()).unwrap();
        assert_eq!(result["metrics"]["incident_rating_af"], 0.0);
    }
    #[test]
    fn rejects_unknown_missing_mixed_and_oversized_inputs() {
        assert!(evaluate(&"x".repeat(65_537)).is_err());
        assert!(evaluate(&RESET.replace("firm-yield\"", "average-year\"")).is_err());
        assert!(evaluate(&RESET.replace("\"capacity_af\": 900", "\"capacity_af\": -1")).is_err());
        assert!(evaluate(&RESET.replace(
            "\"selected_node\": \"town\"",
            "\"selected_node\": \"missing\""
        ))
        .is_err());
        assert!(evaluate(&RESET.replacen('{', "{\"person_name\":\"example\",", 1)).is_err());
    }
}

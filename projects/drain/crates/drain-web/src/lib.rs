//! Independent reported-needs and fictional sewer graph tasks.
mod public_source;
use drain_network::{DemandBasis, Network, Plant, PlantRole, Sewer};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_INPUT_BYTES: usize = 65_536;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub id: String,
    pub from: String,
    pub to: String,
    pub capacity_mgd: f64,
    pub basis: DemandBasis,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub role: PlantRole,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub scale: String,
    pub jurisdiction: String,
    pub comparison_window: String,
    pub selected_node: String,
    pub outfall: String,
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
        || input.comparison_window != "synthetic-wet-weather"
    {
        return Err("Keep the local fictional Cedar scope and common wet-weather basis".into());
    }
    if input.nodes.is_empty() || input.nodes.len() > 16 || input.links.len() > 32 {
        return Err("Use 1–16 nodes and at most 32 links".into());
    }
    let mut graph = Network::new();
    for site in &input.nodes {
        if !safe_id(&site.id) || !safe_id(&site.name) {
            return Err("Use short fictional identifiers for nodes, names and kinds".into());
        }
        graph
            .add_plant(Plant {
                id: site.id.clone(),
                name: site.name.clone(),
                role: site.role,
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
        if !link.capacity_mgd.is_finite()
            || link.capacity_mgd <= 0.0
            || link.capacity_mgd > 1_000_000_000.0
        {
            return Err("Link ratings must be finite, positive and at most 1 billion MGD".into());
        }
        if link.basis != DemandBasis::WetWeather {
            return Err(
                "Mixed or dry-weather basis is not comparable in this wet-weather example".into(),
            );
        }
        if link.enabled {
            graph
                .add_sewer(
                    &link.from,
                    &link.to,
                    Sewer {
                        id: link.id.clone(),
                        capacity_mgd: link.capacity_mgd,
                        basis: link.basis,
                    },
                )
                .map_err(|error| error.to_string())?;
        }
    }
    if !input
        .nodes
        .iter()
        .any(|site| site.id == input.outfall && site.role == PlantRole::Outfall)
    {
        return Err("Name a known Outfall target".into());
    }
    let degree = graph
        .degree(&input.selected_node)
        .ok_or_else(|| "Unknown selected plant".to_string())?;
    let incident = graph.incident_capacity_mgd(&input.selected_node);
    let connected = graph.is_connected(&input.selected_node, &input.outfall);
    // Canonical object keys are sorted by serde_json's default map implementation.
    serde_json::to_string(&serde_json::json!({
        "schema":"drain.synthetic-wet-weather-connectivity.v1", "evidence":"simulated",
        "scope":{"scale":input.scale,"jurisdiction":input.jurisdiction,"window":input.comparison_window,"unit":"million-gallons-per-day"},
        "selected_node":input.selected_node,"outfall":input.outfall,
        "metrics":{"enabled_incident_links":degree,"incident_rating_mgd":incident,"path_connected_to_outfall":connected},
        "nodes":input.nodes,"links":input.links,
        "not_assessed":{"hydraulic_flow":null,"collection_coverage":null,"effluent_quality":null,"overflow_events":null,"permit_compliance":null,"receiving_water_impact":null,"affordability_access":null},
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
    fn uses_native_graph_metrics_and_preserves_null_constraints() {
        let value: serde_json::Value = serde_json::from_str(&evaluate(RESET).unwrap()).unwrap();
        assert_eq!(value["metrics"]["incident_rating_mgd"], 21.0);
        assert_eq!(value["metrics"]["path_connected_to_outfall"], true);
        assert!(value["not_assessed"]["permit_compliance"].is_null());
        assert_eq!(value["authority"]["allocation"], false);
    }
    #[test]
    fn known_link_loss_changes_connectivity() {
        let outage = include_str!("../../../fixtures/browser-outage.json");
        let value: serde_json::Value = serde_json::from_str(&evaluate(outage).unwrap()).unwrap();
        assert_eq!(value["metrics"]["incident_rating_mgd"], 9.0);
        assert_eq!(value["metrics"]["path_connected_to_outfall"], false);
    }
    #[test]
    fn unknown_selection_is_not_zero_and_mixed_basis_is_rejected() {
        assert!(evaluate(&RESET.replace(
            "\"selected_node\": \"plant\"",
            "\"selected_node\": \"missing\""
        ))
        .is_err());
        assert!(evaluate(&RESET.replace("WetWeather", "DryWeather")).is_err());
        assert!(evaluate(&"x".repeat(65537)).is_err());
        assert!(evaluate(&RESET.replacen('{', "{\"person_name\":\"example\",", 1)).is_err());
    }
}

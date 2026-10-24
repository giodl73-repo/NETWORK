//! Reported national capital composition, never annual spending or fiscal admission.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

const DATA: &str = include_str!("../../../fixtures/cwns/summary.json");
const IDS: [&str; 4] = ["wastewater", "stormwater", "nonpoint", "decentralized"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    view: String,
    selected_categories: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    source_id: String,
    publication: String,
    url: String,
    captured_at: String,
    raw_sha256: String,
    parser: String,
    pages: u8,
    scale: String,
    assessment_date: String,
    price_basis: String,
    planning_horizon_years: u8,
    total_published: String,
    total_tenths_billion: u64,
    categories: Vec<Category>,
    source_excerpts: Vec<Excerpt>,
    limitations: Limits,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Category {
    id: String,
    title: String,
    source_heading: String,
    page: u8,
    published_amount: String,
    amount_tenths_billion: u64,
    published_share_percent: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Excerpt {
    page: u8,
    text: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Limits {
    reported_needs_may_be_incomplete: bool,
    tribal_wastewater_needs_included: bool,
    additional_federal_funding_request: bool,
    planning_documents_may_cover_less_than_horizon: bool,
}

fn load(data: &str) -> Result<Source, String> {
    let data: Source = serde_json::from_str(data).map_err(|e| e.to_string())?;
    let limits = &data.limitations;
    if data.source_id != "epa-cwns-2022-summary-2026-10-24"
        || data.publication != "832F24005"
        || data.url != "https://www.epa.gov/system/files/documents/2024-05/2022-cwns-summary.pdf"
        || data.parser != "pypdf 6.11.0"
        || data.pages != 2
        || data.scale != "national"
        || data.assessment_date != "2022-01-01"
        || data.price_basis != "January 2022 USD"
        || data.planning_horizon_years != 20
        || data.categories.len() != 4
        || data.total_tenths_billion == 0
        || data.total_tenths_billion > 1_000_000
        || data.raw_sha256.len() != 64
        || !data.raw_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || !limits.reported_needs_may_be_incomplete
        || limits.tribal_wastewater_needs_included
        || limits.additional_federal_funding_request
        || !limits.planning_documents_may_cover_less_than_horizon
        || data.source_excerpts.len() != 5
    {
        return Err("Frozen source identity, price/horizon or reporting limitations differ".into());
    }
    let total = data.total_tenths_billion;
    if data.total_published != format!("${}.{} billion", total / 10, total % 10) {
        return Err("Published total precision differs".into());
    }
    for (index, row) in data.categories.iter().enumerate() {
        let amount = row.amount_tenths_billion;
        if row.id != IDS[index]
            || row.page != 2
            || row.title.is_empty()
            || row.source_heading.is_empty()
            || amount > total
            || row.published_share_percent > 100
            || row.published_amount != format!("${}.{} Billion", amount / 10, amount % 10)
            || (amount * 100 + total / 2) / total != row.published_share_percent
        {
            return Err("Frozen categories, amounts or published rounded shares differ".into());
        }
    }
    if data
        .categories
        .iter()
        .map(|r| r.amount_tenths_billion)
        .sum::<u64>()
        != total
        || data
            .categories
            .iter()
            .map(|r| r.published_share_percent)
            .sum::<u64>()
            != 100
        || !data
            .source_excerpts
            .iter()
            .any(|e| e.page == 2 && e.text.contains("Tribal wastewater needs"))
        || !data
            .source_excerpts
            .iter()
            .any(|e| e.page == 2 && e.text.contains("request for additional federal funding"))
    {
        return Err("Published total or source limitation excerpts do not reconcile".into());
    }
    Ok(data)
}

pub fn evaluate(input: &str) -> Result<String, String> {
    let query: Query = serde_json::from_str(input).map_err(|e| e.to_string())?;
    if query.view != "cwns-needs-composition" || query.selected_categories.len() > 4 {
        return Err("Choose cwns-needs-composition and up to four source categories".into());
    }
    let selected: HashSet<&str> = query
        .selected_categories
        .iter()
        .map(String::as_str)
        .collect();
    if selected.len() != query.selected_categories.len()
        || selected.iter().any(|id| !IDS.contains(id))
    {
        return Err("Choose unique known category IDs; do not edit source amounts".into());
    }
    let mut data = load(DATA)?;
    let total = data.total_tenths_billion;
    let sum = data
        .categories
        .iter()
        .filter(|r| selected.contains(r.id.as_str()))
        .map(|r| r.amount_tenths_billion)
        .sum::<u64>();
    let selected_ids: Vec<&str> = data
        .categories
        .iter()
        .filter(|r| selected.contains(r.id.as_str()))
        .map(|r| r.id.as_str())
        .collect();
    let categories: Vec<Value> = data
        .categories
        .iter()
        .map(|row| {
            json!({"id":row.id,"title":row.title,
        "published_amount":row.published_amount,"amount_tenths_billion":row.amount_tenths_billion,
        "published_share_percent":row.published_share_percent,"source_page":row.page,
        "selected":selected.contains(row.id.as_str())})
        })
        .collect();
    let selection = json!({"category_ids":selected_ids,"empty":selected.is_empty(),
        "amount_tenths_billion":sum,"unselected_tenths_billion":total-sum,
        "derived_share_basis_points":(sum*10_000+total/2)/total});
    data.categories.clear();
    let mut metadata = serde_json::to_value(data).map_err(|e| e.to_string())?;
    metadata
        .as_object_mut()
        .ok_or("Invalid metadata")?
        .remove("categories");
    serde_json::to_string(&json!({"schema":"drain.cwns-needs-composition.v1","evidence":"published-reported-capital-needs",
        "source":metadata,"categories":categories,"selection":selection,
        "reconciliation":{"selected_plus_unselected_matches_reported_total":true},
        "method":{"amount_unit":"tenths of a January-2022 USD billion",
            "share":"Derived basis points use the published rounded dollar amounts, rounded to nearest 0.01%; original whole-percent shares remain separate",
            "empty_selection":"No categories selected, not a source finding of zero need",
            "annualized":false,"budget_ledger_mapped":false,"source_to_graph_calibrated":false},
        "not_assessed":{"delivered_flow":null,"treatment_performance":null,"overflow_control":null,
            "permit_compliance":null,"receiving_water_outcomes":null,"household_affordability":null,
            "project_benefits":null,"annual_spending":null},
        "authority":{"engineering":false,"allocation":false,"rights":false,"savings":false,"rate_change":false,"fiscal_admission":false}
    })).map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn query(ids: &[&str]) -> Value {
        serde_json::from_str(
            &evaluate(
                &json!({"view":"cwns-needs-composition","selected_categories":ids}).to_string(),
            )
            .unwrap(),
        )
        .unwrap()
    }
    #[test]
    fn all_categories_reconcile_to_reported_total_without_annualization() {
        let value = query(&IDS);
        assert_eq!(value["selection"]["amount_tenths_billion"], 6301);
        assert_eq!(value["selection"]["unselected_tenths_billion"], 0);
        assert_eq!(value["selection"]["derived_share_basis_points"], 10000);
        assert_eq!(value["source"]["planning_horizon_years"], 20);
        assert_eq!(value["source"]["price_basis"], "January 2022 USD");
        assert_eq!(value["method"]["annualized"], false);
        assert_eq!(value["method"]["budget_ledger_mapped"], false);
    }
    #[test]
    fn rounded_source_share_and_derived_share_are_distinct() {
        let value = query(&["wastewater"]);
        assert_eq!(value["selection"]["amount_tenths_billion"], 3457);
        assert_eq!(value["selection"]["derived_share_basis_points"], 5486);
        assert_eq!(value["categories"][0]["published_share_percent"], 55);
        assert_eq!(value["selection"]["unselected_tenths_billion"], 2844);
    }
    #[test]
    fn empty_selection_retains_all_source_rows_limits_and_unknowns() {
        let value = query(&[]);
        assert_eq!(value["selection"]["amount_tenths_billion"], 0);
        assert_eq!(value["selection"]["empty"], true);
        assert_eq!(value["categories"].as_array().unwrap().len(), 4);
        assert_eq!(value["source"]["total_tenths_billion"], 6301);
        assert_eq!(
            value["source"]["limitations"]["tribal_wastewater_needs_included"],
            false
        );
        assert!(value["not_assessed"]
            .as_object()
            .unwrap()
            .values()
            .all(Value::is_null));
        assert!(value["authority"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v == false));
    }
    #[test]
    fn selection_order_does_not_change_canonical_output() {
        assert_eq!(
            query(&["wastewater", "decentralized"]),
            query(&["decentralized", "wastewater"])
        );
        assert_eq!(
            query(&["wastewater", "decentralized"])["selection"]["amount_tenths_billion"],
            4204
        );
    }
    #[test]
    fn rejects_duplicate_unknown_extra_malformed_and_oversized_queries() {
        for input in [
            r#"{"view":"cwns-needs-composition","selected_categories":["wastewater","wastewater"]}"#,
            r#"{"view":"cwns-needs-composition","selected_categories":["unknown"]}"#,
            r#"{"view":"cwns-needs-composition","selected_categories":[],"amount":123}"#,
            r#"{"view":"cwns-needs-composition","selected_categories":null}"#,
            r#"{"view":"other","selected_categories":[]}"#,
        ] {
            assert!(super::super::evaluate(input).is_err());
        }
        assert!(super::super::evaluate(&"x".repeat(65537)).is_err());
    }
    #[test]
    fn source_precision_totals_horizon_and_limits_are_verified() {
        for changed in [
            DATA.replace("3457", "3458"),
            DATA.replace(
                "\"published_share_percent\": 55",
                "\"published_share_percent\": 54",
            ),
            DATA.replace(
                "\"planning_horizon_years\": 20",
                "\"planning_horizon_years\": 1",
            ),
            DATA.replace(
                "\"tribal_wastewater_needs_included\": false",
                "\"tribal_wastewater_needs_included\": true",
            ),
        ] {
            assert!(load(&changed).is_err());
        }
        assert!(load(DATA).is_ok());
    }
}

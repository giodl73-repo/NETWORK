//! Single-station daily means, never an allocable-water or firm-yield model.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const DATA: &str = include_str!("../../../fixtures/usgs/summary.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    view: String,
    from_water_year: u16,
    to_water_year: u16,
    month: u8,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    source_id: String,
    station: String,
    station_name: String,
    scale: String,
    parameter: String,
    statistic: String,
    unit: String,
    captures: Vec<Value>,
    metadata: Vec<Value>,
    days: Vec<Day>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Day {
    date: String,
    water_year: u16,
    published: Option<String>,
    cfs: Option<f64>,
    qualifiers: Vec<String>,
    status: String,
}

fn month_days(year: u16, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        _ => 31,
    }
}

fn load(data: &str) -> Result<Source, String> {
    let data: Source = serde_json::from_str(data).map_err(|e| e.to_string())?;
    if data.source_id != "usgs-lees-ferry-wy2023-2024-2026-10-24"
        || data.station != "09380000"
        || data.station_name != "COLORADO RIVER AT LEES FERRY, AZ"
        || data.scale != "local"
        || data.parameter != "00060"
        || data.statistic != "00003"
        || data.unit != "ft3/s"
        || data.days.len() != 731
        || data.captures.len() != 2
        || data.metadata.len() != 2
    {
        return Err("Frozen station, parameter, statistic, unit or calendar differs".into());
    }
    let mut index = 0;
    for (capture_index, wy) in [2023, 2024].into_iter().enumerate() {
        let capture = &data.captures[capture_index];
        let metadata = &data.metadata[capture_index];
        if capture["water_year"] != wy
            || metadata["water_year"] != wy
            || metadata["source_info"]["siteCode"][0]["value"] != "09380000"
            || metadata["variable"]["options"]["option"][0]["optionCode"] != "00003"
            || capture["sha256"]
                .as_str()
                .is_none_or(|s| s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err("Frozen source metadata differs".into());
        }
        for month in [10, 11, 12, 1, 2, 3, 4, 5, 6, 7, 8, 9] {
            let year = if month >= 10 { wy - 1 } else { wy };
            for day in 1..=month_days(year, month) {
                let row = &data.days[index];
                index += 1;
                if row.date != format!("{year:04}-{month:02}-{day:02}")
                    || row.water_year != wy
                    || row.qualifiers.iter().any(|s| s.is_empty() || s.len() > 16)
                {
                    return Err(
                        "Frozen days must retain the full unique water-year calendar".into(),
                    );
                }
                let valid = match row.status.as_str() {
                    "reported" => row.cfs.is_some_and(|v| {
                        v.is_finite()
                            && v >= 0.0
                            && row.published.as_ref().and_then(|s| s.parse::<f64>().ok()) == Some(v)
                    }),
                    "no_data" => {
                        row.cfs.is_none()
                            && row.published.as_ref().and_then(|s| s.parse::<f64>().ok())
                                == Some(-999999.0)
                    }
                    "not_returned" => {
                        row.cfs.is_none() && row.published.is_none() && row.qualifiers.is_empty()
                    }
                    _ => false,
                };
                if !valid {
                    return Err(
                        "Published values, missing markers or finite discharge differ".into(),
                    );
                }
            }
        }
    }
    Ok(data)
}

fn approved(row: &Day) -> bool {
    row.cfs.is_some() && row.qualifiers == ["A"]
}

fn summary(days: Vec<&Day>, wy: u16) -> Value {
    let values: Vec<f64> = days
        .iter()
        .filter(|row| approved(row))
        .filter_map(|row| row.cfs)
        .collect();
    let complete = !days.is_empty() && values.len() == days.len();
    let mean = if complete {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    } else {
        None
    };
    json!({"water_year":wy,"start":days.first().map(|r|&r.date),"end":days.last().map(|r|&r.date),
        "metrics":{"expected_days":days.len(),"approved_days":values.len(),
            "missing_days":days.iter().filter(|r|r.cfs.is_none()).count(),
            "other_qualifier_days":days.iter().filter(|r|r.cfs.is_some() && !approved(r)).count(),
            "complete_approved_coverage":complete,"mean_daily_cfs":mean,
            "min_approved_daily_cfs":values.iter().copied().reduce(f64::min),
            "max_approved_daily_cfs":values.iter().copied().reduce(f64::max)},"days":days})
}

pub fn evaluate(input: &str) -> Result<String, String> {
    let query: Query = serde_json::from_str(input).map_err(|e| e.to_string())?;
    if query.view != "usgs-flow-comparison"
        || ![2023, 2024].contains(&query.from_water_year)
        || ![2023, 2024].contains(&query.to_water_year)
        || query.month > 12
    {
        return Err("Choose usgs-flow-comparison, water years 2023/2024 and month 0–12".into());
    }
    let mut data = load(DATA)?;
    let select = |wy| {
        summary(
            data.days
                .iter()
                .filter(|r| {
                    r.water_year == wy
                        && (query.month == 0
                            || r.date[5..7].parse::<u8>().ok() == Some(query.month))
                })
                .collect(),
            wy,
        )
    };
    let from = select(query.from_water_year);
    let to = select(query.to_water_year);
    let change = from["metrics"]["mean_daily_cfs"]
        .as_f64()
        .zip(to["metrics"]["mean_daily_cfs"].as_f64())
        .map(|(a, b)| b - a);
    data.days.clear();
    let mut metadata = serde_json::to_value(data).map_err(|e| e.to_string())?;
    metadata
        .as_object_mut()
        .ok_or("Invalid metadata")?
        .remove("days");
    serde_json::to_string(&json!({"schema":"basin.usgs-flow-comparison.v1","evidence":"frozen-source-daily-statistic",
        "source":metadata,"month":query.month,"from":from,"to":to,"change_mean_daily_cfs":change,
        "method":{"water_year":"October 1 through September 30, named for ending year",
            "mean":"Arithmetic mean of daily means only with complete exactly-A approved coverage; no imputation",
            "extrema":"Minimum and maximum of approved daily means, not instantaneous peaks or lows",
            "comparison":"Same station, statistic and month/water-year basis; leap years retain their extra day",
            "unit":"cubic feet per second; no volume or available-supply conversion"},
        "not_assessed":{"firm_yield":null,"allocable_water_rights":null,"hydraulic_capacity":null,
            "water_quality":null,"ecological_adequacy":null,"safe_household_access":null,
            "supply_demand_balance":null,"flow_causality":null},
        "authority":{"engineering":false,"allocation":false,"rights":false,"savings":false,"rate_change":false}
    })).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn query(from: u16, to: u16, month: u8) -> Value {
        serde_json::from_str(&evaluate(&json!({"view":"usgs-flow-comparison","from_water_year":from,"to_water_year":to,"month":month}).to_string()).unwrap()).unwrap()
    }
    #[test]
    fn full_water_years_retain_leap_coverage_and_observed_daily_extrema() {
        let x = query(2023, 2024, 0);
        assert_eq!(x["from"]["metrics"]["expected_days"], 365);
        assert_eq!(x["to"]["metrics"]["approved_days"], 366);
        assert_eq!(x["from"]["metrics"]["max_approved_daily_cfs"], 39600.0);
        assert_eq!(x["to"]["metrics"]["min_approved_daily_cfs"], 7330.0);
        assert!(
            (x["to"]["metrics"]["mean_daily_cfs"].as_f64().unwrap() - 10402.103825136612).abs()
                < 1e-9
        );
        assert!((x["change_mean_daily_cfs"].as_f64().unwrap() + 1656.964668014074).abs() < 1e-9);
    }
    #[test]
    fn month_selection_uses_water_year_calendar_not_calendar_year() {
        let oct = query(2023, 2024, 10);
        assert_eq!(oct["from"]["start"], "2022-10-01");
        assert_eq!(oct["to"]["end"], "2023-10-31");
        let feb = query(2023, 2024, 2);
        assert_eq!(feb["from"]["metrics"]["expected_days"], 28);
        assert_eq!(feb["to"]["metrics"]["expected_days"], 29);
        assert_eq!(feb["to"]["end"], "2024-02-29");
    }
    #[test]
    fn same_and_reversed_comparisons_preserve_sign_and_unknowns() {
        let x = query(2023, 2024, 0);
        let reverse = query(2024, 2023, 0);
        let same = query(2024, 2024, 2);
        assert_eq!(
            x["change_mean_daily_cfs"].as_f64().unwrap(),
            -reverse["change_mean_daily_cfs"].as_f64().unwrap()
        );
        assert_eq!(same["change_mean_daily_cfs"], 0.0);
        assert!(x["not_assessed"]
            .as_object()
            .unwrap()
            .values()
            .all(Value::is_null));
        assert!(x["authority"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v == false));
    }
    #[test]
    fn missing_provisional_unknown_and_all_unknown_never_create_complete_means() {
        let data = load(DATA).unwrap();
        let good = data.days[0].clone();
        for (cfs, qualifiers) in [
            (None, vec![]),
            (Some(1.0), vec!["P".into()]),
            (Some(1.0), vec!["unknown".into()]),
        ] {
            let mut bad = good.clone();
            bad.cfs = cfs;
            bad.qualifiers = qualifiers;
            let result = summary(vec![&good, &bad], 2023);
            assert!(result["metrics"]["mean_daily_cfs"].is_null());
            assert_eq!(result["metrics"]["approved_days"], 1);
            let result = summary(vec![&bad], 2023);
            assert!(result["metrics"]["min_approved_daily_cfs"].is_null());
            assert!(result["metrics"]["max_approved_daily_cfs"].is_null());
        }
        let result = summary(vec![], 2023);
        assert!(result["metrics"]["mean_daily_cfs"].is_null());
    }
    #[test]
    fn corrupted_source_calendar_units_and_values_are_rejected() {
        for data in [
            DATA.replace("2022-10-01", "2022-10-02"),
            DATA.replace("ft3/s", "acre-feet"),
            DATA.replace("\"cfs\": 7330.0", "\"cfs\": -1.0"),
        ] {
            assert!(load(&data).is_err());
        }
    }
    #[test]
    fn closed_bounded_queries_reject_unknown_year_month_and_extra_fields() {
        for input in [
            r#"{"view":"usgs-flow-comparison","from_water_year":2022,"to_water_year":2024,"month":0}"#,
            r#"{"view":"usgs-flow-comparison","from_water_year":2023,"to_water_year":2024,"month":13}"#,
            r#"{"view":"usgs-flow-comparison","from_water_year":2023,"to_water_year":2024,"month":0,"rights":true}"#,
            r#"{"view":"usgs-flow-comparison","from_water_year":2023,"to_water_year":2024}"#,
        ] {
            assert!(super::super::evaluate(input).is_err());
        }
        assert!(super::super::evaluate(&"x".repeat(65537)).is_err());
    }
}

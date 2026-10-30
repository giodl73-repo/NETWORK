//! Bounded arithmetic sandbox; summed ratings do not solve electrical flows.
pub mod historical_source;
use pylon_network::{Bus, Grid, Line};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub branches_mw: [f64; 3],
    pub demand_mw: f64,
    pub multiplier_percent: f64,
}
impl Default for Input {
    fn default() -> Self {
        Self {
            branches_mw: [3100., 1000., 1000.],
            demand_mw: 2500.,
            multiplier_percent: 100.,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Run {
    pub incident_rating_mw: f64,
    pub remaining_after_largest_loss_mw: f64,
    pub intact_margin_mw: f64,
    pub loss_margin_mw: f64,
    pub effective_branches_mw: [f64; 3],
}
#[derive(Debug, Serialize)]
pub struct Output {
    pub model: &'static str,
    pub input: Input,
    pub baseline: Run,
    pub scenario: Run,
    pub reference: serde_json::Value,
}
fn run(input: &Input) -> Result<Run, String> {
    let mut grid = Grid::new();
    for id in ["load", "a", "b", "c"] {
        grid.add_bus(Bus {
            id: id.into(),
            name: id.into(),
            kv: 500.,
        })
        .map_err(|e| e.to_string())?;
    }
    let effective = input
        .branches_mw
        .map(|capacity| capacity * input.multiplier_percent / 100.);
    for (i, from) in ["a", "b", "c"].iter().enumerate() {
        if effective[i] > 0. {
            grid.add_line(
                from,
                "load",
                Line {
                    id: format!("branch-{i}"),
                    capacity_mw: effective[i],
                },
            )
            .map_err(|e| e.to_string())?;
        }
    }
    let total = grid
        .incident_capacity_mw("load")
        .map_err(|e| e.to_string())?;
    let remaining = grid
        .n_minus_1_headroom_mw("load")
        .map_err(|e| e.to_string())?;
    Ok(Run {
        incident_rating_mw: total,
        remaining_after_largest_loss_mw: remaining,
        intact_margin_mw: total - input.demand_mw,
        loss_margin_mw: remaining - input.demand_mw,
        effective_branches_mw: effective,
    })
}
pub fn evaluate(input: Input) -> Result<Output, String> {
    if input
        .branches_mw
        .iter()
        .any(|v| !v.is_finite() || !(0. ..=5000.).contains(v))
        || !input.demand_mw.is_finite()
        || !(0. ..=10000.).contains(&input.demand_mw)
        || !input.multiplier_percent.is_finite()
        || !(0. ..=100.).contains(&input.multiplier_percent)
    {
        return Err(
            "Use finite branch ratings 0–5000 MW, demand 0–10000 MW, and multiplier 0–100%".into(),
        );
    }
    let reference = serde_json::from_str(include_str!("../../../data/browser-reference.v1.json"))
        .map_err(|e| e.to_string())?;
    Ok(Output {
        model: "pylon-rating-sandbox-v1",
        baseline: run(&Input::default())?,
        scenario: run(&input)?,
        input,
        reference,
    })
}
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub fn evaluate_json(json: &str) -> Result<String, String> {
    if json.len() > 4096 {
        return Err("Scenario exceeds 4 KB".into());
    }
    serde_json::to_string(&evaluate(
        serde_json::from_str(json).map_err(|e| e.to_string())?,
    )?)
    .map_err(|e| e.to_string())
}
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub fn inspect_source_json(input: &str) -> Result<String, String> {
    historical_source::evaluate(input).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn largest_loss_and_reinforcement_are_arithmetic() {
        let base = evaluate(Input::default()).unwrap();
        assert_eq!(base.scenario.incident_rating_mw, 5100.);
        assert_eq!(base.scenario.remaining_after_largest_loss_mw, 2000.);
        assert_eq!(base.scenario.loss_margin_mw, -500.);
        let reinforced = evaluate(Input {
            branches_mw: [3100., 1500., 1000.],
            ..Input::default()
        })
        .unwrap();
        assert_eq!(reinforced.scenario.loss_margin_mw, 0.);
        assert_eq!(reinforced.baseline.loss_margin_mw, -500.);
    }
    #[test]
    fn zero_and_derating_keep_units() {
        let out = evaluate(Input {
            branches_mw: [100., 200., 0.],
            demand_mw: 80.,
            multiplier_percent: 50.,
        })
        .unwrap();
        assert_eq!(out.scenario.remaining_after_largest_loss_mw, 50.);
        assert_eq!(out.scenario.loss_margin_mw, -30.);
        let zero = evaluate(Input {
            multiplier_percent: 0.,
            ..Input::default()
        })
        .unwrap();
        assert_eq!(zero.scenario.incident_rating_mw, 0.);
        assert_eq!(zero.scenario.remaining_after_largest_loss_mw, 0.);
    }
    #[test]
    fn rejects_nonfinite_unknown_and_out_of_bounds() {
        for value in [-1., 5001., f64::NAN, f64::INFINITY] {
            assert!(
                evaluate(Input {
                    branches_mw: [value, 0., 0.],
                    ..Input::default()
                })
                .is_err()
            );
        }
        assert!(evaluate_json("{}").is_err());
        assert!(evaluate_json(&"x".repeat(4097)).is_err());
        assert!(
            evaluate(Input {
                demand_mw: 10001.,
                ..Input::default()
            })
            .is_err()
        );
        assert!(
            evaluate(Input {
                multiplier_percent: 101.,
                ..Input::default()
            })
            .is_err()
        );
    }
}

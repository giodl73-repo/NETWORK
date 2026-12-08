use pylon_web::{Input, evaluate_json};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        Input::default(),
        Input {
            branches_mw: [3100., 1500., 1000.],
            ..Input::default()
        },
        Input {
            multiplier_percent: 0.,
            ..Input::default()
        },
        Input {
            branches_mw: [100., 200., 0.],
            demand_mw: 80.,
            multiplier_percent: 50.,
        },
    ];
    for case in cases {
        let input = serde_json::to_string(&case)?;
        let canonical = evaluate_json(&input)?;
        println!(
            "{}",
            serde_json::json!({"input": input, "canonical": canonical})
        );
    }
    Ok(())
}

use anyhow::Result;
use std::path::Path;

pub use route_contract::source::NbiRecord;

pub fn read_nbi_csv(path: &Path) -> Result<Vec<NbiRecord>> {
    let mut rdr = csv::Reader::from_path(path)?;
    let mut records = Vec::new();
    for result in rdr.deserialize::<NbiRecord>() {
        match result {
            Ok(r) => {
                // Skip records with invalid coordinates
                if r.lat.abs() > 0.001 && r.lon.abs() > 0.001 {
                    records.push(r);
                }
            }
            Err(e) => eprintln!("NBI parse warning: {e}"),
        }
    }
    Ok(records)
}

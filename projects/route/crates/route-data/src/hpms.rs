use anyhow::Result;
use std::path::Path;

pub use route_contract::source::{HpmsFpmRecord, HpmsRecord};

pub fn read_hpms_csv(path: &Path) -> Result<Vec<HpmsRecord>> {
    let mut rdr = csv::Reader::from_path(path)?;
    let mut records = Vec::new();
    for result in rdr.deserialize::<HpmsRecord>() {
        match result {
            Ok(r) => records.push(r),
            Err(e) => eprintln!("HPMS parse warning: {e}"),
        }
    }
    Ok(records)
}

pub fn read_hpms_fpm_csv(path: &Path) -> Result<Vec<HpmsFpmRecord>> {
    let mut rdr = csv::Reader::from_path(path)?;
    let mut records = Vec::new();
    for result in rdr.deserialize::<HpmsFpmRecord>() {
        match result {
            Ok(r) => records.push(r),
            Err(e) => eprintln!("HPMS FPM parse warning: {e}"),
        }
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::HpmsRecord;

    #[test]
    fn pct_truck_accepts_cached_proportion() {
        let csv = "STATE,ROUTE_ID,AADT,PCT_TRUCK,LANE_COUNT,IRI,SPEED_LIMIT\nTX,I10,100000,0.0840,4,90,65\n";
        let mut rdr = csv::Reader::from_reader(csv.as_bytes());
        let record: HpmsRecord = rdr.deserialize().next().unwrap().unwrap();

        assert_eq!(record.pct_truck, Some(0.0840));
    }

    #[test]
    fn pct_truck_accepts_manual_percent() {
        let csv =
            "STATE,ROUTE_ID,AADT,PCT_TRUCK,LANE_COUNT,IRI,SPEED_LIMIT\nTX,I10,100000,8.4,4,90,65\n";
        let mut rdr = csv::Reader::from_reader(csv.as_bytes());
        let record: HpmsRecord = rdr.deserialize().next().unwrap().unwrap();

        assert_eq!(record.pct_truck, Some(0.084));
    }
}

//! Offline conversion: cargo run -p imperial-protocol --example export_captures -- captures/*.json
//! Writes a JSON routine array to stdout; never connects to the chair or changes stored data.
use imperial_protocol::{capture_to_routine, CaptureRecord};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut routines = Vec::new();
    for path in std::env::args().skip(1) {
        let record: CaptureRecord = serde_json::from_slice(&std::fs::read(path)?)?;
        let routine = capture_to_routine(&record);
        if routine.steps.is_empty() {
            return Err(format!("{} has no convertible active massage frames", record.id).into());
        }
        routines.push(routine);
    }
    if routines.is_empty() {
        return Err("Pass one or more capture JSON paths".into());
    }
    println!("{}", serde_json::to_string_pretty(&routines)?);
    Ok(())
}

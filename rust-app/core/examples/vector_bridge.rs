//! Browser-test transport only. Never opens a user-selected workspace.
use loreforge_core::workspace::Workspaces;
use serde_json::{json, Value};
use std::io::{self, BufRead};
fn serve(w: &mut Workspaces, s: &str) -> Result<Value, String> {
    let (cmd, a): (String, Value) = serde_json::from_str(s).map_err(|e| e.to_string())?;
    match cmd.as_str() {
        "atlas_maps" => Ok(json!(w.atlas_maps()?)),
        "atlas_delete" => {
            w.atlas_delete(a["id"].as_str().unwrap(), a["expected"].as_str().unwrap())?;
            Ok(Value::Null)
        }
        "atlas_vector_sketch" => Ok(json!(w.vector_sketch(
            a["map"].as_str().unwrap(),
            a["era"].as_str().unwrap(),
            serde_json::from_value(a["action"].clone()).map_err(|e| e.to_string())?
        )?)),
        "atlas_vector" => Ok(json!(w.plan_vector(
            serde_json::from_value(a["request"].clone()).map_err(|e| e.to_string())?
        )?)),
        _ => Err("Unknown test command".into()),
    }
}
fn main() {
    let dir = tempfile::tempdir().unwrap();
    let (mut w, _) = Workspaces::open(dir.path()).unwrap();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        println!(
            "{}",
            serve(&mut w, &line).unwrap_or_else(|error| json!({"failure":error}))
        )
    }
}

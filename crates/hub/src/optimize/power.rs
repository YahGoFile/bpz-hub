//! Power plans through `powercfg` (no admin needed to switch).

use crate::cmd;
use crate::error::Result;
use serde::Serialize;

pub const ULTIMATE_TEMPLATE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
pub const HIGH_PERFORMANCE: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PowerPlan {
    pub guid: String,
    pub name: String,
    pub active: bool,
}

/// `powercfg /list`: "Power Scheme GUID: 381b...  (Balanced) *"
pub fn parse_list(output: &str) -> Vec<PowerPlan> {
    output
        .lines()
        .filter_map(|line| {
            let colon = line.find("GUID:")?;
            let rest = line[colon + 5..].trim();
            let guid = rest.split_whitespace().next()?.to_string();
            let name = rest.find('(').and_then(|a| rest.rfind(')').map(|b| rest[a + 1..b].to_string())).unwrap_or_else(|| guid.clone());
            Some(PowerPlan { active: rest.trim_end().ends_with('*'), guid, name })
        })
        .collect()
}

pub fn list() -> Result<Vec<PowerPlan>> {
    cmd::run("powercfg", &["/list"]).map(|o| parse_list(&o))
}

pub fn active() -> Option<String> {
    list().ok()?.into_iter().find(|p| p.active).map(|p| p.guid)
}

pub fn set_active(guid: &str) -> Result<()> {
    cmd::run("powercfg", &["/setactive", guid]).map(|_| ())
}

/// Adds Windows' hidden "Ultimate Performance" plan (once).
pub fn add_ultimate() -> Result<()> {
    if list()?.iter().any(|p| p.name.to_lowercase().contains("ultimate")) {
        return Ok(());
    }
    cmd::run("powercfg", &["-duplicatescheme", ULTIMATE_TEMPLATE]).map(|_| ())
}

/// The fastest plan available, for game profiles and Get race-ready.
pub fn fastest(plans: &[PowerPlan]) -> Option<&PowerPlan> {
    plans
        .iter()
        .find(|p| p.name.to_lowercase().contains("ultimate"))
        .or_else(|| plans.iter().find(|p| p.name.to_lowercase().contains("high performance") || p.guid == HIGH_PERFORMANCE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plans_and_active_mark() {
        let out = "\nExisting Power Schemes (* Active)\n-----------------------------------\nPower Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced) *\nPower Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)\nPower Scheme GUID: a1841308-3541-4fab-bc81-f71556f20b4a  (Power saver)\n";
        let plans = parse_list(out);
        assert_eq!(plans.len(), 3);
        assert!(plans[0].active && plans[0].name == "Balanced");
        assert!(!plans[1].active);
        assert_eq!(fastest(&plans).unwrap().name, "High performance");
    }
}

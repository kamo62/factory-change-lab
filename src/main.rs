use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::Path;

#[derive(Debug)]
struct Scenario {
    production: String,
    product: String,
    cutoff: String,
    serials: Vec<(String, String)>,
    bom: BTreeMap<String, Vec<(String, u32)>>,
    substitutions: BTreeMap<String, String>,
    workorders: Vec<(String, String, u32)>,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    production: String,
    product: String,
    cutoff: String,
    serial_count: u32,
    components: BTreeMap<String, u32>,
    workorders: Vec<(String, u32)>,
}

fn parse_case(input: &str) -> Result<Scenario, String> {
    let mut scenario = Scenario {
        production: String::new(),
        product: String::new(),
        cutoff: String::new(),
        serials: Vec::new(),
        bom: BTreeMap::new(),
        substitutions: BTreeMap::new(),
        workorders: Vec::new(),
    };

    for (line_no, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let invalid = || format!("line {}: invalid record", line_no + 1);
        match fields.as_slice() {
            ["production", id, product] => {
                scenario.production = (*id).to_string();
                scenario.product = (*product).to_string();
            }
            ["cutoff", serial] => scenario.cutoff = (*serial).to_string(),
            ["serial", serial, status] => scenario
                .serials
                .push(((*serial).to_string(), (*status).to_string())),
            ["bom", parent, child, qty] => {
                let qty = qty.parse::<u32>().map_err(|_| invalid())?;
                scenario
                    .bom
                    .entry((*parent).to_string())
                    .or_default()
                    .push(((*child).to_string(), qty));
            }
            ["substitute", original, substitute, "approved"] => {
                scenario
                    .substitutions
                    .insert((*original).to_string(), (*substitute).to_string());
            }
            ["substitute", ..] => {
                return Err(format!(
                    "line {}: only approved substitutes are accepted",
                    line_no + 1
                ))
            }
            ["workorder", name, product, minutes] => {
                let minutes = minutes.parse::<u32>().map_err(|_| invalid())?;
                scenario
                    .workorders
                    .push(((*name).to_string(), (*product).to_string(), minutes));
            }
            _ => return Err(invalid()),
        }
    }

    if scenario.production.is_empty() || scenario.product.is_empty() || scenario.cutoff.is_empty() {
        return Err("case requires one production record and one serial cutoff".to_string());
    }
    Ok(scenario)
}

fn serial_number(value: &str) -> Option<u64> {
    let digits: String = value
        .chars()
        .rev()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

fn explode(
    product: &str,
    multiplier: u32,
    bom: &BTreeMap<String, Vec<(String, u32)>>,
    substitutions: &BTreeMap<String, String>,
    totals: &mut BTreeMap<String, u32>,
    path: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !path.insert(product.to_string()) {
        return Err(format!("BOM cycle at {product}"));
    }
    if let Some(lines) = bom.get(product) {
        for (component, quantity) in lines {
            explode(
                component,
                multiplier * quantity,
                bom,
                substitutions,
                totals,
                path,
            )?;
        }
    } else {
        let resolved = substitutions
            .get(product)
            .map(String::as_str)
            .unwrap_or(product);
        *totals.entry(resolved.to_string()).or_default() += multiplier;
    }
    path.remove(product);
    Ok(())
}

fn component_count(
    product: &str,
    target: &str,
    bom: &BTreeMap<String, Vec<(String, u32)>>,
    path: &mut BTreeSet<String>,
) -> Result<u32, String> {
    if product == target {
        return Ok(1);
    }
    if !path.insert(product.to_string()) {
        return Err(format!("BOM cycle at {product}"));
    }
    let mut count = 0;
    if let Some(lines) = bom.get(product) {
        for (component, quantity) in lines {
            count += quantity * component_count(component, target, bom, path)?;
        }
    }
    path.remove(product);
    Ok(count)
}

fn evaluate(scenario: &Scenario) -> Result<Outcome, String> {
    let cutoff =
        serial_number(&scenario.cutoff).ok_or_else(|| "cutoff must end in digits".to_string())?;
    let mut selected = Vec::new();
    for (serial, status) in &scenario.serials {
        let number =
            serial_number(serial).ok_or_else(|| format!("serial must end in digits: {serial}"))?;
        if number >= cutoff && status != "complete" {
            selected.push(serial);
        }
    }
    selected.sort_by_key(|serial| serial_number(serial).unwrap_or_default());
    let units = selected.len() as u32;

    let mut components = BTreeMap::new();
    let mut workorders = Vec::new();
    for _ in 0..units {
        explode(
            &scenario.product,
            1,
            &scenario.bom,
            &scenario.substitutions,
            &mut components,
            &mut BTreeSet::new(),
        )?;
    }
    for (name, product, minutes_per_unit) in &scenario.workorders {
        let component_units = component_count(
            &scenario.product,
            product,
            &scenario.bom,
            &mut BTreeSet::new(),
        )?;
        workorders.push((name.clone(), minutes_per_unit * component_units * units));
    }

    Ok(Outcome {
        production: scenario.production.clone(),
        product: scenario.product.clone(),
        cutoff: scenario.cutoff.clone(),
        serial_count: units,
        components,
        workorders,
    })
}

fn render(outcome: &Outcome) -> String {
    let mut result = format!(
        "Production: {} / {}\nSerial cutoff: {} ({} remaining)\nComponents:\n",
        outcome.production, outcome.product, outcome.cutoff, outcome.serial_count
    );
    for (product, quantity) in &outcome.components {
        result.push_str(&format!("  {product} {quantity}\n"));
    }
    result.push_str("Work orders:\n");
    for (name, minutes) in &outcome.workorders {
        result.push_str(&format!("  {name} {minutes} min\n"));
    }
    result
}

fn run(path: &Path) -> Result<String, String> {
    let input = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let scenario = parse_case(&input)?;
    let outcome = evaluate(&scenario)?;
    Ok(render(&outcome))
}

fn main() {
    let fixture = env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/case.tsv".to_string());
    match run(Path::new(&fixture)) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("factory-change-lab: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/case.tsv");
        fs::read_to_string(path).expect("checked-in case fixture")
    }

    #[test]
    fn nested_bom_substitute_and_serial_cutoff_match_expected_case() {
        let scenario = parse_case(&fixture()).unwrap();
        let outcome = evaluate(&scenario).unwrap();
        assert_eq!(outcome.serial_count, 2);
        assert_eq!(outcome.components.get("ALUMINIUM_TUBE"), Some(&6));
        assert_eq!(outcome.components.get("WHEEL"), Some(&4));
        assert_eq!(outcome.workorders, vec![("FRAME_WELD".to_string(), 60)]);
    }

    #[test]
    fn cli_output_matches_checked_in_expected_output() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let actual = run(&base.join("fixtures/case.tsv")).unwrap();
        let expected = fs::read_to_string(base.join("fixtures/expected.txt")).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn unapproved_substitute_is_rejected() {
        let input = fixture().replace("approved", "proposed");
        assert!(parse_case(&input)
            .unwrap_err()
            .contains("only approved substitutes"));
    }
}

# Factory Change Lab

An 8–15 hour offline Rust starter for reviewing the impact of a manufacturing change. The working case expands one nested bill of materials, applies one approved substitute to the remaining serial range, and estimates the affected work-order time.

## Run offline

    cargo test --offline --locked
    cargo run --offline --locked
    cargo run --offline --locked -- fixtures/case.tsv

The default command reads the checked-in case. The project uses only the Rust standard library; it makes no network calls and needs no service or key.

## Case and contract

The CLI reads fixtures/case.tsv. It selects pending serials at or above the inclusive cutoff, recursively expands the BOM, applies an approved leaf substitution, and estimates the work-order minutes for the relevant subassembly.

fixtures/expected.txt records the expected output. fixtures/odoo19_vendor_sample.json is a teaching envelope containing a JSON-2 request shape and synthetic model rows. Contract coverage and the boundary between documented Odoo fields and illustrative case data are in CONTRACT.md. All names, IDs, serials, quantities, and timestamps are synthetic.

The sample covers mrp.bom, mrp.bom.line, mrp.production, and stock.move.line. It does not connect to Odoo.

## Starter limits

The CLI uses integer quantities, one production order, one-level approved substitutions, fixed work-order minutes, and serial suffix ordering. It does not resolve units of measure, variants, routing dependencies, reservations, by-products, or concurrent production changes. See ROADMAP.md for bounded next steps and independent acceptance checks.

## License

MIT. See LICENSE.

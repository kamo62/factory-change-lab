# Roadmap (8–15 hour starter)

The goal is to grow this case into a reviewable change-impact tool. Keep each step separately verifiable and preserve the offline fixture workflow.

1. Model substitutions per BOM line and manufacturing context. Acceptance: tests show approved substitution on one line, reject an unapproved substitution, and retain the original product on a different line.
2. Expand BOM quantities with unit conversion, variants, by-products, and cycle diagnostics. Acceptance: one nested fixture has exact rational results; invalid cycles and missing child BOMs produce actionable errors.
3. Add a constrained change-rollout planner for open orders, approved substitutes, work-centre capacity, and due dates. Acceptance: for a small fixed fixture, the planner finds the lowest late-order penalty among enumerated feasible choices and never selects an unapproved substitute.
4. Compare a proposed change with existing mrp.production, stock.move.line, and work orders. Acceptance: an unchanged baseline yields no impact; a changed line reports affected open orders, raw moves, serials, and operation minutes without altering picked quantities.
5. Add an Odoo JSON-2 read-only adapter with per-database field discovery and explicit access errors. Acceptance: contract tests cover a recorded HTTP fixture and an installation whose model omits an optional field; no test requires a live key.
6. Add a browser review flow for proposed changes and approvals. Acceptance: a reviewer can inspect before/after component totals and work-order impact, and cannot approve a stale analysis.

Checks in the last three items are future acceptance checks; they are not implemented by this starter.

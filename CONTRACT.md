# Vendor contract and fixture boundary

## Contract coverage

This starter's vendor-shaped sample demonstrates Odoo 19 JSON-2 URL/body structure and records for the requested models. The request route and body shape are documented by Odoo's [External JSON-2 API](https://www.odoo.com/documentation/19.0/developer/reference/external_api.html). Odoo's dynamic model documentation is database-specific, so each real installation must verify its available models and fields at that database's /doc page.

The model field names shown below are documented in Odoo's 19.0 Community source:

- mrp.bom fields in [mrp_bom.py](https://github.com/odoo/odoo/blob/19.0/addons/mrp/models/mrp_bom.py)
- mrp.bom.line fields in [mrp_bom.py](https://github.com/odoo/odoo/blob/19.0/addons/mrp/models/mrp_bom.py)
- mrp.production fields in [mrp_production.py](https://github.com/odoo/odoo/blob/19.0/addons/mrp/models/mrp_production.py)
- stock.move.line fields in [stock_move_line.py](https://github.com/odoo/odoo/blob/19.0/addons/stock/models/stock_move_line.py)

Contract field examples include product_qty, product_tmpl_id, product_id, bom_line_ids, bom_id, operation_id, move_raw_ids, workorder_ids, lot_producing_ids, move_id, quantity, lot_id, and picked. The upstream field list is not a promise that every Odoo database exposes every field: installed modules, edition, access rules, and local customizations matter.

## Exact documented versus illustrative

Documented vendor fields and JSON-2 request conventions are labelled exact in fixtures/odoo19_vendor_sample.json. The outer sample envelope, record identifiers, labels, serial cutoff, approved-substitute relationship, serial status, fixed minutes, and manufacturing result are illustrative lab fields or synthetic values. Odoo has no general-purpose approved-substitute field represented by this starter's fixture syntax; the single substitute rule is local scenario data.

The tab-separated fixtures/case.tsv is a compact lab contract, not an Odoo export. The CLI intentionally consumes that small offline contract rather than pretending to implement JSON or Odoo's ORM.

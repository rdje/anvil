# `scripts/validator_rule_coverage.py`

The inventory lists rejection sites in the module and design validators,
including local functions they call. It reads `src/ir/validate.rs` before
the test module and masks comments and literals so examples and diagnostic
messages cannot become candidates.

```bash
python3 scripts/validator_rule_coverage.py
python3 scripts/validator_rule_coverage.py --json
python3 scripts/validator_rule_coverage.py --self-test
```

Each row gives a source line, function, error name and an ordinal for
repeated errors in that function. The JSON form also gives offsets
for the exact rejection expression in the source used by the inventory.

The current inventory has 115 sites. A hundred are blocks containing
only an early rejection. The other fifteen include binding branches,
required results, a tail return and a tail expression. These each
need a different test method to preserve the rest of the validator's
control flow.

The source inventory counts sites. The library baseline and subsequent
controls determine which tests depend on their behavior. The
[validation-coverage task tree](../tasks/VALIDATE-RULE-NEGATIVE-CONTROLS.md)
records the measurement scope.

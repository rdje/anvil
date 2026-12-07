#!/usr/bin/env python3
"""Inventory the IR validator's rejection sites for isolated test coverage checks."""

import argparse
import json
import re
from collections import Counter
from pathlib import Path

from seed_window_partition import mask_non_code

ROOT = Path(__file__).resolve().parents[1]
VALIDATOR = ROOT / "src/ir/validate.rs"
TEST_MODULE = re.compile(r"(?m)^#\[cfg\(test\)\]\nmod tests\s*\{")
FUNCTION = re.compile(r"(?m)^[ \t]*(?:pub )?fn\s+(\w+)\s*\(")
REJECTION = re.compile(r"(?P<early>\breturn\s+)?\b(?P<call>Err|ok_or|ok_or_else)\s*\(")
ERROR_NAME = re.compile(r"\s*(?:\|\|\s*)?(?:(?:ValidateError|DesignValidateError)::)?(\w+)")


def block_ranges(source: str) -> dict[int, int]:
    opened = []
    ranges = {}
    for token in re.finditer(r"[{}]", source):
        if token[0] == "{":
            opened.append(token.start())
        else:
            if not opened:
                raise ValueError("unexpected closing brace in validator functions")
            ranges[opened.pop()] = token.start()
    if opened:
        raise ValueError("unclosed brace in validator functions")
    return ranges


def rejection_end(source: str, opening: int) -> int:
    depth = 1
    for offset, char in enumerate(source[opening:], opening):
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return offset + 1
    raise ValueError("unclosed rejection construction")


def inventory(source: str) -> list[dict]:
    code = mask_non_code(source)
    test_modules = list(TEST_MODULE.finditer(code))
    if len(test_modules) != 1:
        raise ValueError("expected one validator test module")
    code = code[:test_modules[0].start()]
    blocks = block_ranges(code)
    functions = {}
    for declaration in FUNCTION.finditer(code):
        body = code.find("{", declaration.end())
        if body not in blocks:
            raise ValueError(f"{declaration[1]} has no validator body")
        functions[body] = declaration[1]
    if not {"validate", "validate_design"}.issubset(functions.values()):
        raise ValueError("expected both public validator entry points")

    sites = []
    counts = Counter()
    for rejection in REJECTION.finditer(code):
        start = rejection.start()
        end = rejection_end(code, rejection.end())
        scopes = [left for left, right in blocks.items() if left < start < right]
        enclosing = [left for left in scopes if left in functions]
        if not enclosing:
            raise ValueError("rejection outside a validator function")
        function = functions[max(enclosing)]
        error = ERROR_NAME.match(code, rejection.end())
        if error is None:
            raise ValueError(f"{function}: expected a named error construction")
        label = error[1]
        counts[function, label] += 1
        body = max(scopes)
        following = code[end:blocks[body]].strip()
        if rejection["call"] != "Err":
            disposition = "required-result"
        elif not rejection["early"]:
            disposition = "tail-expression"
        elif re.search(r"\belse\s*$", code[:body]):
            disposition = "else-branch"
        elif code[body + 1:start].strip() or following not in (";", ""):
            disposition = "compound-block"
        elif not following:
            disposition = "tail-return"
        else:
            disposition = "guard-return"
        sites.append({
            "id": f"{function}/{label}/{counts[function, label]}",
            "function": function,
            "error": label,
            "line": code.count("\n", 0, start) + 1,
            "disposition": disposition,
            "start": start,
            "end": end,
        })
    if not sites:
        raise ValueError("found no validator rejection sites")
    return sites


def self_test() -> None:
    source = """
pub fn validate() {
    let text = "if x { return Err(NotCode); }";
    if invalid {
        return Err(ValidateError::Shape { size: measure(x) });
    }
    let Some(value) = other() else {
        return Err(ValidateError::Missing);
    };
    let other = option.ok_or_else(|| ValidateError::MissingValue)?;
    if empty {
        report(value);
        return Err(ValidateError::Shape);
    }
}
pub fn validate_design() {
    if cyclic {
        return Err(DesignValidateError::CyclicHierarchy)
    }
    Err(DesignValidateError::MissingTop)
}
#[cfg(test)]
mod tests {
    fn reject() { assert_eq!(output(), Err(NotProduction)); }
}
"""
    sites = inventory(source)
    assert [s["id"] for s in sites] == [
        "validate/Shape/1", "validate/Missing/1", "validate/MissingValue/1", "validate/Shape/2",
        "validate_design/CyclicHierarchy/1", "validate_design/MissingTop/1",
    ]
    assert [s["disposition"] for s in sites] == [
        "guard-return", "else-branch", "required-result", "compound-block",
        "tail-return", "tail-expression",
    ]
    assert source[sites[0]["start"]:sites[0]["end"]] == (
        "return Err(ValidateError::Shape { size: measure(x) })"
    )
    try:
        inventory(re.sub(r"\b(?:Err|ok_or_else)\(", "Other(", source))
    except ValueError as exc:
        assert str(exc) == "found no validator rejection sites"
    else:
        raise AssertionError("an empty inventory passed")
    print("Validator inventory controls passed.")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="print the per-site inventory")
    parser.add_argument("--self-test", action="store_true", help="check the source parser")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    sites = inventory(VALIDATOR.read_text(encoding="utf-8"))
    if args.json:
        print(json.dumps(sites, indent=2))
        return
    for site in sites:
        print(f'{site["line"]:>4}  {site["disposition"]:<16}  {site["id"]}')
    print(f'{len(sites)} rejection sites')
    for disposition, count in sorted(Counter(s["disposition"] for s in sites).items()):
        print(f"  {count:>3}  {disposition}")


if __name__ == "__main__":
    main()

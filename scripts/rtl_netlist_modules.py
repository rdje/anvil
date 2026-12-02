"""Interfaces and Yosys scripts for the bounded hierarchical proof."""

from __future__ import annotations

from dataclasses import dataclass, field
import pathlib
import re


_NAME = re.compile(r"[\\$][A-Za-z0-9_$\\'=]+")
_CUT_SEPARATOR = "_cut_"


@dataclass
class Module:
    ports: dict[str, tuple[str, ...]] = field(default_factory=dict)
    children: dict[str, str] = field(default_factory=dict)


def read_modules(path: pathlib.Path) -> dict[str, Module]:
    """Read module and port declarations without loading cell bodies into memory."""
    modules: dict[str, Module] = {}
    with path.open(encoding="utf-8") as rtlil:
        for line in rtlil:
            if line.startswith(("attribute \\blackbox ", "attribute \\whitebox ")):
                raise ValueError("the hierarchical proof requires module bodies on both sides")
            if line.startswith("module "):
                name = line.strip().removeprefix("module ")
                if not _NAME.fullmatch(name) or name in modules or (name.startswith("$") and not name.startswith("$paramod")):
                    raise ValueError(f"unsupported module name {name!r}")
                module = modules.setdefault(name, Module())
            elif line.startswith("  wire "):
                words = line.split()
                directions = {"input", "output", "inout"}.intersection(words[1:-1])
                if directions:
                    if len(directions) != 1 or "inout" in directions or not _NAME.fullmatch(words[-1]):
                        raise ValueError(f"unsupported port declaration {line.strip()!r}")
                    direction = directions.pop()
                    index = words.index(direction)
                    module.ports[words[-1]] = tuple([*words[1:index], direction, *words[index + 2:-1]])
            elif line.startswith("  cell "):
                kind, instance = line.strip().removeprefix("cell ").split(maxsplit=1)
                if kind.startswith(("\\", "$paramod")):
                    module.children[instance] = kind
    for module in modules.values():
        if any(kind not in modules for kind in module.children.values()):
            raise ValueError("a hierarchical proof cannot cut a child without a module body")
        if any(not _NAME.fullmatch(instance) for instance in module.children):
            raise ValueError("unsupported instance name in a hierarchical proof")
    return modules


def matched_modules(gold: pathlib.Path, gate: pathlib.Path) -> dict[str, Module]:
    expected = read_modules(gold)
    synthesized = read_modules(gate)
    if not any(module.children for module in expected.values()):
        raise ValueError("the design has no child instances")
    if expected.keys() != synthesized.keys():
        raise ValueError("synthesis changed the module set")
    for name, module in expected.items():
        if module != synthesized[name]:
            raise ValueError(f"synthesis changed the ports or child instances of {name}")
        if any(_CUT_SEPARATOR in identifier for identifier in (*module.ports, *module.children)):
            raise ValueError(f"{name} uses the cut-port separator in an interface identifier")
    return expected


def sides_script(gold_source: pathlib.Path, gate_source: pathlib.Path, steps: list[str], gold: pathlib.Path,
                 gate: pathlib.Path) -> str:
    """Prepare both sides once, keeping the synthesis plan's original hierarchy."""
    return "\n".join([
        f'read_verilog -sv "{gold_source}"',
        "hierarchy -auto-top",
        "proc",
        "memory -nomap",
        "memory_map",
        f'write_rtlil "{gold}"',
        "design -reset",
        f'read_verilog -sv "{gate_source}"',
        "hierarchy -auto-top",
        *steps,
        f'write_rtlil "{gate}"',
        "",
    ])


def miter_script(gold: pathlib.Path, gate: pathlib.Path, name: str, module: Module) -> list[str]:
    """Expose child outputs as shared inputs and child inputs as compared outputs."""
    selections = " ".join(f"{name}/c:{instance}" for instance in sorted(module.children))
    expose = [f"expose -evert -sep {_CUT_SEPARATOR} {selections}", "select -clear"] if selections else []
    return [
        f'read_rtlil "{gold}"',
        *expose,
        "design -stash g",
        f'read_rtlil "{gate}"',
        *expose,
        "design -stash h",
        f"design -copy-from g -as gold {name}",
        f"design -copy-from h -as gate {name}",
        "async2sync",
        "miter -equiv -flatten -make_assert -make_outputs gold gate miter",
        "hierarchy -top miter",
    ]

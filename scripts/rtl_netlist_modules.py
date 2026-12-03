"""Interfaces and Yosys scripts for the bounded hierarchical proof."""

from __future__ import annotations

from dataclasses import dataclass, field
import pathlib
import re


_NAME = re.compile(r"[\\$][A-Za-z0-9_$\\'=]+")
_CUT_SEPARATOR = "_cut_"
_IDENTIFIER = r"[A-Za-z_][A-Za-z0-9_$]*"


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


def expose_children(name: str, module: Module) -> list[str]:
    """Turn the selected module's child connections into ports."""
    selections = " ".join(f"{name}/c:{instance}" for instance in sorted(module.children))
    return [f"expose -evert -sep {_CUT_SEPARATOR} {selections}", "select -clear"] if selections else []


def cut_sides(gold: pathlib.Path, gate: pathlib.Path, name: str, module: Module) -> list[str]:
    """Expose child outputs as shared inputs and child inputs as compared outputs."""
    expose = expose_children(name, module)
    return [
        f'read_rtlil "{gold}"',
        *expose,
        "design -stash g",
        f'read_rtlil "{gate}"',
        *expose,
        "design -stash h",
        f"design -copy-from g -as gold {name}",
        f"design -copy-from h -as gate {name}",
    ]


def local_miter(*, ignore_gold_x: bool = False, gate: str = "gate") -> list[str]:
    unknown = " -ignore_gold_x" if ignore_gold_x else ""
    return [
        "async2sync",
        f"miter -equiv{unknown} -flatten -make_assert -make_outputs gold {gate} miter",
        "hierarchy -top miter",
    ]


def width(fields: tuple[str, ...]) -> int:
    return int(fields[fields.index("width") + 1]) if "width" in fields else 1


def plant_text(gate: Module, target: str) -> str:
    """Wrap the cut gate with one inverted output, preserving every other connection."""
    size = width(gate.ports[target])
    lines = ["module \\gate_planted"]
    for index, (name, fields) in enumerate(gate.ports.items(), 1):
        direction = "input" if "input" in fields else "output"
        options = " ".join(field for field in fields if field != direction)
        lines.append(f"  wire {options} {direction} {index} {name}")
    lines += [f"  wire width {size} $original", "  cell \\gate \\original"]
    lines += [f"    connect {name} " + ("$original" if name == target else name) for name in gate.ports]
    return "\n".join([*lines, "  end", "  cell $not $invert", "    parameter \\A_SIGNED 0",
                      f"    parameter \\A_WIDTH {size}", f"    parameter \\Y_WIDTH {size}",
                      "    connect \\A $original", f"    connect \\Y {target}", "  end", "end", ""])


def verilog_name(name: str) -> str:
    if not name.startswith("\\") or not re.fullmatch(_IDENTIFIER, name[1:]):
        raise ValueError(f"cannot replay specialized or escaped module interface {name!r}")
    return name[1:]


def source_tokens(source: str) -> str:
    """Blank comments and string literals without moving the source offsets."""
    return re.sub(r'//[^\n]*|/\*[\s\S]*?\*/|"(?:\\.|[^"\\])*"',
                  lambda match: re.sub(r"[^\n]", " ", match[0]), source)


def end_parens(tokens: str, start: int) -> int:
    depth = 1
    for index in range(start + 1, len(tokens)):
        depth += (tokens[index] == "(") - (tokens[index] == ")")
        if depth == 0:
            return index
    raise ValueError("a module or instance port list does not close")


def port_declaration(name: str, fields: tuple[str, ...]) -> str:
    direction = "input" if "input" in fields else "output"
    signed = " signed" if "signed" in fields else ""
    size = width(fields)
    low = int(fields[fields.index("offset") + 1]) if "offset" in fields else 0
    high = low + size - 1
    if "upto" in fields:
        high, low = low, high
    shape = f" [{high}:{low}]" if size > 1 or low else ""
    return f"{direction} wire{signed}{shape} {name}"


def cut_source(source: str, module_name: str, modules: dict[str, Module], interface: Module) -> str:
    """Isolate the original module and replace named child bindings with port stubs."""
    name = verilog_name(module_name)
    tokens = source_tokens(source)
    if "`" in tokens:
        raise ValueError("the source depends on preprocessing outside the module")
    matches = list(re.finditer(rf"\bmodule\s+{re.escape(name)}\b", tokens))
    if len(matches) != 1:
        raise ValueError(f"expected one source body for {name}")
    start = matches[0].start()
    end = re.search(r"\bendmodule\b", tokens[start:])
    if end is None:
        raise ValueError(f"the source module {name} has no endmodule")
    text = source[start:start + end.end()]
    tokens = source_tokens(text)
    original = modules[module_name]
    added = set(interface.ports) - original.ports.keys()
    if not original.children:
        if added:
            raise ValueError("the cut introduced unexpected ports")
        return text + "\n"

    header = re.match(rf"module\s+{re.escape(name)}\s*\(", tokens)
    if header is None:
        raise ValueError("the parent needs an ANSI port list without parameter overrides")
    close = end_parens(tokens, header.end() - 1)
    cut_ports, stubs, edits = [], [], []
    for instance, kind in sorted(original.children.items()):
        label = verilog_name(instance)
        child = verilog_name(kind)
        pattern = rf"(?<![\w$])({re.escape(child)})\s+{re.escape(label)}\s*\("
        bindings = list(re.finditer(pattern, tokens[close + 1:]))
        if len(bindings) != 1:
            raise ValueError(f"expected one plain named binding for {label}")
        binding = bindings[0]
        begin = close + 1 + binding.end()
        finish = end_parens(tokens, begin - 1)
        if not re.match(r"\s*\.", tokens[begin:finish]):
            raise ValueError(f"instance {label} does not use named ports")
        stub = f"anvil_replay{_CUT_SEPARATOR}{label}"
        if re.search(rf"\b{re.escape(stub)}\b", tokens):
            raise ValueError(f"source uses reserved name {stub}")
        stub_ports, assigns, extra_bindings = [], [], []
        for port, fields in modules[kind].ports.items():
            pin = verilog_name(port)
            cut = f"{label}{_CUT_SEPARATOR}{pin}"
            key = "\\" + cut
            cut_fields = interface.ports.get(key)
            if (cut_fields is None or key not in added or width(fields) != width(cut_fields)
                    or ("input" in fields) == ("input" in cut_fields)
                    or re.search(rf"\b{re.escape(cut)}\b", tokens)):
                raise ValueError(f"the source binding does not match cut port {cut}")
            added.remove(key)
            cut_ports.append(port_declaration(cut, cut_fields))
            stub_ports.extend([port_declaration(pin, fields), port_declaration(cut, cut_fields)])
            extra_bindings.append(f".{cut}({cut})")
            lhs, rhs = (cut, pin) if "input" in fields else (pin, cut)
            assigns.append(f"    assign {lhs} = {rhs};")
        edits.extend([(close + 1 + binding.start(1), close + 1 + binding.end(1), stub),
                      (finish, finish, ", " + ", ".join(extra_bindings))])
        stubs.append(f"module {stub}(\n    " + ",\n    ".join(stub_ports) + "\n);\n"
                     + "\n".join(assigns) + "\nendmodule")
    if added:
        raise ValueError("the source rewrite did not account for all cut ports")
    edits.append((close, close, ",\n    " + ",\n    ".join(cut_ports) + "\n"))
    for start, end, replacement in sorted(edits, reverse=True):
        text = text[:start] + replacement + text[end:]
    return "\n".join([text, *stubs, ""])

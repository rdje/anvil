#!/usr/bin/env python3
"""Find one-line shell pipeline segments for the verification hook."""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from reverify_field import comment_start, scan


OPERATORS = re.compile(r"&&|\|\||;|>\||\|&?")


def pipeline_segments(line: str) -> Iterator[str]:
    line = line[:comment_start(line)]
    masked = ["\0"] * len(line)
    for index, character, state, escaped in scan(line):
        if state == "bare" and not escaped:
            masked[index] = character

    start = 0
    contains_pipe = False
    for operator in OPERATORS.finditer("".join(masked)):
        token = operator.group()
        if token in {"|", "|&"}:
            contains_pipe = True
        elif token in {";", "&&", "||"}:
            if contains_pipe:
                yield line[start:operator.start()]
            start = operator.end()
            contains_pipe = False
    if contains_pipe:
        yield line[start:]


if __name__ == "__main__":
    for source_line in sys.stdin:
        for segment in pipeline_segments(source_line.rstrip("\n")):
            print(segment)

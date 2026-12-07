#!/usr/bin/env python3
"""Find shell pipeline segments in simple command lines and here-documents."""

import re
import shlex
import sys
from collections.abc import Iterator
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from reverify_field import comment_start, scan


OPERATORS = re.compile(r"&&|\|\||;|>\||\|&?")
HEREDOC_OPEN = re.compile(r"(?<!<)<<(-)?(?!<)")
HEREDOC_WORD = re.compile(
    r"""[ \t]*(?P<quote>['"]?)(?P<word>[A-Za-z_][A-Za-z_0-9]*)(?P=quote)(?=$|[ \t;&|<>()])"""
)


def shell_line(line: str, open_quote: str) -> tuple[str, str, str]:
    prefix_size = len(open_quote)
    line = open_quote + line
    line = line[:comment_start(line)]
    masked = ["\0"] * len(line)
    remaining_quote = ""
    for index, character, state, escaped in scan(line):
        if state == "quote":
            remaining_quote = "" if remaining_quote else character
        elif state == "bare" and not escaped:
            masked[index] = character
    return line[prefix_size:], "".join(masked[prefix_size:]), remaining_quote


def pipeline_heads(line: str, masked: str) -> Iterator[str]:
    start = 0
    first_pipe = None
    for operator in OPERATORS.finditer(masked):
        token = operator.group()
        if token in {"|", "|&"}:
            if first_pipe is None:
                first_pipe = operator.start()
        elif token in {";", "&&", "||"}:
            if first_pipe is not None:
                yield line[start:first_pipe]
            start = operator.end()
            first_pipe = None
    if first_pipe is not None:
        yield line[start:first_pipe]


def logged_ram_guard(head: str) -> bool:
    """Recognize the wrapper's --log FILE before its -- COMMAND boundary."""
    lexer = shlex.shlex(head, posix=True, punctuation_chars="<>")
    lexer.whitespace_split = True
    lexer.commenters = ""
    try:
        words = list(lexer)
    except ValueError:
        return False
    if words and words[0] in {"bash", "sh"}:
        words = words[1:]
    if not words or words[0] not in {"scripts/ram_guard.sh", "./scripts/ram_guard.sh"}:
        return False

    options = iter(words[1:])
    logged = False
    for option in options:
        if option == "--":
            return logged and next(options, None) is not None
        if option not in {"--log", "--threshold", "--interval", "--tail"}:
            return False
        value = next(options, "")
        if not value or value[0] in "<>":
            return False
        if option == "--log":
            logged = True
    return False


def after_heredocs(lines: list[str], start: int, line: str, masked: str) -> int:
    # Grouping, tests and arithmetic can give a bare << a different role.
    if any(token in masked for token in ("(", "`", "[[", "$[")):
        return start

    cursor = start
    for opener in HEREDOC_OPEN.finditer(masked):
        delimiter = HEREDOC_WORD.match(line, opener.end())
        if delimiter is None:
            return start
        for index in range(cursor, len(lines)):
            text = lines[index].lstrip("\t") if opener[1] else lines[index]
            if text == delimiter["word"]:
                cursor = index + 1
                break
            if not delimiter["quote"] and any(char in text for char in "$`\\"):
                # Expansion or a continued line can change the commands or the terminator.
                return start
        else:
            return start
    return cursor


def command_pipelines(command: str) -> Iterator[str]:
    lines = command.split("\n")
    index = 0
    open_quote = ""
    while index < len(lines):
        previous_quote = open_quote
        line, masked, open_quote = shell_line(lines[index], previous_quote)
        yield from pipeline_heads(line, masked)
        index += 1
        if not (previous_quote or open_quote):
            index = after_heredocs(lines, index, line, masked)


if __name__ == "__main__":
    for head in command_pipelines(sys.stdin.read()):
        if not logged_ram_guard(head):
            print(head)

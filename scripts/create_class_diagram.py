#!/usr/bin/env python3
"""Create the class diagram of the code, on the 'Documentation' page of the website.

The diagram shows all structs and enums of the game, per module, and their relations:

- a type that has another type in it (as a field, or in a variant of an enum)
- a type that implements a trait, such as a Bevy `Plugin`

Rust has no inheritance: implementing a trait is the closest to it.
Components and resources of Bevy are marked as such.
The diagram is put in docs/documentation.md, between the two markers.
The CI script that builds the website runs this, after every change.

Usage, from the root of the repository:

    python3 scripts/create_class_diagram.py
"""

import glob
import os
import re

START = "<!-- The class diagram starts here, created by scripts/create_class_diagram.py -->"
END = "<!-- The class diagram ends here -->"


def without_tests(source):
    """The code, without its tests"""
    return source.split("#[cfg(test)]")[0]


def body_of(source, start):
    """The text between the braces or parentheses that start at or after `start`"""
    opening = min(
        (index for index in (source.find("{", start), source.find("(", start), source.find(";", start)) if index >= 0)
    )
    if source[opening] == ";":
        return ""
    closing_char = "}" if source[opening] == "{" else ")"
    depth = 0
    for index in range(opening, len(source)):
        if source[index] == source[opening]:
            depth += 1
        elif source[index] == closing_char:
            depth -= 1
            if depth == 0:
                return source[opening + 1:index]
    return ""


def types(path):
    """The structs and enums of a source file: name, kind, what it derives, its body"""
    source = without_tests(open(path).read())
    found = []
    for match in re.finditer(r"((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))? )?(struct|enum) (\w+)", source):
        attributes, kind, name = match.groups()
        derives = re.findall(r"\b(Component|Resource|States|Message|Event)\b", attributes)
        found.append((name, kind, derives, body_of(source, match.end())))
    traits = re.findall(r"impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)? for (\w+)", source)
    return found, traits


def diagram():
    """The class diagram, in Mermaid"""
    modules = {}
    traits = []
    for path in sorted(glob.glob("src/*.rs")):
        module = os.path.basename(path)[:-3]
        found, implemented = types(path)
        if found:
            modules[module] = found
        traits += implemented
    names = {name for found in modules.values() for name, _, _, _ in found}
    lines = ["classDiagram"]
    for module, found in modules.items():
        lines.append(f"    namespace {module} {{")
        for name, kind, derives, _ in found:
            lines.append(f"        class {name}")
        lines.append("    }")
    for found in modules.values():
        for name, kind, derives, _ in found:
            stereotype = derives[0] if derives else ("enum" if kind == "enum" else None)
            if stereotype:
                lines.append(f"    <<{stereotype}>> {name}")
    relations = set()
    for found in modules.values():
        for name, kind, _, body in found:
            # Leave out comments, and the names of the variants of an enum
            body = re.sub(r"//[^\n]*", "", body)
            if kind == "enum":
                body = " ".join(re.findall(r"[({]([^)}]*)[)}]", body))
            for other in sorted(set(re.findall(r"\b(\w+)\b", body)) & names - {name}):
                relations.add(f"    {name} *-- {other}")
    for trait, name in traits:
        if name in names and trait not in {"Default", "Display", "From", "Debug", "Clone", "PartialEq"}:
            relations.add(f"    {trait} <|.. {name}")
    return "\n".join(lines + sorted(relations))


def main():
    path = "docs/documentation.md"
    text = open(path).read()
    before = text.split(START)[0]
    after = text.split(END)[1]
    text = f"{before}{START}\n\n```mermaid\n{diagram()}\n```\n\n{END}{after}"
    with open(path, "w") as file:
        file.write(text)


if __name__ == "__main__":
    main()

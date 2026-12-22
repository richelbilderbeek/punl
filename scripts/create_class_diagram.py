#!/usr/bin/env python3
"""Create the class diagram of the code, on the 'Documentation' page of the website.

There is a diagram for every group of related structs and enums of the game, per module,
showing their relations:

- a type that has another type in it (as a field, or in a variant of an enum)
- a type that implements a trait, such as a Bevy `Plugin`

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


# Where the documentation of the code is, on the website
CODE = "https://richelbilderbeek.github.io/super_ardean_brothers/code/super_ardean_brothers/"


def documentation_of(modules, name):
    """The address of the documentation of a struct or enum"""
    for module, found in modules.items():
        for other, kind, _, _ in found:
            if other == name:
                return f"{CODE}{module}/{kind}.{name}.html"
    return None


def diagrams():
    """A class diagram, in Mermaid, for every group of types that are related,
    and the names of the types that are not related to any other type"""
    modules = {}
    traits = []
    for path in sorted(glob.glob("src/*.rs")):
        module = os.path.basename(path)[:-3]
        found, implemented = types(path)
        if found:
            modules[module] = found
        traits += implemented
    names = {name for found in modules.values() for name, _, _, _ in found}
    relations = set()
    for found in modules.values():
        for name, kind, _, body in found:
            # Leave out comments, and the names of the variants of an enum
            body = re.sub(r"//[^\n]*", "", body)
            if kind == "enum":
                body = " ".join(re.findall(r"[({]([^)}]*)[)}]", body))
            for other in sorted(set(re.findall(r"\b(\w+)\b", body)) & names - {name}):
                relations.add((name, "*--", other))
    for trait, name in traits:
        if name in names and trait not in {"Default", "Display", "From", "Debug", "Clone", "PartialEq"}:
            relations.add((trait, "<|..", name))
    # The groups of related types: the types that are connected by relations
    group_of = {}
    def find(name):
        while group_of.setdefault(name, name) != name:
            name = group_of[name]
        return name
    for a, _, b in relations:
        group_of[find(a)] = find(b)
    groups = {}
    for a, _, b in relations:
        groups.setdefault(find(a), set()).update([a, b])
    result = []
    for members in sorted(groups.values(), key=lambda members: (-len(members), sorted(members))):
        lines = ["classDiagram"]
        for module, found in modules.items():
            inside = [entry for entry in found if entry[0] in members]
            if inside:
                lines.append(f"    namespace {module} {{")
                lines += [f"        class {name}" for name, _, _, _ in inside]
                lines.append("    }")
        for found in modules.values():
            for name, kind, derives, _ in found:
                stereotype = derives[0] if derives else ("enum" if kind == "enum" else None)
                if stereotype and name in members:
                    lines.append(f"    <<{stereotype}>> {name}")
        lines += sorted(f"    {a} {arrow} {b}" for a, arrow, b in relations if a in members)
        # Clicking a class shows its documentation
        lines += [
            f'    click {name} href "{documentation_of(modules, name)}"'
            for name in sorted(members) if name in names
        ]
        result.append("\n".join(lines))
    related = set().union(*groups.values()) if groups else set()
    unrelated = [(name, documentation_of(modules, name)) for name in sorted(names - related)]
    return result, unrelated, sorted(modules)


def main():
    path = "docs/documentation.md"
    text = open(path).read()
    before = text.split(START)[0]
    after = text.split(END)[1]
    found, unrelated, modules = diagrams()
    parts = [f"```mermaid\n{diagram}\n```" for diagram in found]
    parts.append("Types that are not related to other types: "
                 + ", ".join(f"[`{name}`]({url})" for name, url in unrelated) + ".")
    parts.append("Modules: " + ", ".join(f"[`{module}`]({CODE}{module}/index.html)" for module in modules) + ".")
    text = f"{before}{START}\n\n" + "\n\n".join(parts) + f"\n\n{END}{after}"
    with open(path, "w") as file:
        file.write(text)


if __name__ == "__main__":
    main()

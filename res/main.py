if __name__ == "__main__":
    from os import environ
    from runpy import run_path
    from inspect import isfunction

    SCRIPT = environ["BUILDPY_SCRIPT"]
    OUTPUT = environ["BUILDPY_OUTPUT"]

    generated_code = "\n\n".join(
        f"#[macro_use]\npub mod {name.removesuffix('_')!s} {{ {generate()!s} }}"
        for (name, generate) in run_path(SCRIPT).items()
        if isfunction(generate) and not name.startswith("_")
    )

    with open(OUTPUT, "w", encoding="utf-8", newline="\n", errors="strict") as f:
        f.write(generated_code)

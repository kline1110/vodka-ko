#!/usr/bin/env python3
"""VODKA F10 menu Korean patch: applies the patch to an upstream VODKA source tree.

Usage: python apply_ko.py <path to vodka source root>
Anchored on text, not line numbers, so it keeps working on later versions as
long as the few places it touches stay the same. Fails loudly otherwise.
"""
import os, re, shutil, sys

HERE = os.path.dirname(os.path.abspath(__file__))
MARK = "KO-PATCH"

def fail(msg):
    print("apply_ko: FAILED: " + msg)
    sys.exit(1)

def edit(path, fn):
    with open(path, encoding="utf-8", newline="") as f:
        text = f.read()
    if MARK in text:
        print("apply_ko: already patched: " + path)
        return
    new = fn(text)
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("apply_ko: patched " + path)

def sub1(text, pattern, repl, what):
    new, n = re.subn(pattern, repl, text, count=1, flags=re.S)
    if n != 1:
        fail("anchor not found: " + what)
    return new

def main():
    if len(sys.argv) != 2:
        fail("usage: apply_ko.py <vodka source root>")
    root = sys.argv[1]
    if os.path.isfile(os.path.join(root, "crates", "larp-overlay", "src", "text.rs")):
        sys.path.insert(0, os.path.join(HERE, "v8"))
        import apply_overlay
        apply_overlay.apply(root)
        print("apply_ko: done (0.8+ overlay)")
        return
    gpu = os.path.join(root, "crates", "larp-gpu", "src")
    overlay = os.path.join(gpu, "overlay.rs")
    menu = os.path.join(root, "crates", "larp-hle", "src", "settings", "menu.rs")
    for p in (overlay, menu):
        if not os.path.isfile(p):
            fail("missing " + p)
    os.makedirs(os.path.join(gpu, "overlay"), exist_ok=True)
    for name in ("ko.rs", "ko_glyphs.bin"):
        shutil.copyfile(os.path.join(HERE, name), os.path.join(gpu, "overlay", name))

    def patch_overlay(t):
        t = sub1(t, r"(\r?\n)mod font;(\r?\n)", lambda m: m.group(1) + "mod font;" + m.group(2) + "/// " + MARK + ": Korean text and glyphs." + m.group(2) + "pub mod ko;" + m.group(2), "mod font;")
        # The text loop of `raster`: advance two columns for a Hangul syllable
        # and draw it with the Korean glyphs.
        pat = (r"for \(i, c\) in text\.chars\(\)\.enumerate\(\) \{\s*"
               r"let column = column \+ i as u32 \* big;\s*"
               r"if column \+ big > u32::from\(panel\.columns\) \{\s*break;\s*\}\s*"
               r"if c == ' ' \{\s*continue;\s*\}\s*"
               r"let glyph = font::glyph\(c\);")
        repl = (
            "// " + MARK + ": Hangul takes two columns.\n"
            "        let mut cells = 0u32;\n"
            "        for c in text.chars() {\n"
            "            let wide = ko::wide(c);\n"
            "            let span = if wide { 2 } else { 1 };\n"
            "            let column = column + cells * big;\n"
            "            cells += span;\n"
            "            if column + span * big > u32::from(panel.columns) {\n"
            "                break;\n"
            "            }\n"
            "            if c == ' ' {\n"
            "                continue;\n"
            "            }\n"
            "            if wide {\n"
            "                let left = look.margin + column * CELL_W + big;\n"
            "                ko::draw(\n"
            "                    c,\n"
            "                    &mut pixels,\n"
            "                    width,\n"
            "                    px(left),\n"
            "                    px(top.saturating_sub(ko::RISE * big)),\n"
            "                    px(left + ko::BOX_W * big).min(width),\n"
            "                    px(top.saturating_sub(ko::RISE * big) + ko::BOX_H * big).min(height),\n"
            "                    look.scale * big as f32,\n"
            "                    colour,\n"
            "                );\n"
            "                continue;\n"
            "            }\n"
            "            let glyph = font::glyph(c);")
        return sub1(t, pat, lambda m: repl, "raster text loop")
    edit(overlay, patch_overlay)

    def patch_menu(t):
        t = sub1(t,
                 r"fn wrap\(text: &str, width: usize\) -> Vec<String> \{\s*let mut lines = vec!\[String::new\(\)\];",
                 lambda m: ("fn wrap(text: &str, width: usize) -> Vec<String> {\n"
                            "    // " + MARK + ": Korean text, Hangul two columns wide.\n"
                            "    let text = &larp_gpu::overlay::ko::tr(text);\n"
                            "    let cols = larp_gpu::overlay::ko::width;\n"
                            "    let mut lines = vec![String::new()];"),
                 "fn wrap")
        t = sub1(t, r"if !line\.is_empty\(\) && line\.len\(\) \+ 1 \+ word\.len\(\) > width \{",
                 lambda m: "if !line.is_empty() && cols(line) + 1 + cols(word) > width {", "wrap width test")
        t = sub1(t, r"Span \{ column, text: text\.into\(\), tone \}",
                 lambda m: "Span { column, text: larp_gpu::overlay::ko::tr(&text.into()), tone }", "fn span")
        return t
    edit(menu, patch_menu)
    print("apply_ko: done")


main()

"""Korean patch for VODKA 0.8+ (larp-overlay crate with TTF text)."""
import os, re, shutil, sys

MARK = "KO-PATCH"
HERE = os.path.dirname(os.path.abspath(__file__))

def fail(msg):
    print("apply_ko: FAILED: " + msg)
    sys.exit(1)

def sub1(text, pattern, repl, what):
    new, n = re.subn(pattern, repl, text, count=1, flags=re.S)
    if n != 1:
        fail("anchor not found: " + what)
    return new

def apply(root):
    crate = os.path.join(root, "crates", "larp-overlay")
    src = os.path.join(crate, "src")
    text_rs = os.path.join(src, "text.rs")
    lib_rs = os.path.join(src, "lib.rs")
    assets = os.path.join(crate, "assets")
    for name in ("ko-Medium.otf", "ko-Bold.otf"):
        shutil.copyfile(os.path.join(HERE, name), os.path.join(assets, name))
    shutil.copyfile(os.path.join(HERE, "ko.rs"), os.path.join(src, "ko.rs"))

    with open(lib_rs, encoding="utf-8", newline="") as f:
        lib = f.read()
    if MARK not in lib:
        lib = sub1(lib, r"(\r?\n)pub mod canvas;", lambda m: m.group(1) + "/// " + MARK + ": Korean text." + m.group(1) + "pub mod ko;" + m.group(1) + "pub mod canvas;", "pub mod canvas;")
        with open(lib_rs, "w", encoding="utf-8", newline="") as f:
            f.write(lib)

    with open(text_rs, encoding="utf-8", newline="") as f:
        t = f.read()
    if MARK in t:
        print("apply_ko: already patched " + text_rs)
        return
    # Korean fallback fonts, after Face::font.
    t = sub1(t, r"(        &FONTS\[self as usize\]\s*\}\s*\})",
             lambda m: m.group(1) + '''

// KO-PATCH: Hangul the Archivo fonts lack comes from a Noto Sans CJK KR
// subset (SIL OFL), drawn a little smaller to sit with Archivo's capitals.
const KO_SCALE: f32 = 0.9;

fn ko_font(face: Face) -> &'static FontRef<'static> {
    static KO: LazyLock<[FontRef<'static>; 2]> = LazyLock::new(|| {
        [
            FontRef::try_from_slice(include_bytes!("../assets/ko-Medium.otf")).expect("embedded Korean font"),
            FontRef::try_from_slice(include_bytes!("../assets/ko-Bold.otf")).expect("embedded Korean font"),
        ]
    });
    match face {
        Face::Regular | Face::SemiBold => &KO[0],
        _ => &KO[1],
    }
}''', "Face::font end")
    t = sub1(t, r"enum Mark \{\s*Glyph\(GlyphId\),", "enum Mark {\n    Glyph(GlyphId, bool),", "enum Mark")
    t = sub1(t, r"(struct Pen \{\s*font: &'static FontRef<'static>,)",
             lambda m: m.group(1) + "\n    face: Face,\n    ko: bool,", "struct Pen")
    t = sub1(t, r"(Self \{\s*font: style\.face\.font\(\),)",
             lambda m: m.group(1) + "\n            face: style.face,\n            ko: false,", "Pen::new")
    t = sub1(t,
             r"let mut id = self\.font\.glyph_id\(c\);\s*if id\.0 == 0 \{\s*id = self\.font\.glyph_id\('\?'\);\s*\}\s*"
             r"if let Some\(previous\) = self\.previous\.replace\(id\) \{\s*self\.advance \+= self\.font\.kern_unscaled\(previous, id\) \+ self\.tracking;\s*\}\s*"
             r"let x = self\.width\(\);\s*self\.advance \+= self\.font\.h_advance_unscaled\(id\);\s*\(Mark::Glyph\(id\), x\)",
             lambda m: '''let mut id = self.font.glyph_id(c);
        let mut ko = false;
        if id.0 == 0 {
            let k = ko_font(self.face).glyph_id(c);
            if k.0 != 0 {
                id = k;
                ko = true;
            } else {
                id = self.font.glyph_id('?');
            }
        }
        let was_ko = std::mem::replace(&mut self.ko, ko);
        if let Some(previous) = self.previous.replace(id) {
            let kern = if ko || was_ko { 0.0 } else { self.font.kern_unscaled(previous, id) };
            self.advance += kern + self.tracking;
        }
        let x = self.width();
        self.advance += if ko { ko_font(self.face).h_advance_unscaled(id) * KO_SCALE } else { self.font.h_advance_unscaled(id) };
        (Mark::Glyph(id, ko), x)''', "Pen::push")
    t = sub1(t, r"(struct Key \{\s*face: Face,\s*size_bits: u32,\s*glyph: GlyphId,\s*quarter: u8,)",
             lambda m: m.group(1) + "\n    ko: bool,", "struct Key")
    t = sub1(t, r"let font = key\.face\.font\(\);\s*// ab_glyph's scale is ascent minus descent, not the em size\.\s*let scale = f32::from_bits\(key\.size_bits\) \* font\.height_unscaled\(\) / EM;",
             lambda m: '''let font = if key.ko { ko_font(key.face) } else { key.face.font() };
        // ab_glyph's scale is ascent minus descent, not the em size.
        let scale = f32::from_bits(key.size_bits) * font.height_unscaled() / EM * if key.ko { KO_SCALE } else { 1.0 };''', "Mask::rasterize")
    t = sub1(t, r"Mark::Glyph\(glyph\) => \{(.*?)quarter: quarters\.rem_euclid\(4\) as u8,",
             lambda m: "Mark::Glyph(glyph, ko) => {" + m.group(1) + "quarter: quarters.rem_euclid(4) as u8,\n                        ko,", "draw Mark::Glyph")
    with open(text_rs, "w", encoding="utf-8", newline="") as f:
        f.write(t)

    settings_rs = os.path.join(src, "settings.rs")
    with open(settings_rs, encoding="utf-8", newline="") as f:
        s = f.read()
    if MARK not in s:
        # Every view the panel draws or measures is the Korean one.
        s = sub1(s, r"draw::panel\(self, ", lambda m: "draw::panel(&crate::ko::view(self), /* KO-PATCH */ ", "draw::panel")
        s = sub1(s, r"layout::target\(self, at\)", lambda m: "layout::target(&crate::ko::view(self), at)", "layout::target")
        s, n = re.subn(r"layout::List::new\(self\)", "layout::List::new(&crate::ko::view(self))", s)
        if n < 1:
            fail("anchor not found: layout::List::new")
        s = sub1(s, r"match self\.rows\.get\(row\) \{", lambda m: "match crate::ko::view(self).rows.get(row) {", "slider_fraction")
        with open(settings_rs, "w", encoding="utf-8", newline="") as f:
            f.write(s)
    print("apply_ko: patched " + text_rs)

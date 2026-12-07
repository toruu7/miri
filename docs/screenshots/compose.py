"""Compose README screenshot sheets from frames rendered by the pet-render example.

    cargo run -p pet-render --example screenshots --release
    python docs/screenshots/compose.py          # needs Pillow, Segoe UI (Windows)
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "target" / "screenshots"
OUT = ROOT / "docs" / "screenshots"
BG, CARD, BORDER = (16, 19, 27), (28, 33, 46), (52, 61, 82)
TITLE, SUB = (242, 244, 248), (150, 158, 176)
FT = ImageFont.truetype("C:/Windows/Fonts/seguisb.ttf", 17)
FS = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 13)
CW, CH, GAP, MARGIN = 378, 318, 20, 24
CROP = (60, 58, 500, 428)  # one crop for every frame keeps all cats at the same scale


def sheet(cards, name, cols=3):
    rows = (len(cards) + cols - 1) // cols
    w = MARGIN * 2 + cols * CW + (cols - 1) * GAP
    h = MARGIN * 2 + rows * CH + (rows - 1) * GAP
    out = Image.new("RGBA", (w, h), BG + (255,))
    d = ImageDraw.Draw(out)
    for i, (frame, title, sub) in enumerate(cards):
        x = MARGIN + (i % cols) * (CW + GAP)
        y = MARGIN + (i // cols) * (CH + GAP)
        d.rounded_rectangle((x, y, x + CW, y + CH), radius=10, fill=CARD, outline=BORDER, width=1)
        im = Image.open(SRC / f"{frame}.png").convert("RGBA").crop(CROP)
        ih = 238
        iw = round(im.width * ih / im.height)
        out.alpha_composite(im.resize((iw, ih), Image.LANCZOS), (x + (CW - iw) // 2, y + 12))
        d.text((x + 17, y + CH - 58), title, font=FT, fill=TITLE)
        d.text((x + 17, y + CH - 33), sub, font=FS, fill=SUB)
    out.convert("RGB").save(OUT / name, optimize=True)


sheet([
    ("b_groom", "Idle Grooming", "Paw licks, tail & ear flicks while you pause"),
    ("b_hunt", "Hunting Instinct", "Fast mouse sweeps dilate pupils & perk ears"),
    ("b_stalk", "Stalk & Pounce", "Linger the cursor nearby, then click"),
    ("b_slowblink", "Slow Blink", 'Rest the pointer on its head: "I trust you"'),
    ("b_greet", "Unlock Greeting", "Happy eyes & a heart when you come back"),
    ("b_break", "Break Reminder (opt-in)", "A gentle nudge after a long typing streak"),
], "behaviors.png")

sheet([
    ("a_bow", "Bow", "Sakura"),
    ("a_bell", "Bell Collar", "Ginger Tabby"),
    ("a_scarf", "Scarf", "Siamese"),
    ("a_beanie", "Beanie", "Russian Blue"),
    ("a_witch", "Seasonal", "Midnight in October: witch hat"),
    ("a_crown", "Flower Crown", "Calico"),
], "accessories.png")

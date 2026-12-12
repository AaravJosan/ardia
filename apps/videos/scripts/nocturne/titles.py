import io
import json
from pathlib import Path

faces = json.loads(Path("src/design/system.json").read_text())["faces"]

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image, ImageDraw, ImageFont


def font(name, size, **axes):
    face = TTFont("public/" + faces[name]["file"])
    instantiateVariableFont(face, axes, inplace=True)
    face.flavor = None
    buffer = io.BytesIO()
    face.save(buffer)
    buffer.seek(0)
    return ImageFont.truetype(buffer, size)


captions = [
    (236, ["Ardia", "Nightly"]),
    (146, ["One site.", "Two accounts."]),
    (164, ["Tab previews", "match your", "theme."]),
    (152, ["Hover for the", "bookmark", "button."]),
    (150, ["One shared", "sign-in."]),
    (150, ["Separate", "sign-ins."]),
    (156, ["Dark tab", "previews."]),
    (149, ["Previews in", "your theme."]),
]
atlas = Image.new("L", (1440, 5120))
draw = ImageDraw.Draw(atlas)
for row, (size, lines) in enumerate(captions):
    face = font("sans", size, wght=520, opsz=32)
    for index, line in enumerate(lines):
        if draw.textlength(line, face) > 1000:
            raise ValueError(f"Caption extends into the browser: {line}")
        y = row * 640 + 320 + (index - (len(lines) - 1) * .5) * size * .99
        draw.text((16, y), line, font=face, fill=255, anchor="lm")
draw.text((23, 595), "0.2.51-nightly.6", font=font("mono", 51, wght=450), anchor="lm", fill=255)
for row in range(4, 8):
    label = "Before   nightly.5" if row % 2 == 0 else "After   nightly.6"
    draw.text((21, 535 + row * 640), label, font=font("mono", 59, wght=500), anchor="lm", fill=255)
atlas.convert("RGB").save("public/nocturne/titles.png")

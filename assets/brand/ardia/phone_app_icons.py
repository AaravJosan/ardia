#!/usr/bin/env python3
import argparse
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageChops, ImageColor, ImageFilter, ImageOps, ImageStat

ROOT = Path(__file__).resolve().parents[3]
MAC = ROOT / "crates/ardia-app/resources"
PHONE = ROOT / "apps/phone"
IOS = PHONE / "ios/App/Assets.xcassets"
RES = PHONE / "android/app/src/main/res"
SOURCE = Path(__file__).parent / "source"
ICTOOL = Path("/Applications/Xcode.app/Contents/Applications/Icon Composer.app/Contents/Executables/ictool")
PARTS = ("back", "front", "sun")
SUN = "FCE093 EAB347"
PALETTES = {
    "default": ("F3F8FD DEEAF6", "DFEDFA 91B9D9", "225266 0E2733", SUN),
    "midnight": ("263B54 0B1425", "B2CFEC 628ABA", "5780A8 203C60", "FFDF9A F4AF4D"),
    "daylight": ("FFFDF7 F6EAE0", "FFE1B7 DBAC98", "956478 4B3B55", "FFD681 F28747"),
    "plum": ("EBCDDC A77499", "FFE5F0 C591BB", "804F79 392540", "FFE6AD F6B477"),
    "ocean": ("A8D9EF 4478BA", "D0F4FF 7FB9DB", "235C92 102E58", "FFE8AC F4BD61"),
    "mono": ("FAFAFA DEE1E4", "D2D6D9 92999E", "4D5358 191C20", "D1D4D7 A6A9AE"),
    "noir": ("333438 0D0F13", "EEEEEF ADAFB3", "83868B 43454A", "FFFFFF D9DCDE"),
}


def gradient(colors, height=1024):
    top, bottom = colors.split()
    ramp = Image.linear_gradient("L").resize((1, height))
    return ImageOps.colorize(ramp, "#" + top, "#" + bottom).resize((1024, height))


def layer(part, colors, flat=False):
    mask = Image.open(MAC / f"AppIcon.icon/Assets/{part}-light.png").getchannel("A")
    _, y, _, end = mask.getbbox()
    fill = gradient(colors, end - y)
    if flat:
        fill = Image.new("RGB", fill.size, fill.getpixel((0, fill.height // 2)))
    image = Image.new("RGBA", mask.size)
    image.paste(fill, (0, y))
    image.putalpha(mask)
    return image


def glass(name, plate, parts):
    if name == "default":
        return Image.open(SOURCE / "app-icon.png").convert("RGBA")
    with tempfile.TemporaryDirectory() as tmp:
        icon = Path(tmp) / "Ardia.icon"
        shutil.copytree(MAC / "AppIcon.icon", icon)
        config = icon / "icon.json"
        doc = json.loads(config.read_text())
        doc["fill-specializations"][0]["value"]["linear-gradient"] = [
            "srgb:" + ",".join(f"{v / 255:.5f}" for v in ImageColor.getrgb("#" + color)) + ",1.00000"
            for color in plate.split()
        ]
        config.write_text(json.dumps(doc))
        for part, image in zip(PARTS, parts):
            image.save(icon / f"Assets/{part}-light.png")
        output = Path(tmp) / "tile.png"
        subprocess.run([ICTOOL, icon, "--export-image", "--output-file", output, "--platform", "iOS",
                        "--rendition", "Default", "--width", "1024", "--height", "1024", "--scale", "1",
                        "--design-generation", "26"], check=True, stdout=subprocess.DEVNULL)
        return Image.open(output).convert("RGBA")


def mac_icon(tile, size):
    side = round(size * 412 / 512)
    pos = (size - side) // 2
    face = tile.resize((side, side), Image.Resampling.LANCZOS)
    shadow = Image.new("L", (size, size))
    shadow.paste(face.getchannel("A"), (pos, pos + round(3 * size / 512)))
    image = Image.new("RGBA", shadow.size)
    image.putalpha(shadow.filter(ImageFilter.GaussianBlur(7 * size / 512)).point(lambda a: a * .30))
    image.alpha_composite(face, (pos, pos))
    return image


def silhouette(parts):
    back, front, sun = [image.getchannel("A") for image in parts]
    seam = front.filter(ImageFilter.MaxFilter(65))
    glyph = Image.new("RGBA", back.size)
    glyph.putalpha(ImageChops.lighter(ImageChops.subtract(back, seam), ImageChops.lighter(front, sun)))
    return glyph


def adaptive_layer(foreground):
    image = Image.new("RGBA", (432, 432))
    image.paste(foreground.resize((260, 260), Image.Resampling.LANCZOS), (86, 86))
    return image


def android(name, plate, foreground, parts):
    resource = name.replace("-", "_")
    bitmaps = RES / "drawable-xxxhdpi"
    filename = "ic_launcher_foreground" if name == "default" else f"ic_launcher_{resource}_foreground"
    adaptive_layer(foreground).save(bitmaps / f"{filename}.webp", lossless=True, method=6)
    if name == "default":
        return
    if name == "default-flat":
        adaptive_layer(silhouette(parts)).save(bitmaps / "ic_launcher_minimal_monochrome.webp", lossless=True, method=6)
    if name.endswith("-flat") and name != "default-flat":
        return
    top, bottom = plate.split()
    (RES / f"drawable/ic_launcher_{resource}_background.xml").write_text(f'''<vector xmlns:android="http://schemas.android.com/apk/res/android" xmlns:aapt="http://schemas.android.com/aapt" android:width="108dp" android:height="108dp" android:viewportWidth="108" android:viewportHeight="108">
    <path android:pathData="M0,0 H108 V108 H0 Z">
        <aapt:attr name="android:fillColor"><gradient android:type="linear" android:startX="0" android:startY="18" android:endX="0" android:endY="90" android:startColor="#FF{top}" android:endColor="#FF{bottom}" /></aapt:attr>
    </path>
</vector>
''')


def write_choice(name, palette, flat):
    plate, *colors = palette
    parts = [layer(part, color, flat) for part, color in zip(PARTS, colors)]
    foreground = Image.new("RGBA", (1024, 1024))
    for part in parts:
        foreground.alpha_composite(part)
    square = gradient(plate)
    if flat:
        name += "-flat"
        square.paste(foreground, mask=foreground)
        tile = square.convert("RGBA")
        tile.putalpha(Image.open(SOURCE / "app-icon.png").getchannel("A"))
    else:
        tile = glass(name, plate, parts)
        square.paste(tile, mask=tile)
        mask = foreground.getchannel("A")
        foreground = square.convert("RGBA")
        foreground.putalpha(mask)
    android(name, plate, foreground, parts)
    preview = square.resize((240, 240), Image.Resampling.LANCZOS)
    preview.save(PHONE / f"assets/appIcons/{name}.png")
    if name == "default":
        picture = square.resize((360, 360), Image.Resampling.LANCZOS)
        picture.save(PHONE / "assets/appIconPreview.png")
        picture.save(IOS / "AppIconPreview.imageset/AppIconPreview.png")
        return
    mac_icon(tile, 512).save(MAC / f"app-icons/{name}.png")
    square.save(IOS / f"AppIcon-{name}.appiconset/icon.png")
    preview.save(IOS / f"AppIconPreview-{name}.imageset/AppIconPreview-{name}.png")


def report(name):
    path = MAC / ("AppIcon.appiconset/icon_512x512_1x.png" if name == "default" else f"app-icons/{name}.png")
    tile = Image.open(path).convert("RGB").crop((50, 50, 462, 462)).resize((240, 240), Image.Resampling.LANCZOS)
    preview = Image.open(PHONE / f"assets/appIcons/{name}.png")
    diff = ImageChops.difference(tile, preview).crop((24, 24, 216, 216))
    print(f"{name:14s} maximum channel RMS {max(ImageStat.Stat(diff).rms):.2f} / 255")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--report", action="store_true")
    args = parser.parse_args()
    for flat in (False, True):
        for name, palette in PALETTES.items():
            if not args.report:
                write_choice(name, palette, flat)
            report(name + "-flat" if flat else name)

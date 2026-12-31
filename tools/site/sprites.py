"""Cuts the art of the landing page out of the atlases of the game.

Run it from the project folder, after `tools/atlas`, when the art changes:

    python3 tools/site/sprites.py

It needs Pillow. It writes into `site/public/assets`: one sheet for what moves
(`sprites.png`, with its frames in `site/src/sprites.json`), the grounds, the
borders between a zone and the next, the still pictures, the large sword to
engrave (`blade.png`, drawn here: no weapon of the game is large enough to hold a
word), and the icons of the
wiki (`icons.png`, with their places by catalog key in `site/src/icons.json`).
"""

import json
import random
import re
import shutil
from pathlib import Path

from PIL import Image

ATLAS = Path("apps/client/assets/atlas")
FRAMES = Path("crates/client/src/render/frames.rs")
# What only the site uses: the game has other letters and frames.
OWN = Path("tools/site/assets")
CONTENT = Path("crates/content/src")
OUT = Path("site/public/assets")
SRC = Path("site/src")

TILE = (48, 24)
VIEW = 63
MEADOW, FOREST, ROCKS, ASH, ARENA, CITY = 0, 1, 2, 3, 8, 10

SHEETS = {
    "BODIES": "characters",
    "CRAFTERS": "characters",
    "DRAGON": "dragon",
    "WEAPONS": "weapons",
    "MOUNTS": "mounts",
    "HEART": "dungeons",
    "GREAT_MOTH": "dungeons",
    "PORTALS": "dungeons",
}
EFFECTS = (
    "ARROWS FLAMES CIRCLES EXPLOSION IMPACTS SPARKS DUST CLICK"
).split()
ICONS = "SPELL_ICONS STATUS_ICONS ITEM_ICONS GOLD_ICON".split()
# How much larger the game draws them: `TIMES` in `tools/atlas/src/smooth.rs`.
ICON_TIMES = 6


def read_tables():
    text = FRAMES.read_text()
    tables = {}
    for name, body in re.findall(r"pub static (\w+): [^=]+= \[\n(.*?)\n\];", text, re.S):
        rows = [
            [tuple(map(int, f.split(","))) for f in re.findall(r"f\(([^)]*)\)", row)]
            for row in re.findall(r"    \[\n(.*?)\n    \]", body, re.S)
        ]
        tables[name] = rows
    lookups = {}
    for kind, name, table, a, b in re.findall(
        r"(\w+)::(\w+) => (?:Some\()?&(\w+)\[(\d+)\](?:\[(\d+)\])?", text
    ):
        lookups[(kind, name, table)] = (int(a), int(b or 0))
    return tables, lookups


TABLES, LOOKUPS = read_tables()
IMAGES = {}


def cut(table, row, index):
    """A picture and the point of it that stands on the ground."""
    if table in ICONS:
        sheet = "icons"
    else:
        sheet = SHEETS.get(table, "effects" if table in EFFECTS else "environment")
    if sheet not in IMAGES:
        IMAGES[sheet] = Image.open(ATLAS / f"{sheet}.png").convert("RGBA")
    x, y, w, h, ax, ay = TABLES[table][row][index]
    picture = IMAGES[sheet].crop((x, y, x + w, y + h))
    if table in ICONS:
        # The site is still made of pixels.
        picture = picture.resize((w // ICON_TIMES, h // ICON_TIMES), Image.Resampling.NEAREST)
    return picture, ax, ay


def icon(kind, name, table):
    row, index = LOOKUPS[(kind, name, table)]
    return cut(table, row, index)[0]


# What moves -----------------------------------------------------------------

moving = {}


def strip(name, table, row, frames):
    moving[name] = [cut(table, row, index) for index in frames]


def body(name, row, weapon=None, views=range(5), clips=range(0, 49)):
    """A character in some directions, and its weapon with the same frames."""
    for view in views:
        strip(f"{name}{view}", "BODIES", row, [view * VIEW + i for i in clips])
        if weapon:
            strip(f"{weapon}{view}", "WEAPONS", weapon_row(weapon), [view * VIEW + i for i in clips])


def weapon_row(name):
    return LOOKUPS[("ItemId", name, "WEAPONS")][0]


HERO = [*range(0, 14), *range(27, 33), 40, 41, *range(42, 49)]
body("hero", 0, "RunicLongbow", clips=HERO)

# The weapons of the armoury, only from the side: standing and striking.
ARMOURY = {
    "RunicSabre": "Slash",
    "RunicFlamberge": "Slash",
    "RunicRecurve": "Shoot",
    "RunicLongbow": "Shoot",
    "RunicCrook": "Cast",
    "RunicRod": "Cast",
}
BLOWS = {"Slash": range(14, 21), "Shoot": range(27, 33), "Cast": range(33, 40)}
for weapon, blow in ARMOURY.items():
    clips = [VIEW + i for i in [*range(6), *BLOWS[blow]]]
    strip(f"arm{weapon}", "WEAPONS", weapon_row(weapon), clips)
for name, blow in BLOWS.items():
    strip(f"armBody{name}", "BODIES", 0, [VIEW + i for i in [*range(6), *blow]])

for view in range(5):
    strip(f"dragon{view}", "DRAGON", view, [*range(6), *range(14, 30), *range(38, 55)])

strip("arrow", "ARROWS", 0, range(16))
strip("flame", "FLAMES", 0, range(8))
strip("ring", "CIRCLES", 0, range(4))
strip("boom", "EXPLOSION", 0, range(8))
strip("click", "CLICK", 0, range(5))
strip("chest", "CHEST", 0, range(5))
strip("pebbles", "PROPS", 13, range(4))
strip("bones", "PROPS", 14, range(4))
strip("dead", "PROPS", 3, range(4))
strip("boulder", "PROPS", 4, range(4))
strip("arena", "TILES", ARENA, range(4))
strip("ash", "TILES", ASH, range(4))
for name, row in (("Dead", 0), ("Light", 2), ("Masks", 4)):
    strip(f"portal{name}", "PORTALS", row, range(8))
strip("heart", "HEART", 0, range(6))
strip("moth", "GREAT_MOTH", 0, range(6))
faceless = LOOKUPS[("ActorKind", "Faceless", "BODIES")][0]
strip("faceless", "BODIES", faceless, range(6))
# Who stands in the circle of the engraved word, seen from the side.
goblin = LOOKUPS[("ActorKind", "Goblin", "BODIES")][0]
strip("goblin", "BODIES", goblin, [VIEW + i for i in range(6)])
for name, row in (("horse", 0), ("wolf", 1), ("cub", 2)):
    strip(name, "MOUNTS", row, [45 + i for i in range(6)])
for name, row in (("bruna", 0), ("tullio", 6)):
    strip(name, "CRAFTERS", row, range(6))


def indexed(image):
    """The same picture with a palette: half the weight, not a color less."""
    colors = {}
    pixels = bytes(colors.setdefault(c, len(colors)) for c in image.getdata())
    small = Image.frombytes("P", image.size, pixels)
    small.putpalette([part for color in colors for part in color[:3]])
    small.info["transparency"] = bytes(color[3] for color in colors)
    return small


def pack(items, width):
    """Shelves, from the tallest picture to the lowest. Equal ones are kept once."""
    places, unique = {}, {}
    for frames in items.values():
        for picture, _, _ in frames:
            unique.setdefault((picture.size, picture.tobytes()), picture)
    x = y = tall = 0
    order = sorted(unique.items(), key=lambda it: (-it[0][0][1], -it[0][0][0]))
    for key, picture in order:
        w, h = picture.size
        if x + w > width:
            x, y, tall = 0, y + tall + 1, 0
        places[key] = (x, y)
        x += w + 1
        tall = max(tall, h)
    sheet = Image.new("RGBA", (width, y + tall))
    for key, picture in order:
        sheet.paste(picture, places[key])
    table = {
        name: [
            [*places[(picture.size, picture.tobytes())], *picture.size, ax, ay]
            for picture, ax, ay in frames
        ]
        for name, frames in items.items()
    }
    return sheet, table


# The sword to engrave -------------------------------------------------------

STEEL = ("383054", "5b5a7c", "8487a6", "b4bcd0", "e8f0f4")
BRASS = ("6d3f30", "b8642c", "ffb52d", "fff0a0")
LEATHER = ("4a2438", "7a3238", "a84a3c")
NIGHT = "211933"


def sword():
    """It lies with the point on the right. The word goes on its flat side."""
    w, h, mid = 188, 44, 22
    image = Image.new("RGBA", (w, h))
    rng = random.Random(12)

    def put(x, y, color):
        if 0 <= x < w and 0 <= y < h:
            image.putpixel((x, y), (*bytes.fromhex(color), 255))

    for x in range(47, 186):
        half = 10 - (x - 47) // 60 if x < 164 else round((186 - x) * 0.4)
        for y in range(-half, half + 1):
            q = 3 if y < -half * 0.45 else 1 if y > half * 0.5 else 2
            if abs(y) == half:
                q = 4 if y < 0 else 0
            # Short streaks of light on the upper bevel.
            if q == 3 and x % 3 == 0 and rng.random() > 0.7:
                for long in range(3):
                    put(x + long, mid + y, STEEL[4])
                continue
            if image.getpixel((x, mid + y))[3] == 0:
                put(x, mid + y, STEEL[q])
    for y in range(-19, 20):  # the guard
        bend = y * y // 90
        for x in range(39 + bend, 47 + bend):
            q = 0 if x == 46 + bend or abs(y) == 19 else 2 if x < 42 + bend else 1
            put(x, mid + y, BRASS[3 if q == 2 and y < -8 else q])
    for x in range(11, 40):  # the grip, bound in leather
        for y in range(-4, 5):
            band = (x + y) % 6
            put(x, mid + y, LEATHER[0 if band < 2 or y > 2 else 2 if y < -1 else 1])
    for y in range(-7, 8):  # the pommel
        for x in range(-7, 8):
            far = x * x + y * y
            if far <= 50:
                put(8 + x, mid + y, BRASS[0 if far > 38 and y > 0 else 3 if x + y < -5 else 2 if x + y < 1 else 1])
    solid = {(x, y) for x in range(w) for y in range(h) if image.getpixel((x, y))[3]}
    for x, y in solid:
        for dx, dy in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            if (x + dx, y + dy) not in solid:
                put(x + dx, y + dy, NIGHT)
    return image


# The icons of the wiki ------------------------------------------------------


def catalog(folder, *attributes):
    """The key and the struct name of every entry, as the build of the game reads them."""
    found = {}
    start = re.compile(rf"^#\[(?:{'|'.join(attributes)})\(", re.M)
    for path in sorted((CONTENT / folder).rglob("*.rs")):
        text = path.read_text()
        for match in start.finditer(text):
            rest = text[match.start() :]
            key = re.search(r'\bkey = "([^"]+)"', rest)
            struct = re.search(r"^pub struct (\w+)", rest, re.M)
            if not key or not struct or key.start() > struct.start():
                raise SystemExit(f"{path}: an entry without a key or a struct")
            found[key[1]] = struct[1]
    if not found:
        raise SystemExit(f"no entries in {CONTENT / folder}")
    return found


GIANTS = dict(re.findall(r"ActorKind::(\w+) => Some\(&(\w+)\)", FRAMES.read_text()))


def still(name):
    """One figure of an actor, facing the viewer."""
    if name in GIANTS:
        return cut(GIANTS[name], 0, 0)[0]
    row, _ = LOOKUPS[("ActorKind", name, "BODIES")]
    return cut("BODIES", row, 0)[0]


def icons():
    pictures = {
        "items": (
            catalog("items", "item", "material", "tool", "consumable"),
            lambda name: icon("ItemId", name, "ITEM_ICONS"),
        ),
        "spells": (catalog("spells", "spell"), lambda name: icon("SpellId", name, "SPELL_ICONS")),
        "statuses": (
            catalog("statuses", "buff", "debuff"),
            lambda name: icon("StatusId", name, "STATUS_ICONS"),
        ),
        "actors": (catalog("actors", "player", "enemy"), still),
        "npcs": (
            catalog("npcs", "npc"),
            lambda name: cut("CRAFTERS", LOOKUPS[("NpcId", name, "CRAFTERS")][0], 0)[0],
        ),
    }
    wanted = {}
    for kind, (entries, picture) in pictures.items():
        for key, name in entries.items():
            try:
                image = picture(name)
            except (KeyError, IndexError):
                raise SystemExit(f"no picture for the {kind} entry `{key}` ({name})")
            if not image.getbbox():
                raise SystemExit(f"empty picture for the {kind} entry `{key}` ({name})")
            wanted[(kind, key)] = [(image, 0, 0)]
    sheet, places = pack(wanted, 1024)
    table = {"size": list(sheet.size)}
    for (kind, key), [place] in sorted(places.items()):
        table.setdefault(kind, {})[key] = place[:4]
    # A palette only holds 256 colors.
    if len(set(sheet.getdata())) <= 256:
        sheet = indexed(sheet)
    sheet.save(OUT / "icons.png", optimize=True)
    (SRC / "icons.json").write_text(json.dumps(table, separators=(",", ":")) + "\n")


# The grounds ----------------------------------------------------------------


def stand(image, piece, x, y):
    picture, ax, ay = piece
    image.paste(picture, (x - ax, y - ay), picture)


def tile(row, rng):
    """A tile, as dark as the game draws it where a light text goes on it."""
    picture, _, _ = cut("TILES", row, rng.randrange(4))
    if row in (MEADOW, CITY):
        return picture
    *colors, alpha = picture.split()
    return Image.merge("RGBA", [*(c.point(lambda v: round(v * 0.86)) for c in colors), alpha])


def ground(row, seed):
    """A piece that repeats without a seam, eight tiles by eight."""
    size = (TILE[0] * 8, TILE[1] * 8)
    rng = random.Random(seed)
    image = Image.new("RGBA", size)
    for down in range(16):
        for across in range(8):
            picture = tile(row, rng)
            x = across * TILE[0] + (down % 2) * TILE[0] // 2
            y = down * TILE[1] // 2
            for dx in (0, -size[0]):
                for dy in (0, -size[1]):
                    image.paste(picture, (x + dx, y + dy), picture)
    return image


WIDTH = 24 * TILE[0]


def border(upper, seed, things, height=150):
    """The end of a zone: a ragged edge of its tiles, and what grows there. The
    lower part is empty, so that the next zone shows through."""
    rng = random.Random(seed)
    image = Image.new("RGBA", (WIDTH + TILE[0], height))
    depth = 3
    for across in range(25):
        depth = max(2, min(6, depth + rng.choice((-1, 0, 0, 1))))
        for down in range(-1, depth + 1):
            picture = tile(upper, rng)
            x = across * TILE[0] + (down % 2) * TILE[0] // 2 - TILE[0] // 2
            image.paste(picture, (x, down * TILE[1] // 2 - 12), picture)
    standing = sorted(things, key=lambda thing: thing[3])
    for table, row, x, y, variant in standing:
        stand(image, cut(table, row, variant), x, y)
    return image.crop((0, 0, WIDTH, height))


def scatter(seed, kinds, count, low, high):
    """Things along the border, never on top of each other."""
    rng = random.Random(seed)
    step = WIDTH / count
    things = []
    for i in range(count):
        table, row = rng.choice(kinds)
        x = int(step * (i + 0.2 + 0.6 * rng.random()))
        things.append((table, row, x, rng.randint(low, high), rng.randrange(4)))
    return things


OAK, BIRCH, PINE, DEAD, BOULDER, CRYSTAL, PILLAR, STUMP, BUSH, FERN, FLOWERS, GRASS = (
    ("PROPS", i) for i in range(12)
)
MUSHROOMS, PEBBLES, BONES = (("PROPS", i) for i in (12, 13, 14))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    SRC.mkdir(parents=True, exist_ok=True)
    sheet, table = pack(moving, 1400)
    indexed(sheet).save(OUT / "sprites.png", optimize=True)
    # For each frame: x, y, width, height and the point on the ground.
    (SRC / "sprites.json").write_text(json.dumps(table, separators=(",", ":")) + "\n")

    for name, row in {
        "arena": ARENA,
        "ash": ASH,
        "rocks": ROCKS,
        "forest": FOREST,
        "meadow": MEADOW,
        "city": CITY,
    }.items():
        ground(row, row).save(OUT / f"ground-{name}.png", optimize=True)

    borders = {
        "arena": (ARENA, 21, scatter(1, [DEAD, BOULDER, BONES, CRYSTAL, PEBBLES], 17, 84, 100)),
        "ash": (ASH, 22, scatter(2, [DEAD, BOULDER, PILLAR, PEBBLES, BONES], 17, 84, 100)),
        "rocks": (ROCKS, 23, scatter(3, [BOULDER, PILLAR, PINE, BUSH, CRYSTAL], 19, 84, 104)),
        "forest": (FOREST, 24, scatter(4, [PINE, OAK, PINE, FERN, MUSHROOMS, STUMP], 24, 90, 108)),
        "meadow": (MEADOW, 25, scatter(5, [OAK, BIRCH, FLOWERS, BUSH, GRASS, BOULDER], 18, 84, 104)),
    }
    for name, (row, seed, things) in borders.items():
        border(row, seed, things).save(OUT / f"border-{name}.png", optimize=True)

    for index, name in enumerate(("shop", "forge", "house")):
        cut("BUILDINGS", index, 0)[0].save(OUT / f"{name}.png", optimize=True)
    cut("SACK", 0, 0)[0].save(OUT / "sack.png", optimize=True)
    cut("CHEST", 0, 3)[0].save(OUT / "chest.png", optimize=True)

    for name in [*ARMOURY, "FireRune", "StoneRune", "HolyRune", "ArcaneRune"]:
        icon("ItemId", name, "ITEM_ICONS").save(OUT / f"item-{name}.png", optimize=True)
    spells = (
        "Slice Wave Dance Thrust Overhead TidalPull Arrow Fan DragonArrow RunningShot Trap SkyRain "
        "Orb Circle Grip Spark Barrier Cataclysm"
    )
    for name in spells.split():
        icon("SpellId", f"Runic{name}", "SPELL_ICONS").save(OUT / f"spell-Runic{name}.png", optimize=True)
    sword().save(OUT / "blade.png", optimize=True)

    leather = Image.open(OWN / "leather.png").convert("RGBA")
    leather.crop((0, 0, 24, 24)).save(OUT / "frame.png", optimize=True)
    leather.crop((36, 0, 48, 12)).save(OUT / "slot.png", optimize=True)
    leather.crop((24, 0, 36, 12)).save(OUT / "ribbon.png", optimize=True)
    icon("SpellId", "FireBreath", "SPELL_ICONS").resize((72, 72), Image.Resampling.NEAREST).save(
        OUT / "favicon.png"
    )
    for name in ("Jersey10-Regular.ttf", "Jersey20-Regular.ttf", "OFL.txt"):
        shutil.copy(OWN / name, OUT / name)

    icons()


main()

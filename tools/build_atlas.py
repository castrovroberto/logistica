#!/usr/bin/env python3
"""
build_atlas.py — Stitches individual 64x32 tile PNGs into a single terrain atlas.

Usage:
    python3 tools/build_atlas.py

Reads tile PNGs from assets/tiles/<terrain_name>.png (e.g. grass.png, water.png).
For any tile without a PNG, falls back to the procedural color defined in TERRAIN_COLORS.
Writes the final atlas to assets/terrain_atlas.png (576x32 RGBA).

Terrain order (left to right, matches Rust index_from_terrain):
    0  grass
    1  fertile
    2  wetland
    3  sandy
    4  clay
    5  rocky
    6  road
    7  water
    8  forest
"""

import sys
from pathlib import Path

try:
    from PIL import Image, ImageDraw
except ImportError:
    print("ERROR: Pillow not installed. Run: pip install Pillow")
    sys.exit(1)

TILE_W = 64
TILE_H = 32
ASSETS_DIR = Path(__file__).parent.parent / "assets"
TILES_DIR = ASSETS_DIR / "tiles"
OUTPUT = ASSETS_DIR / "terrain_atlas.png"

# Terrain order must match Rust index_from_terrain() in terrain_textures.rs
TERRAINS = [
    "grass",
    "fertile",
    "wetland",
    "sandy",
    "clay",
    "rocky",
    "road",
    "water",
    "forest",
]

# Fallback procedural colors (RGB) for terrains without a PNG tile
TERRAIN_COLORS = {
    "grass":   (0xB8, 0xC9, 0x8A),
    "fertile": (0x8B, 0xB0, 0x56),
    "wetland": (0x6A, 0x8B, 0x7A),
    "sandy":   (0xE8, 0xD9, 0xA8),
    "clay":    (0xC4, 0xA0, 0x78),
    "rocky":   (0x88, 0x88, 0x88),
    "road":    (0xA0, 0x8B, 0x6F),
    "water":   (0x5B, 0x8F, 0xA8),
    "forest":  (0x5C, 0x7A, 0x3E),
}


def make_diamond_mask(w: int, h: int) -> list[tuple[int, int]]:
    """Return list of (x, y) pixel coords inside the isometric diamond."""
    inside = []
    cx, cy = w / 2, h / 2
    for y in range(h):
        for x in range(w):
            dx = x - cx + 0.5
            dy = y - cy + 0.5
            if abs(dx / (w / 2)) + abs(dy / (h / 2)) <= 1.0:
                inside.append((x, y))
    return inside


def make_procedural_tile(name: str) -> Image.Image:
    """Generate a flat color diamond tile for the given terrain name."""
    r, g, b = TERRAIN_COLORS[name]
    img = Image.new("RGBA", (TILE_W, TILE_H), (0, 0, 0, 0))
    pixels = img.load()
    cx, cy = TILE_W / 2, TILE_H / 2
    for y in range(TILE_H):
        for x in range(TILE_W):
            dx = x - cx + 0.5
            dy = y - cy + 0.5
            if abs(dx / (TILE_W / 2)) + abs(dy / (TILE_H / 2)) <= 1.0:
                pixels[x, y] = (r, g, b, 255)
    return img


def load_tile(name: str) -> tuple[Image.Image, str]:
    """Load PNG tile or fall back to procedural. Returns (image, source)."""
    png_path = TILES_DIR / f"{name}.png"
    if png_path.exists():
        tile = Image.open(png_path).convert("RGBA")
        if tile.size != (TILE_W, TILE_H):
            tile = tile.resize((TILE_W, TILE_H), Image.LANCZOS)
        return tile, f"PNG ({png_path.name})"
    return make_procedural_tile(name), "procedural"


def build_atlas() -> None:
    atlas_w = TILE_W * len(TERRAINS)
    atlas = Image.new("RGBA", (atlas_w, TILE_H), (0, 0, 0, 0))

    print(f"Building atlas: {atlas_w}x{TILE_H} → {OUTPUT}")
    print()

    for i, name in enumerate(TERRAINS):
        tile, source = load_tile(name)
        atlas.paste(tile, (i * TILE_W, 0), mask=tile)
        print(f"  [{i}] {name:<10} ← {source}")

    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    atlas.save(OUTPUT)
    print(f"\nSaved: {OUTPUT}")


if __name__ == "__main__":
    build_atlas()

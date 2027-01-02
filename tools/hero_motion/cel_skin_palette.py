"""Final indexed PNG pass. The artist's original manifest pins the input."""
from hashlib import sha256
import json
from pathlib import Path
from struct import pack, unpack_from
from zlib import crc32


def lift(rgb):
    r, g, b = rgb
    # Work in ten-thousandths of a luma unit. Round positive halves up.
    y = 2126*r + 7152*g + 722*b
    if b-r < 12 or g-r < 7 or not 300000 < y < 1150000:
        return rgb
    n, d = (y-300000, 300000) if y <= 600000 else (1150000-y, 550000)
    a = (30*n + d) // (2*d)
    return bytes(min(255, c+a) for c in rgb)


def finish(png):
    pos = 8
    while pos + 12 <= len(png):
        size = unpack_from(">I", png, pos)[0]
        start = pos + 8
        end = start + size
        if png[pos+4:start] == b"PLTE":
            colors = b"".join(lift(png[i:i+3]) for i in range(start, end, 3))
            return png[:start] + colors + pack(">I", crc32(b"PLTE"+colors)) + png[end+4:]
        pos = end + 4
    raise ValueError("Expected an indexed PNG")


def apply(folder, manifest):
    files = {a["file"]: a["sha256"] for a in manifest["atlas"]}
    files["empty-runtime.png"] = manifest["runtime_files"]["empty-runtime.png"]["sha256"]
    outputs = {}
    for name, before in files.items():
        source = (folder/name).read_bytes()
        if sha256(source).hexdigest() != before:
            raise ValueError(f"{name}: expected original pack, refusing a second pass")
        outputs[name] = finish(source)
    for name, data in outputs.items():
        (folder/name).write_bytes(data)
    manifest["post_pack"] = {
        "script": "cel_skin_palette.py",
        "operation": "Navy midtones, PLTE only, half up. Original pack hashes above.",
        "sha256": {k: sha256(v).hexdigest() for k, v in outputs.items()},
    }


if __name__ == "__main__":
    import sys
    folder, record = map(Path, sys.argv[1:])
    manifest = json.loads(record.read_text())
    apply(folder, manifest)
    record.write_text(json.dumps(manifest, indent=2))

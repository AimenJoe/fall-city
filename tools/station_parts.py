"""Pack original skyworks sprites for the station. Run from the repository root."""
from pathlib import Path
import json
import subprocess
base = Path("docs/design/skyworks")
parts = json.loads((base / "atlas.json").read_text())["sprites"]
names = "pillar lift motor span cargo pulley rail brace signal sign seat rubble".split()
args = ["convert", "-size", "768x1024", "xc:none"]
table = []
for i, key in enumerate(names):
    x, y, w, h = parts[key]["rect"]
    u, v = 2 + i % 3 * 256, 2 + i // 3 * 256
    assert max(w,h) <= 252
    args.extend(["(", str(base/"atlas.webp"), "-crop", f"{w}x{h}+{x}+{y}", "+repage", ")", "-geometry", f"+{u}+{v}", "-composite"])
    table.append(f"const {key.upper()}: Part = Part({u}., {v}., {w}., {h}.);")
subprocess.run(args+["-depth","8","+dither","-colors", "256", "assets/painted/transfer.png"],check=True)
Path("src/view/parts.rs").write_text("// tools/station_parts.py\n"+"\n".join(table)+"\n")

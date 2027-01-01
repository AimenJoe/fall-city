"""Make a self-contained motion study, independent of the game and its builds."""
from pathlib import Path
import base64
import json
import sys

root = Path(__file__).resolve().parents[1]
art = root / "docs/design/skyworks"
text = Path(__file__).with_suffix(".html").read_text()
sheet = json.loads((art/"atlas.json").read_text())["sprites"]
text = text.replace("/*sprites*/{}", json.dumps({k:v["rect"] for k,v in sheet.items()}))
for name, path in [("sky",root/"assets/descent.png"),("guide",root/"assets/hook/cels.png"),("works",art/"atlas.webp")]:
    data = base64.b64encode(path.read_bytes()).decode()
    text = text.replace("@"+name+"@",f"data:image/{path.suffix[1:]};base64,{data}")
with Path(sys.argv[1]).open("x") as out:
    out.write(text)

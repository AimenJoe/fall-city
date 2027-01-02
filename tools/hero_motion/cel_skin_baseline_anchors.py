from pathlib import Path
import os,sys,json
sys.path.insert(0,str(Path('rig').resolve()))
from bake import *
from moves import tips,COUNT
from cuts import COUNT as CUTS
P=Path(os.environ['CEL_OUT']);P.mkdir(parents=True,exist_ok=True)
for n,d in [('cloth',cloth()),('gait',cloth(gait=True)),('sweep',sweep()),('tips',tips())]:
 (P/(n+'.json')).write_text(json.dumps(d))
print('ORIGINAL COUNT',COUNT,CUTS)

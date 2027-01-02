"""Keep every composited GIF frame in original canvas coordinates. No retiming."""
from pathlib import Path
from hashlib import sha256
from PIL import Image, ImageSequence
import numpy as np
from scipy.ndimage import binary_fill_holes, label

root = Path(__file__).parent
for name,digest,start,end in [
    ('nano-walk-v1.gif','fa0e5e9cc85c2120b8654a35362df3c4164c21650c70c165527959101aa3396b',0,30),
    ('nano-walk-stop-v1.gif','63e4ab967b0da54db6c3a2acd9b3cf5456d69ad949a53231b15c3c9435e7e330',8,19),
]:
    src = root / name
    assert sha256(src.read_bytes()).hexdigest() == digest
    gif = Image.open(src)
    assert gif.n_frames == 30 and gif.size == (360,640)
    for i, frame in enumerate(ImageSequence.Iterator(gif)):
        assert frame.info['duration'] == 100
        if not start <= i < end: continue
        i -= start
        if i % 15 == 0:
            page = Image.new('RGBA', (1800,1920))
        rgb = np.asarray(frame.convert('RGB'))
        # Preserve the light enamel enclosed by the dark helmet outline.
        luma = rgb.mean(axis=2)
        labels, _ = label(luma < 196)
        body = labels == (np.bincount(labels.ravel())[1:].argmax() + 1)
        # A pencil shadow can join both soles. Only the helmet encloses
        # white enamel. All lower negative space stays open, even if
        # disconnected from the canvas edge by the contact shadow.
        mask = body.copy()
        mask[:170] = binary_fill_holes(body[:170])
        mask[579:] &= luma[579:] < 144
        rgba = np.zeros((640,360,4), dtype=np.uint8)
        rgba[mask,:3] = rgb[mask]
        rgba[mask,3] = 255
        page.paste(Image.fromarray(rgba), (360*(i%5),640*((i%15)//5)))
        if start and i == end-start-1:
            page.resize((450,480),Image.Resampling.LANCZOS).save(root / 'stop.png')
        elif i%15 == 14:
            page.resize((450,480),Image.Resampling.LANCZOS).save(root / f'page{i//15}.png')

# Decode the original GIF disposal rules before segmentation. Reject the
# pencil floor line by span. Keep canvas origin and the negative space
# between the runner's legs. Fill only the enclosed helmet enamel.
import io
import subprocess

for name, first, end in [('run', 1, 15), ('jump-forward-gemini', 7, 20)]:
    path = root.parent / 'gait_original' / (name + '.gif')
    data = path.read_bytes() if path.exists() else subprocess.check_output(
        ['git', 'show', 'HEAD:tools/nano_banana/gait_original/' + path.name], cwd=root)
    gif = Image.open(io.BytesIO(data))
    assert gif.size == (640,360)
    page = Image.new('RGBA', (640*4,360*4))
    for i,frame in enumerate(ImageSequence.Iterator(gif)):
        if not first <= i < end: continue
        assert frame.info['duration'] == 100
        rgb = np.asarray(frame.convert('RGB'))
        light = rgb.mean(2)
        line, = np.where((light < 215).sum(1) > 270)
        mask = light < 196
        mask[line[0]:] = False
        labels,_ = label(mask, np.ones((3,3)))
        body = labels == (np.bincount(labels.ravel())[1:].argmax()+1)
        top = np.where(body)[0].min()
        body[:top+48] = binary_fill_holes(body)[:top+48]
        rgba = np.zeros((360,640,4),np.uint8)
        rgba[body,:3] = rgb[body]
        rgba[body,3] = 255
        page.paste(Image.fromarray(rgba), ((i-first)%4*640,(i-first)//4*360))
    page.resize((1280,720), Image.Resampling.LANCZOS).save(root/(name+'.png'))

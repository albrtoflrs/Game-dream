"""Renderiza una hoja de contacto con todos los .glb de una carpeta (vista en tres cuartos).

Uso: python vista_previa_props.py <carpeta_glb> <salida.jpg>
     (con `pip install bpy pillow`)
"""

import math
import os
import sys

import bpy
from mathutils import Vector

args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else sys.argv[1:]
src, out = args[0], args[1]
TMP = "/tmp/vista_previa_props"
os.makedirs(TMP, exist_ok=True)
S = 420


def render(path, png):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=path)
    sc = bpy.context.scene
    meshes = [o for o in sc.objects if o.type == "MESH"]
    pts = [o.matrix_world @ Vector(c) for o in meshes for c in o.bound_box]
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    c = (lo + hi) / 2
    size = max((hi - lo).length, 1e-3)

    bpy.ops.mesh.primitive_plane_add(size=size * 20, location=(c.x, c.y, lo.z))
    floor = bpy.context.active_object
    fm = bpy.data.materials.new("suelo")
    fm.use_nodes = True
    fm.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.05, 0.055, 0.065, 1)
    fm.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.8
    floor.data.materials.append(fm)

    d = size * 1.25
    cam_loc = c + Vector((d * 0.75, d * 0.95, d * 0.55))
    bpy.ops.object.camera_add(location=cam_loc)
    cam = bpy.context.active_object
    cam.rotation_euler = (c - cam_loc).to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = 50
    cam.data.clip_start = size * 0.01
    cam.data.clip_end = size * 100
    sc.camera = cam

    bpy.ops.object.light_add(type="AREA", location=c + Vector((size, size * 0.4, size * 1.5)))
    key = bpy.context.active_object
    key.data.energy = 300 * size * size
    key.data.size = size
    key.data.color = (0.85, 0.9, 1.0)
    key.rotation_euler = (c - key.location).to_track_quat("-Z", "Y").to_euler()
    bpy.ops.object.light_add(type="POINT", location=c + Vector((-size, size * 0.8, size * 0.4)))
    fill = bpy.context.active_object
    fill.data.energy = 60 * size * size
    fill.data.color = (1.0, 0.72, 0.45)

    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (0.03, 0.035, 0.045, 1)
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.0
    sc.world = w

    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = 32
    try:
        sc.cycles.use_denoising = True
    except Exception:
        pass
    sc.render.resolution_x = S
    sc.render.resolution_y = S
    sc.render.filepath = png
    sc.view_settings.view_transform = "AgX"
    bpy.ops.render.render(write_still=True)


files = sorted(f for f in os.listdir(src) if f.endswith(".glb"))
pngs = []
for f in files:
    png = os.path.join(TMP, f[:-4] + ".png")
    render(os.path.join(src, f), png)
    pngs.append((f[:-4], png))

from PIL import Image, ImageDraw  # noqa: E402

cols = 4
rows = math.ceil(len(pngs) / cols)
sheet = Image.new("RGB", (cols * S, rows * (S + 28)), (12, 12, 14))
dr = ImageDraw.Draw(sheet)
for i, (name, png) in enumerate(pngs):
    im = Image.open(png).convert("RGB")
    x, y = (i % cols) * S, (i // cols) * (S + 28)
    sheet.paste(im, (x, y))
    dr.text((x + 8, y + S + 6), name, fill=(220, 220, 220))
sheet.save(out, quality=85)
print("hoja:", out)

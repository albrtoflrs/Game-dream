"""Renderiza una hoja de vistas (frente, tres cuartos, espalda) de un personaje .glb.

Uso: blender -b --factory-startup --python herramientas/personajes/vista_previa.py -- <modelo.glb> <salida.png>
"""

import math
import sys

import bpy
from mathutils import Vector

args = sys.argv[sys.argv.index("--") + 1:]
src, out = args[0], args[1]

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.samples = 24
scene.cycles.device = "CPU"
scene.cycles.use_denoising = False
scene.cycles.samples = 48
scene.render.resolution_x = 600
scene.render.resolution_y = 1000
scene.render.film_transparent = False
world = bpy.data.worlds.new("w")
world.use_nodes = True
world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.08, 0.085, 0.095, 1)
world.node_tree.nodes["Background"].inputs["Strength"].default_value = 1.0
scene.world = world

meshes = [o for o in scene.objects if o.type == "MESH"]
height = max((o.matrix_world @ Vector(c)).z for o in meshes for c in o.bound_box)

# Quitar las figuras que el importador crea para dibujar los huesos.
for o in list(scene.objects):
    if o.type == "MESH" and not o.vertex_groups:
        bpy.data.objects.remove(o)
roots = [o for o in scene.objects if o.parent is None]

cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
scene.collection.objects.link(cam)
cam.location = (0, -4.6, height * 0.53)
cam.rotation_euler = (math.radians(90), 0, 0)
cam.data.lens = 50
scene.camera = cam

for loc, energy, size in [((-3, -4, 4), 260, 3), ((4, -2, 3), 90, 3), ((0, 3, 3.5), 220, 2)]:
    light = bpy.data.objects.new("l", bpy.data.lights.new("l", "AREA"))
    light.data.energy = energy
    light.data.size = size
    light.location = loc
    direction = Vector((0, 0, height * 0.5)) - Vector(loc)
    light.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(light)

for k, angle in enumerate([0.0, -0.75, math.pi]):
    for r in roots:
        r.rotation_mode = "XYZ"
        base_x = r.rotation_euler.x
        r.rotation_euler = (base_x, 0, angle)
    scene.render.filepath = out.replace(".png", f"-{k}.png")
    bpy.ops.render.render(write_still=True)
print("VISTA", out)

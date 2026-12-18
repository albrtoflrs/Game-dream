"""Construye los objetos del Capítulo 1 como modelos 3D (.glb) a partir de las imágenes de referencia.

Cada objeto copia lo que se ve en una imagen de `generadas/tanda2/` (o de la carpeta `subidas/`):
proporciones, materiales y la luz que emite. Son modelos limpios y ligeros, listos para Bevy.

Uso (Blender como módulo de Python, `pip install bpy`, o Blender normal):
    python construir_props.py <carpeta_salida>
    blender -b --factory-startup --python construir_props.py -- <carpeta_salida>

Unidades: metros. El origen de cada objeto está en el suelo, en su centro.
"""

import math
import os
import sys

import bpy

if "--" in sys.argv:
    args = sys.argv[sys.argv.index("--") + 1:]
else:
    args = sys.argv[1:]
OUT = args[0] if args else "modelos-3d"
os.makedirs(OUT, exist_ok=True)

MATS = {}


def srgb(c):
    """Color sRGB 0-255 a lineal (lo que usa Blender)."""
    def ch(v):
        v = v / 255.0
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return (ch(c[0]), ch(c[1]), ch(c[2]), 1.0)


def mat(name, color, rough=0.5, metal=0.0, emit=None, strength=0.0, alpha=1.0, transmission=0.0):
    key = name
    if key in MATS:
        return MATS[key]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes.get("Principled BSDF")
    p.inputs["Base Color"].default_value = srgb(color)
    p.inputs["Roughness"].default_value = rough
    p.inputs["Metallic"].default_value = metal
    if emit is not None:
        p.inputs["Emission Color"].default_value = srgb(emit)
        p.inputs["Emission Strength"].default_value = strength
    if transmission > 0:
        p.inputs["Transmission Weight"].default_value = transmission
    if alpha < 1.0:
        p.inputs["Alpha"].default_value = alpha
        try:
            m.surface_render_method = "BLENDED"
        except AttributeError:
            pass
        try:
            m.blend_method = "BLEND"
        except AttributeError:
            pass
    MATS[key] = m
    return m


# Paleta del juego (docs/04-direccion-de-arte.md)
def M():
    return {
        "blanco": mat("blanco_roto", (236, 233, 226), 0.55),
        "blanco_brillo": mat("blanco_lacado", (240, 238, 232), 0.18),
        "hormigon": mat("hormigon_claro", (196, 192, 184), 0.75),
        "beige_piel": mat("piel_beige", (198, 176, 146), 0.42),
        "negro_piel": mat("piel_negra", (22, 22, 24), 0.35),
        "cromo": mat("cromo", (220, 220, 225), 0.12, 1.0),
        "acero": mat("acero_mate", (150, 152, 156), 0.35, 1.0),
        "laton": mat("laton", (201, 160, 82), 0.28, 1.0),
        "plata": mat("plata", (226, 226, 230), 0.15, 1.0),
        "cristal": mat("cristal", (210, 226, 230), 0.03, 0.0, alpha=0.22, transmission=1.0),
        "madera": mat("madera_oscura", (74, 50, 34), 0.5),
        "madera_clara": mat("madera_clara", (190, 160, 120), 0.55),
        "bronce": mat("ceramica_bronce", (92, 64, 42), 0.3, 0.2),
        "plastico_gris": mat("plastico_gris", (178, 176, 170), 0.45),
        "pantalla": mat("pantalla_crt", (18, 24, 28), 0.08, 0.0, emit=(70, 110, 140), strength=0.35),
        "luz_calida": mat("luz_calida", (255, 214, 160), 0.5, 0.0, emit=(255, 170, 90), strength=6.0),
        "ventana_calida": mat("ventana_calida", (255, 205, 140), 0.2, 0.0, emit=(255, 176, 96), strength=3.0),
        "sodio": mat("luz_sodio", (255, 170, 90), 0.4, 0.0, emit=(255, 130, 40), strength=8.0),
        "azul_noche": mat("tela_azul_palido", (176, 192, 206), 0.8),
        "amarillo": mat("plastico_amarillo", (232, 186, 40), 0.4),
        "negro": mat("negro_mate", (16, 16, 18), 0.6),
        "crema": mat("esfera_crema", (238, 230, 210), 0.4),
        "papel": mat("papel", (230, 222, 200), 0.9),
        "foto": mat("foto_retrato", (120, 112, 104), 0.6),
        "marco": mat("marco_oscuro", (44, 32, 26), 0.45),
        "cesped": mat("cesped", (46, 66, 40), 0.9),
    }


def clear():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for me in list(bpy.data.meshes):
        if me.users == 0:
            bpy.data.meshes.remove(me)


def finish(o, m, bevel=0.0, segs=2, name=None):
    if name:
        o.name = name
        o.data.name = name
    o.data.materials.clear()
    o.data.materials.append(m)
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if bevel > 0:
        b = o.modifiers.new("bisel", "BEVEL")
        b.width = bevel
        b.segments = segs
        b.limit_method = "ANGLE"
        b.harden_normals = False
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(35))
    return o


def pivot(o, p):
    """Mueve el origen del objeto al punto p sin mover su geometría."""
    from mathutils import Matrix, Vector
    d = o.location - Vector(p)
    o.data.transform(Matrix.Translation(d))
    o.location = p


def box(name, size, loc, m, bevel=0.0, segs=2, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc, rotation=rot)
    o = bpy.context.active_object
    o.scale = size
    return finish(o, m, bevel, segs, name)


def cyl(name, r, depth, loc, m, verts=32, rot=(0, 0, 0), r2=None, bevel=0.0):
    if r2 is None:
        bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=r, depth=depth, location=loc, rotation=rot)
    else:
        bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.active_object
    return finish(o, m, bevel, 2, name)


def sphere(name, r, loc, m, scale=(1, 1, 1)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12, radius=r, location=loc)
    o = bpy.context.active_object
    o.scale = scale
    return finish(o, m, name=name)


def torus(name, R, r, loc, m, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_torus_add(major_radius=R, minor_radius=r, location=loc, rotation=rot,
                                     major_segments=32, minor_segments=10)
    o = bpy.context.active_object
    return finish(o, m, name=name)


def export(name, root_name=None):
    """Agrupa todo bajo un nodo vacío con el nombre del objeto y exporta a .glb."""
    objs = [o for o in bpy.data.objects]
    bpy.ops.object.empty_add(type="PLAIN_AXES", location=(0, 0, 0))
    root = bpy.context.active_object
    root.name = root_name or name
    for o in objs:
        if o.parent is None:
            o.parent = root
    bpy.ops.object.select_all(action="SELECT")
    path = os.path.join(OUT, name + ".glb")
    bpy.ops.export_scene.gltf(
        filepath=path, export_format="GLB", use_selection=True, export_apply=True,
        export_yup=True, export_lights=False, export_cameras=False,
    )
    print("OK", path)
    clear()


# ---------------------------------------------------------------- objetos

def sofa_salon(m):
    """E04: sofá bajo de piel beige, simétrico."""
    W, D = 2.3, 0.92
    box("zocalo", (W - 0.1, D - 0.12, 0.08), (0, 0, 0.06), m["negro"])
    box("base", (W, D, 0.2), (0, 0, 0.2), m["beige_piel"], 0.03, 3)
    for i in range(3):
        x = (i - 1) * (W - 0.36) / 3
        box(f"asiento_{i}", ((W - 0.36) / 3 - 0.01, D - 0.22, 0.14), (x, 0.06, 0.37), m["beige_piel"], 0.05, 4)
        box(f"respaldo_{i}", ((W - 0.36) / 3 - 0.01, 0.2, 0.36), (x, -D / 2 + 0.16, 0.56), m["beige_piel"], 0.06, 4,
            rot=(math.radians(-8), 0, 0))
    for s in (-1, 1):
        box(f"brazo_{s}", (0.18, D, 0.36), (s * (W / 2 - 0.09), 0, 0.42), m["beige_piel"], 0.05, 4)
    box("respaldo_base", (W, 0.12, 0.5), (0, -D / 2 + 0.06, 0.5), m["beige_piel"], 0.04, 3)


def mesa_centro_cristal(m):
    """E04: mesa baja de cristal con marco cromado y tres objetos idénticos alineados."""
    W, D, H = 1.3, 0.7, 0.38
    box("tablero", (W, D, 0.012), (0, 0, H), m["cristal"], 0.003)
    t = 0.022
    for sx in (-1, 1):
        for sy in (-1, 1):
            box(f"pata_{sx}{sy}", (t, t, H - 0.01), (sx * (W / 2 - t), sy * (D / 2 - t), H / 2), m["cromo"])
    for sy in (-1, 1):
        box(f"larguero_{sy}", (W, t, t), (0, sy * (D / 2 - t), H - 0.02), m["cromo"])
        box(f"larguero_bajo_{sy}", (W, t, t), (0, sy * (D / 2 - t), 0.02), m["cromo"])
    for sx in (-1, 1):
        box(f"travesano_{sx}", (t, D, t), (sx * (W / 2 - t), 0, H - 0.02), m["cromo"])
        box(f"travesano_bajo_{sx}", (t, D, t), (sx * (W / 2 - t), 0, 0.02), m["cromo"])
    for i in range(3):
        x = (i - 1) * 0.28
        cyl(f"jarron_{i}", 0.045, 0.2, (x, 0, H + 0.106), m["bronce"], 32, r2=0.03)
        sphere(f"jarron_cuello_{i}", 0.035, (x, 0, H + 0.21), m["bronce"], (1, 1, 0.6))


def tele_crt(m):
    """E04: televisor de tubo sobre un mueble bajo blanco."""
    box("mueble", (1.6, 0.45, 0.42), (0, 0, 0.23), m["blanco_brillo"], 0.01)
    box("mueble_zocalo", (1.56, 0.41, 0.03), (0, 0, 0.015), m["negro"])
    y0, z0 = 0.0, 0.44
    box("tele_frente", (0.66, 0.14, 0.52), (0, y0 + 0.12, z0 + 0.26), m["plastico_gris"], 0.025, 3)
    box("tele_tubo", (0.52, 0.34, 0.42), (0, y0 - 0.1, z0 + 0.24), m["plastico_gris"], 0.06, 3)
    box("tele_trasera", (0.3, 0.12, 0.26), (0, y0 - 0.3, z0 + 0.24), m["plastico_gris"], 0.04, 3)
    box("pantalla", (0.54, 0.02, 0.4), (0, y0 + 0.19, z0 + 0.28), m["pantalla"], 0.02, 3)
    for i in range(4):
        cyl(f"boton_{i}", 0.008, 0.01, (0.2 + i * 0.03, y0 + 0.195, z0 + 0.045), m["negro"], 12,
            rot=(math.radians(90), 0, 0))


def lampara_pie(m):
    """E01/E04: lámpara de pie, la única luz cálida de la escena (el "refugio")."""
    cyl("base", 0.16, 0.025, (0, 0, 0.0125), m["acero"], 48, bevel=0.005)
    cyl("barra", 0.012, 1.42, (0, 0, 0.73), m["acero"], 16)
    cyl("pantalla", 0.22, 0.32, (0, 0, 1.52), m["luz_calida"], 48, r2=0.2)
    sphere("bombilla", 0.05, (0, 0, 1.47), m["luz_calida"])


def tumbona_piscina(m):
    """E05: tumbona blanca alineada junto a la piscina."""
    L, W = 1.95, 0.68
    for sx in (-1, 1):
        box(f"bastidor_{sx}", (0.04, L, 0.06), (sx * (W / 2 - 0.02), 0, 0.3), m["blanco"], 0.008)
        for sy in (-1, 1):
            box(f"pata_{sx}{sy}", (0.05, 0.05, 0.28), (sx * (W / 2 - 0.03), sy * (L / 2 - 0.08), 0.14), m["blanco"], 0.008)
    for i in range(11):
        y = -L / 2 + 0.12 + i * 0.12
        if y > 0.35:
            break
        box(f"listón_{i}", (W - 0.06, 0.09, 0.02), (0, y + 0.1, 0.34), m["blanco"], 0.006)
    box("colchoneta", (W - 0.1, 1.2, 0.05), (0, -0.25, 0.37), m["blanco_brillo"], 0.02, 3)
    ang = math.radians(38)
    cy, cz = 0.37 + 0.33 * math.cos(ang), 0.36 + 0.33 * math.sin(ang)
    box("respaldo", (W - 0.06, 0.66, 0.05), (0, cy, cz), m["blanco_brillo"], 0.02, 3, rot=(ang, 0, 0))
    box("toalla", (0.42, 0.3, 0.04), (0, -0.55, 0.415), m["blanco"], 0.015, 3)


def sillon_hipnosis(m):
    """E01: sillón reclinable de piel negra en el centro exacto de la consulta."""
    cyl("pie", 0.26, 0.03, (0, 0, 0.015), m["cromo"], 48)
    cyl("columna", 0.04, 0.26, (0, 0, 0.16), m["cromo"], 24)
    box("asiento", (0.72, 0.62, 0.18), (0, 0.05, 0.38), m["negro_piel"], 0.06, 4)
    ang = math.radians(-18)
    box("respaldo", (0.72, 0.2, 0.86), (0, -0.33, 0.8), m["negro_piel"], 0.07, 4, rot=(ang, 0, 0))
    box("cabezal", (0.5, 0.16, 0.2), (0, -0.4, 1.24), m["negro_piel"], 0.07, 4, rot=(ang, 0, 0))
    for s in (-1, 1):
        box(f"brazo_{s}", (0.14, 0.7, 0.24), (s * 0.43, 0.0, 0.52), m["negro_piel"], 0.05, 4)
    box("reposapies", (0.6, 0.46, 0.14), (0, 0.6, 0.3), m["negro_piel"], 0.05, 4, rot=(math.radians(12), 0, 0))


def escritorio_cristal(m):
    """E01: escritorio de cristal con lápices alineados en ángulo recto."""
    W, D, H = 1.5, 0.75, 0.74
    box("tablero", (W, D, 0.015), (0, 0, H), m["cristal"], 0.003)
    for sx in (-1, 1):
        box(f"pata_{sx}", (0.03, D - 0.05, 0.03), (sx * (W / 2 - 0.05), 0, 0.015), m["cromo"])
        box(f"columna_{sx}", (0.03, 0.03, H), (sx * (W / 2 - 0.05), 0, H / 2), m["cromo"])
        box(f"brazo_{sx}", (0.03, D - 0.05, 0.03), (sx * (W / 2 - 0.05), 0, H - 0.02), m["cromo"])
    for i in range(5):
        cyl(f"lapiz_{i}", 0.0035, 0.18, (0.35 + i * 0.03, 0.12, H + 0.012), m["amarillo"], 6,
            rot=(math.radians(90), 0, 0))
    box("cuaderno", (0.21, 0.29, 0.012), (-0.3, 0.05, H + 0.014), m["negro"], 0.002)
    cyl("flexo_base", 0.07, 0.02, (0.55, -0.22, H + 0.017), m["laton"], 32)
    cyl("flexo_barra", 0.008, 0.34, (0.55, -0.22, H + 0.19), m["laton"], 12)
    cyl("flexo_pantalla", 0.08, 0.12, (0.55, -0.12, H + 0.36), m["luz_calida"], 32, rot=(math.radians(60), 0, 0), r2=0.04)


def metronomo(m):
    """E01: metrónomo de madera. El péndulo es un objeto aparte ("pendulo") con el eje en su pivote."""
    bpy.ops.mesh.primitive_cone_add(vertices=4, radius1=0.085, radius2=0.03, depth=0.23,
                                    location=(0, 0, 0.115), rotation=(0, 0, math.radians(45)))
    o = bpy.context.active_object
    o.scale = (1.0, 0.75, 1.0)
    finish(o, m["madera"], 0.004, 2, "cuerpo")
    pend = math.atan2(0.085 * 0.75 * math.cos(math.radians(45)) - 0.03 * 0.75 * math.cos(math.radians(45)), 0.23)
    box("escala", (0.036, 0.004, 0.13), (0, 0.045 - 0.1 * math.tan(pend) + 0.003, 0.1), m["crema"],
        rot=(pend, 0, 0))
    # Péndulo: el origen está en su pivote, para animarlo girando sobre el eje de profundidad.
    bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=0.0022, depth=0.2, location=(0, 0, 0.1))
    rod = bpy.context.active_object
    finish(rod, m["laton"], name="pendulo")
    pivot(rod, (0, 0, 0))
    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, 0.15))
    w = bpy.context.active_object
    w.scale = (0.018, 0.008, 0.022)
    finish(w, m["laton"], 0.002, 2, "pesa")
    w.parent = rod
    rod.location = (0, 0.045 - 0.03 * math.tan(pend) + 0.008, 0.03)
    rod.rotation_euler = (pend, 0, 0)


def puerta_siete_cerraduras(m):
    """E11-03: puerta blanca con siete cerraduras en línea vertical perfecta.
    La hoja es un objeto aparte ("hoja") con el eje en la bisagra, para abrirla girando."""
    W, H, T = 0.9, 2.1, 0.045
    for s in (-1, 1):
        box(f"jamba_{s}", (0.08, 0.14, H + 0.08), (s * (W / 2 + 0.04), 0, (H + 0.08) / 2), m["blanco_brillo"], 0.01)
    box("dintel", (W + 0.16, 0.14, 0.08), (0, 0, H + 0.04), m["blanco_brillo"], 0.01)
    # hoja con el origen en la bisagra (lado -X)
    bpy.ops.mesh.primitive_cube_add(size=1, location=(W / 2, 0, H / 2))
    hoja = bpy.context.active_object
    hoja.scale = (W - 0.006, T, H - 0.006)
    finish(hoja, m["blanco_brillo"], 0.006, 2, "hoja")
    pivot(hoja, (0, 0, 0))
    parts = []
    xl = W - 0.09
    for i in range(7):
        z = 0.62 + i * 0.19
        parts.append(cyl(f"cerradura_{i}", 0.026, 0.012, (xl, T / 2 + 0.006, z), m["laton"], 32,
                         rot=(math.radians(90), 0, 0), bevel=0.003))
        parts.append(box(f"bombin_{i}", (0.006, 0.004, 0.018), (xl, T / 2 + 0.013, z), m["negro"]))
    parts.append(box("placa", (0.12, 0.004, 0.035), (W / 2 + 0.12, T / 2 + 0.003, 1.82), m["laton"], 0.002))
    parts.append(cyl("roseta", 0.03, 0.01, (xl, T / 2 + 0.005, 0.5), m["laton"], 32, rot=(math.radians(90), 0, 0)))
    parts.append(box("manilla", (0.13, 0.02, 0.02), (xl - 0.06, T / 2 + 0.04, 0.5), m["laton"], 0.006))
    for p in parts:
        p.parent = hoja
    hoja.location = (-W / 2, 0, 0)
    bpy.context.view_layer.update()


def _casa(m, s=1.0, monocromo=False):
    """Casa minimalista blanca de finales de los 90 (E02). s = escala (1 = tamaño real)."""
    blanco = m["blanco"]
    vent = blanco if monocromo else m["ventana_calida"]
    marco = blanco if monocromo else m["negro"]

    def B(n, size, loc, mm, bev=0.0):
        return box(n, tuple(v * s for v in size), tuple(v * s for v in loc), mm, bev * s)

    # planta baja y alta (volúmenes desplazados, losas que vuelan)
    B("planta_baja", (18.0, 8.0, 3.2), (0, 0, 1.6), blanco, 0.02)
    B("losa_1", (19.0, 9.0, 0.3), (0, 0.3, 3.35), blanco, 0.02)
    B("planta_alta", (13.0, 7.0, 3.0), (-1.5, -0.3, 5.0), blanco, 0.02)
    B("losa_cubierta", (14.0, 8.0, 0.3), (-1.5, 0.0, 6.65), blanco, 0.02)
    B("ala_derecha", (4.0, 6.5, 2.4), (8.0, -0.5, 4.7), blanco, 0.02)
    B("cubierta_ala", (4.6, 7.0, 0.25), (8.0, -0.5, 6.0), blanco, 0.02)
    # ventanas de la fachada principal (+Y) y trasera (-Y): todas con la misma luz
    for face, y in (("frente", 4.0), ("detras", -4.0)):
        for i in range(6):
            x = -7.0 + i * 2.8
            if face == "frente" and abs(x - 0.0) < 1.0:
                continue
            B(f"marco_b_{face}_{i}", (1.9, 0.08, 2.1), (x, y + (0.03 if y > 0 else -0.03), 1.55), marco)
            B(f"vent_b_{face}_{i}", (1.7, 0.08, 1.9), (x, y + (0.05 if y > 0 else -0.05), 1.55), vent)
        for i in range(5):
            x = -7.0 + i * 2.6
            yy = y - 0.3 + (0.03 if y > 0 else -0.03) * 1 + (-0.5 if y > 0 else 0.0) + (0.0 if y > 0 else 0.0)
            yy = (3.2 if y > 0 else -3.8)
            B(f"marco_a_{face}_{i}", (1.7, 0.08, 1.8), (x, yy + (0.03 if y > 0 else -0.03), 4.95), marco)
            B(f"vent_a_{face}_{i}", (1.5, 0.08, 1.6), (x, yy + (0.05 if y > 0 else -0.05), 4.95), vent)
    # puerta doble centrada
    B("puerta_marco", (2.0, 0.1, 2.5), (0.0, 4.04, 1.25), marco)
    for sx in (-1, 1):
        B(f"puerta_{sx}", (0.9, 0.1, 2.35), (sx * 0.47, 4.07, 1.2), vent if not monocromo else blanco)
    if not monocromo:
        B("camino", (1.6, 14.0, 0.06), (0, 11.0, 0.03), m["hormigon"])


def casa_exterior(m):
    """E02: la casa entera a tamaño real (bloque para el exterior y para escala)."""
    _casa(m, 1.0)


def maqueta_casa(m):
    """E08: maqueta blanca a escala 1:60 sobre su base, como las del estudio del padre."""
    box("base", (0.42, 0.34, 0.02), (0, 0, 0.01), m["blanco_brillo"], 0.002)
    before = set(bpy.data.objects)
    _casa(m, 1.0 / 60.0, monocromo=True)
    for o in set(bpy.data.objects) - before:
        o.location.z += 0.02


def isla_cocina(m):
    """E06: isla blanca sin tiradores, con tres servicios colocados con regla."""
    W, D, H = 3.0, 0.9, 0.92
    box("mueble", (W, D, H - 0.03), (0, 0, (H - 0.03) / 2), m["blanco_brillo"], 0.004)
    box("zocalo", (W - 0.1, D - 0.1, 0.1), (0, 0, 0.05), m["negro"])
    for i in range(1, 5):
        box(f"junta_{i}", (0.004, 0.005, H - 0.15), (-W / 2 + i * W / 5, D / 2 + 0.001, H / 2 + 0.02), m["plastico_gris"])
    box("encimera", (W + 0.04, D + 0.04, 0.03), (0, 0, H - 0.015), m["blanco"], 0.004)
    for i in range(3):
        x = (i - 1) * 0.8
        cyl(f"plato_{i}", 0.13, 0.018, (x, 0.12, H + 0.009), m["blanco_brillo"], 48, r2=0.1)
        cyl(f"vaso_{i}", 0.035, 0.12, (x + 0.2, 0.25, H + 0.06), m["cristal"], 24, r2=0.04)
        box(f"tenedor_{i}", (0.018, 0.2, 0.004), (x - 0.17, 0.12, H + 0.002), m["acero"])
        box(f"cuchillo_{i}", (0.016, 0.22, 0.004), (x + 0.17, 0.12, H + 0.002), m["acero"])


def cama_nino(m):
    """E07: cama hecha perfectamente plana, con el walkie-talkie centrado en la almohada."""
    W, L = 0.95, 2.0
    box("cabecero", (W + 0.08, 0.05, 0.9), (0, -L / 2 - 0.02, 0.45), m["madera_clara"], 0.01)
    box("piecero", (W + 0.08, 0.05, 0.5), (0, L / 2 + 0.02, 0.25), m["madera_clara"], 0.01)
    for s in (-1, 1):
        box(f"larguero_{s}", (0.04, L, 0.16), (s * (W / 2 + 0.02), 0, 0.28), m["madera_clara"], 0.006)
    box("colchon", (W, L, 0.2), (0, 0, 0.42), m["blanco"], 0.03, 3)
    box("edredon", (W + 0.04, L - 0.45, 0.04), (0, 0.22, 0.54), m["azul_noche"], 0.015, 2)
    box("almohada", (0.6, 0.36, 0.1), (0, -L / 2 + 0.25, 0.57), m["blanco_brillo"], 0.045, 4)
    box("walkie", (0.06, 0.03, 0.14), (0, -L / 2 + 0.25, 0.64), m["amarillo"], 0.01, 2,
        rot=(math.radians(90), 0, 0))
    cyl("walkie_antena", 0.004, 0.1, (0.02, -L / 2 + 0.36, 0.637), m["negro"], 8, rot=(math.radians(90), 0, 0))


def reloj_bolsillo(m):
    """Reloj de bolsillo de plata de Adrián, con la tapa abierta (objeto clave del ritual)."""
    R, T = 0.025, 0.011
    cyl("caja", R, T, (0, 0, T / 2), m["plata"], 48, bevel=0.002)
    cyl("esfera", R * 0.86, 0.001, (0, 0, T + 0.0003), m["crema"], 48)
    box("aguja_hora", (0.0016, 0.011, 0.0006), (0, 0.004, T + 0.001), m["negro"])
    box("aguja_minuto", (0.0012, 0.017, 0.0006), (0.005, 0.0, T + 0.0012), m["negro"],
        rot=(0, 0, math.radians(-75)))
    cyl("corona", 0.0035, 0.006, (0, R + 0.003, T / 2), m["plata"], 16, rot=(math.radians(90), 0, 0))
    torus("asa", 0.0055, 0.0011, (0, R + 0.0085, T / 2), m["plata"], rot=(0, math.radians(90), 0))
    # tapa abierta, girada sobre la bisagra del lado opuesto a la corona
    phi = math.radians(110)
    cyl("tapa", R, 0.003, (0, -R + R * math.cos(phi), T + R * math.sin(phi)),
        m["plata"], 48, rot=(phi, 0, 0), bevel=0.001)


def farola(m):
    """E10: farola de luz de sodio (naranja), a distancias iguales en el barrio."""
    cyl("base", 0.14, 0.4, (0, 0, 0.2), m["acero"], 24)
    cyl("poste", 0.06, 6.0, (0, 0, 3.2), m["acero"], 24, r2=0.045)
    box("brazo", (0.06, 1.3, 0.06), (0, 0.62, 6.15), m["acero"])
    box("cabeza", (0.32, 0.6, 0.12), (0, 1.25, 6.1), m["acero"], 0.03, 3)
    box("difusor", (0.26, 0.5, 0.02), (0, 1.25, 6.035), m["sodio"], 0.005)


def escalera_flotante(m):
    """E09: escalera de hormigón blanco volada desde el muro, con pasamanos de acero fino."""
    n, ancho, huella, tabica = 14, 1.1, 0.28, 0.18
    box("muro", (0.2, n * huella + 0.6, n * tabica + 1.0), (-ancho / 2 - 0.1, n * huella / 2, (n * tabica + 1.0) / 2),
        m["blanco"])
    for i in range(n):
        box(f"peldano_{i}", (ancho, huella + 0.01, 0.07), (0, i * huella + huella / 2, (i + 1) * tabica - 0.035),
            m["hormigon"], 0.006)
    largo = math.hypot(n * huella, n * tabica)
    ang = math.atan2(n * tabica, n * huella)
    cyl("pasamanos", 0.018, largo, (ancho / 2 - 0.05, n * huella / 2, n * tabica / 2 + 0.95), m["acero"], 12,
        rot=(-(math.radians(90) - ang), 0, 0))
    for i in range(0, n, 3):
        box(f"barrote_{i}", (0.012, 0.012, 0.92), (ancho / 2 - 0.05, i * huella + huella / 2, (i + 1) * tabica + 0.46),
            m["acero"])


def retrato_familiar(m):
    """E11-01: marco de retrato familiar. El material "foto_retrato" se cambia por la foto de cada vuelta."""
    W, H = 0.5, 0.62
    box("marco", (W, 0.035, H), (0, 0, H / 2), m["marco"], 0.006)
    box("paspartu", (W - 0.07, 0.006, H - 0.07), (0, 0.016, H / 2), m["crema"])
    box("foto", (W - 0.16, 0.004, H - 0.18), (0, 0.02, H / 2), m["foto"])


def llave_etiqueta(m):
    """E11-02: llave de latón con etiqueta de papel atada."""
    torus("ojo", 0.012, 0.0028, (0, 0, 0.003), m["laton"])
    box("cana", (0.045, 0.0045, 0.003), (0.034, 0, 0.003), m["laton"])
    for i, h in enumerate((0.007, 0.004, 0.009)):
        box(f"diente_{i}", (0.005, h, 0.003), (0.045 + i * 0.007, -0.002 - h / 2, 0.003), m["laton"])
    box("etiqueta", (0.045, 0.028, 0.0006), (-0.04, -0.01, 0.0005), m["papel"], 0.0)
    torus("arandela", 0.003, 0.0006, (-0.02, -0.01, 0.001), m["laton"])


OBJETOS = [
    ("sofa_salon", sofa_salon),
    ("mesa_centro_cristal", mesa_centro_cristal),
    ("tele_crt_mueble", tele_crt),
    ("lampara_pie", lampara_pie),
    ("tumbona_piscina", tumbona_piscina),
    ("sillon_hipnosis", sillon_hipnosis),
    ("escritorio_cristal", escritorio_cristal),
    ("metronomo", metronomo),
    ("puerta_siete_cerraduras", puerta_siete_cerraduras),
    ("casa_exterior", casa_exterior),
    ("maqueta_casa", maqueta_casa),
    ("isla_cocina", isla_cocina),
    ("cama_nino", cama_nino),
    ("reloj_bolsillo", reloj_bolsillo),
    ("farola", farola),
    ("escalera_flotante", escalera_flotante),
    ("retrato_familiar", retrato_familiar),
    ("llave_etiqueta", llave_etiqueta),
]

if __name__ == "__main__":
    bpy.ops.wm.read_factory_settings(use_empty=True)
    materiales = M()
    solo = args[1:] if len(args) > 1 else None
    for nombre, f in OBJETOS:
        if solo and nombre not in solo:
            continue
        clear()
        f(materiales)
        export(nombre)

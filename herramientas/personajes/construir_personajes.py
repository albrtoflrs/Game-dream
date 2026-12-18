"""Construye los personajes del juego en Blender a partir del cuerpo base de MakeHuman (CC0).

Uso (Blender sin ventana):
    blender -b --factory-startup --python herramientas/personajes/construir_personajes.py -- <carpeta_makehuman> <carpeta_salida>

La carpeta de MakeHuman se descarga con descargar_makehuman.sh. Genera:
    adrian.glb      Adrián Vela: 1,95 m, delgado, cuello largo, traje azul marino, guantes blancos.
    inquilino.glb   El Inquilino: 2,05 m, traje beige, corbata, cara simétrica, aro de llaves.
    residente.glb   Los Residentes: maniquí liso, sin rasgos.

Cómo se "viste" el cuerpo: cada vértice pertenece a una zona según el hueso que más lo
mueve (torso, piernas, manos, pies, cabeza…). Cada zona recibe un material y se infla
unos milímetros (la tela). Los detalles de la cara (cejas, labios, ojeras) se pintan con
colores de vértice. Sin texturas: el modelo pesa muy poco y carga rápido en el móvil.
"""

import json
import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Vector
from mathutils.bvhtree import BVHTree

ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
MH = ARGS[0] if ARGS else "makehuman"
OUT = ARGS[1] if len(ARGS) > 1 else "assets/modelos"

# ---------------------------------------------------------------------------
# Esqueleto simplificado: (nombre, articulación de inicio, articulación de fin, padre, huesos de MakeHuman que absorbe)
# ---------------------------------------------------------------------------
SKELETON = [
    ("root", "root____head", "root____tail", None, ["root"]),
    ("spine05", "spine05____head", "spine05____tail", "root", ["spine05"]),
    ("spine04", "spine04____head", "spine04____tail", "spine05", ["spine04"]),
    ("spine03", "spine03____head", "spine03____tail", "spine04", ["spine03"]),
    ("spine02", "spine02____head", "spine02____tail", "spine03", ["spine02", "breast.L", "breast.R"]),
    ("spine01", "spine01____head", "spine01____tail", "spine02", ["spine01"]),
    ("neck", "neck01____head", "neck03____tail", "spine01", ["neck01", "neck02", "neck03"]),
    ("head", "head____head", "head____tail", "neck", ["head"]),
]
for s in ("L", "R"):
    SKELETON += [
        (f"clavicle.{s}", f"clavicle.{s}____head", f"shoulder01.{s}____tail", "spine01", [f"clavicle.{s}", f"shoulder01.{s}"]),
        (f"upperarm.{s}", f"upperarm01.{s}____head", f"upperarm02.{s}____tail", f"clavicle.{s}", [f"upperarm01.{s}", f"upperarm02.{s}"]),
        (f"lowerarm.{s}", f"lowerarm01.{s}____head", f"lowerarm02.{s}____tail", f"upperarm.{s}", [f"lowerarm01.{s}", f"lowerarm02.{s}"]),
        (f"hand.{s}", f"wrist.{s}____head", f"wrist.{s}____tail", f"lowerarm.{s}", [f"wrist.{s}"]),
        (f"pelvis.{s}", f"pelvis.{s}____head", f"pelvis.{s}____tail", "root", [f"pelvis.{s}"]),
        (f"upperleg.{s}", f"upperleg01.{s}____head", f"upperleg02.{s}____tail", f"pelvis.{s}", [f"upperleg01.{s}", f"upperleg02.{s}"]),
        (f"lowerleg.{s}", f"lowerleg01.{s}____head", f"lowerleg02.{s}____tail", f"upperleg.{s}", [f"lowerleg01.{s}", f"lowerleg02.{s}"]),
        (f"foot.{s}", f"foot.{s}____head", f"foot.{s}____tail", f"lowerleg.{s}", [f"foot.{s}"]),
    ]

# Zonas del cuerpo según el hueso simplificado dominante.
ZONE_OF_BONE = {
    "root": "hips", "spine05": "torso", "spine04": "torso", "spine03": "torso", "spine02": "torso",
    "spine01": "torso", "neck": "neck", "head": "head",
}
for s in ("L", "R"):
    ZONE_OF_BONE.update({
        f"clavicle.{s}": "torso", f"upperarm.{s}": "arm", f"lowerarm.{s}": "arm", f"hand.{s}": "hand",
        f"pelvis.{s}": "hips", f"upperleg.{s}": "leg", f"lowerleg.{s}": "leg", f"foot.{s}": "foot",
    })

# ---------------------------------------------------------------------------
# Personajes
# ---------------------------------------------------------------------------
CHARACTERS = {
    "adrian": dict(
        height=1.95, male=1.0, age=0.2, thin=0.9, tall=0.7, neck_stretch=0.035, mannequin=False,
        skin=(0.80, 0.68, 0.61), suit=(0.055, 0.065, 0.12), shirt=(0.9, 0.9, 0.88), tie=None,
        gloves=(0.93, 0.93, 0.91), shoes=(0.02, 0.02, 0.022), hair=(0.025, 0.022, 0.02),
        iris=(0.52, 0.57, 0.6), brows=(0.06, 0.05, 0.045), smile=0.0, keys=False,
        dark_circles=0.35, part=0.03, watch=False, cloth=False,
    ),
    "inquilino": dict(
        height=2.05, male=1.0, age=0.0, thin=0.8, tall=1.0, neck_stretch=0.02, mannequin=False,
        skin=(0.82, 0.71, 0.63), suit=(0.55, 0.47, 0.34), shirt=(0.93, 0.92, 0.89), tie=(0.3, 0.2, 0.12),
        gloves=(0.94, 0.94, 0.92), shoes=(0.02, 0.02, 0.02), hair=(0.12, 0.08, 0.055),
        iris=(0.45, 0.5, 0.42), brows=(0.14, 0.1, 0.07), smile=1.0, keys=True,
        dark_circles=0.0, part=None, watch=False, cloth=True,
    ),
    "elias": dict(
        height=1.78, male=1.0, age=0.0, thin=1.0, tall=0.0, neck_stretch=0.0, mannequin=False,
        skin=(0.74, 0.62, 0.56), suit=(0.42, 0.5, 0.6), trousers=(0.55, 0.48, 0.36), shirt=(0.42, 0.5, 0.6),
        tie=None, gloves=(0.74, 0.62, 0.56), shoes=(0.85, 0.85, 0.83), hair=(0.03, 0.025, 0.022),
        iris=(0.2, 0.15, 0.12), brows=(0.05, 0.04, 0.035), smile=0.0, keys=False,
        dark_circles=0.3, part=-0.025, watch=False, cloth=False,
        jacket=False, checks=True, eyes_closed=True, wristband=True,
    ),
    "residente": dict(
        height=1.80, male=0.5, age=0.0, thin=0.4, tall=0.2, neck_stretch=0.0, mannequin=True,
        skin=(0.80, 0.76, 0.70), suit=None, shirt=None, tie=None, gloves=None, shoes=None, hair=None,
        iris=None, brows=None, smile=0.0, keys=False, dark_circles=0.0,
        part=None, watch=False, cloth=False,
    ),
}

# Imágenes de referencia para pintar la textura (coordenadas en píxeles de cada imagen).
# face: hoja de expresiones (ojo derecho del personaje = izquierdo en la imagen, ojo izquierdo, boca).
# body: hoja de vistas (centro de la vista de frente, de la de espalda y alturas de cabeza, ojos,
#       base del cuello, entrepierna y suelo).
REFS_DIR = os.path.join("generadas", "tanda1")
REFS = {
    "adrian": dict(
        face=("P01-adrian-cara.jpg", (150, 225), (228, 225), (190, 302)),
        body=("P01-adrian-hoja.jpg", 194, 840, dict(top=97, eyes=130, collar=180, crotch=370, floor=700)),
        # Perfil (mira a la derecha): centro del torso y de la cabeza.
        side=(508, 522),
        # Brazos (hombro, codo, muñeca) en la vista de frente y de espalda, para cada lado.
        arms=dict(
            front=dict(R=((122, 198), (100, 290), (76, 342)), L=((268, 198), (290, 290), (314, 342))),
            back=dict(L=((772, 198), (746, 290), (722, 344)), R=((910, 198), (935, 290), (958, 344))),
        ),
    ),
    "inquilino": dict(
        face=("P04-inquilino-cara.jpg", (256, 186), (308, 186), (283, 236)),
        body=("P04-inquilino-hoja.jpg", 197, 840, dict(top=92, eyes=127, collar=172, crotch=360, floor=698)),
        side=(506, 520),
        arms=dict(
            front=dict(R=((128, 190), (119, 270), (122, 345)), L=((268, 190), (279, 270), (273, 345))),
            back=dict(L=((773, 190), (765, 270), (769, 345)), R=((906, 190), (915, 270), (911, 345))),
        ),
    ),
}
TEX_SIZE = 1024

# Inflado de cada zona (metros): el grosor de la ropa.
INFLATE = {"torso": 0.017, "arm": 0.013, "hips": 0.016, "leg": 0.013, "foot": 0.010, "hand": 0.002,
           "neck": 0.004, "head": 0.0}


# ---------------------------------------------------------------------------
# Lectura de MakeHuman
# ---------------------------------------------------------------------------
def read_obj(path):
    verts, uvs, faces, group = [], [], [], None
    for line in open(path, encoding="utf-8", errors="replace"):
        if line.startswith("v "):
            verts.append([float(x) for x in line.split()[1:4]])
        elif line.startswith("vt "):
            uvs.append([float(x) for x in line.split()[1:3]])
        elif line.startswith("g "):
            group = line.split()[1]
        elif line.startswith("f "):
            parts = [p.split("/") for p in line.split()[1:]]
            idx = [int(p[0]) - 1 for p in parts]
            uv = [int(p[1]) - 1 if len(p) > 1 and p[1] else -1 for p in parts]
            faces.append((group, idx, uv))
    return np.array(verts, dtype=np.float64), np.array(uvs, dtype=np.float64), faces


def load_image(path):
    """Imagen como matriz (alto, ancho, 3) en sRGB, con la fila 0 arriba."""
    img = bpy.data.images.load(os.path.abspath(path))
    w, h = img.size
    px = np.empty(w * h * 4, dtype=np.float32)
    img.pixels.foreach_get(px)
    return px.reshape(h, w, 4)[::-1, :, :3].copy()


def to_srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def bake_reference_texture(name, V, N, F, FUV, UV, vzone, lin_color, ao, eye_l, eye_r, eye_y, mouth_y, collar_y, crotch_y, height, joints_pos):
    """Pinta una textura proyectando las imágenes de referencia sobre el modelo.

    Para cada píxel de la textura se busca el punto del cuerpo que le corresponde
    (rasterizando los triángulos en el espacio UV) y se toma su color de la vista
    de frente, de espalda o de la cara, según hacia dónde mire. Lo que las imágenes
    no cubren bien (brazos, manos, costados) conserva el color calculado.
    """
    ref = REFS[name]
    face_img = load_image(os.path.join(REFS_DIR, ref["face"][0]))
    body_img = load_image(os.path.join(REFS_DIR, ref["body"][0]))
    _, eye_r_px, eye_l_px, mouth_px = ref["face"]
    _, cx_front, cx_back, lm = ref["body"]
    bg = body_img[8, 8]
    # Máscara de la figura, recortada unos píxeles para no tomar color del fondo ni del contorno.
    mask = np.linalg.norm(body_img - bg, axis=2) > 0.06
    for _ in range(4):
        mask = mask & np.roll(mask, 1, 0) & np.roll(mask, -1, 0) & np.roll(mask, 1, 1) & np.roll(mask, -1, 1)

    # Cara: escala horizontal por la distancia entre ojos, vertical por ojos-boca.
    face_mid = np.array([(eye_r_px[0] + eye_l_px[0]) / 2, (eye_r_px[1] + eye_l_px[1]) / 2])
    sx_face = (eye_l_px[0] - eye_r_px[0]) / abs(eye_l[0] - eye_r[0])
    sy_face = (mouth_px[1] - face_mid[1]) / (eye_y - mouth_y)
    # Cuerpo: alturas por tramos (suelo, entrepierna, cuello, ojos, cabeza).
    model_y = np.array([0.0, crotch_y, collar_y, eye_y, height])
    image_y = np.array([lm["floor"], lm["crotch"], lm["collar"], lm["eyes"], lm["top"]], dtype=float)
    s_body = (lm["floor"] - lm["top"]) / height

    side_cx_torso, side_cx_head = ref["side"]
    spine_z, head_z = joints_pos["spine_z"], joints_pos["head_z"]
    prof_y = [0.0, collar_y, eye_y, height]

    def side_u(P):
        cx = np.interp(P[:, 1], prof_y, [side_cx_torso, side_cx_torso, side_cx_head, side_cx_head])
        zc = np.interp(P[:, 1], prof_y, [spine_z, spine_z, head_z, head_z])
        return cx + (P[:, 2] - zc) * s_body

    def arm_uv(P, side, view):
        """Proyecta puntos del brazo siguiendo sus huesos (hombro-codo-muñeca)."""
        sh, el, wr = joints_pos[f"arm_{side}"]
        img_pts = [np.array(p, dtype=float) for p in ref["arms"][view][side]]
        best_d = np.full(len(P), np.inf)
        out = np.zeros((len(P), 2))
        for (a, b), (ia, ib) in (((sh, el), (img_pts[0], img_pts[1])), ((el, wr), (img_pts[1], img_pts[2]))):
            ab = b - a
            t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1.15)
            closest = a + np.outer(t, ab)
            r = P - closest
            d = np.linalg.norm(r, axis=1)
            bone_dir = ab / np.linalg.norm(ab)
            lat = np.cross(bone_dir, np.array([0.0, 0.0, 1.0]))
            lat /= np.linalg.norm(lat) + 1e-9
            amount = r @ lat
            seg = ib - ia
            perp = np.array([-seg[1], seg[0]]) / (np.linalg.norm(seg) + 1e-9)
            lat_img = np.array([lat[0], -lat[1]]) if view == "front" else np.array([-lat[0], -lat[1]])
            if perp @ lat_img < 0:
                perp = -perp
            uv = ia + np.outer(t, seg) + np.outer(amount * s_body, perp)
            better = d < best_d
            out[better] = uv[better]
            best_d[better] = d[better]
        return out[:, 0], out[:, 1]

    def sample(img, u, v):
        h, w, _ = img.shape
        ui = np.clip(np.round(u).astype(int), 0, w - 1)
        vi = np.clip(np.round(v).astype(int), 0, h - 1)
        return img[vi, ui]

    def smoothstep(a, b, x):
        t = np.clip((x - a) / (b - a), 0, 1)
        return t * t * (3 - 2 * t)

    S = TEX_SIZE
    tex = np.zeros((S, S, 3), dtype=np.float32)
    filled = np.zeros((S, S), dtype=bool)
    proc = to_srgb(lin_color)
    for f, fu in zip(F, FUV):
        if min(fu) < 0:
            continue
        tris = [(0, 1, 2)] + ([(0, 2, 3)] if len(f) == 4 else [])
        zones = [vzone[i] for i in f]
        zone = max(set(zones), key=zones.count)
        for a, b, c in tris:
            vi = [f[a], f[b], f[c]]
            uv = UV[[fu[a], fu[b], fu[c]]] * [S, S]
            uv[:, 1] = S - uv[:, 1]
            x0, y0 = np.floor(uv.min(axis=0)).astype(int)
            x1, y1 = np.ceil(uv.max(axis=0)).astype(int)
            x0, y0 = max(x0, 0), max(y0, 0)
            x1, y1 = min(x1, S - 1), min(y1, S - 1)
            if x1 < x0 or y1 < y0:
                continue
            gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
            p0, p1, p2 = uv
            d = (p1[1] - p2[1]) * (p0[0] - p2[0]) + (p2[0] - p1[0]) * (p0[1] - p2[1])
            if abs(d) < 1e-12:
                continue
            l0 = ((p1[1] - p2[1]) * (gx - p2[0]) + (p2[0] - p1[0]) * (gy - p2[1])) / d
            l1 = ((p2[1] - p0[1]) * (gx - p2[0]) + (p0[0] - p2[0]) * (gy - p2[1])) / d
            l2 = 1 - l0 - l1
            inside = (l0 >= -0.02) & (l1 >= -0.02) & (l2 >= -0.02)
            if not inside.any():
                continue
            L = np.stack([l0[inside], l1[inside], l2[inside]], axis=1)
            P = L @ V[vi]
            Nn = L @ N[vi]
            Nn /= np.linalg.norm(Nn, axis=1, keepdims=True) + 1e-9
            base = L @ proc[vi]
            occ = L @ ao[vi]
            col = base.copy()
            if zone in ("head",):
                u = face_mid[0] + P[:, 0] * sx_face
                v = face_mid[1] - (P[:, 1] - eye_y) * sy_face
                w = smoothstep(0.35, 0.7, Nn[:, 2])
                c_face = sample(face_img, u, v)
                # Laterales de la cabeza (pelo, orejas): vista de perfil.
                ws = smoothstep(0.25, 0.7, np.abs(Nn[:, 0])) * (1 - w)
                vs = np.interp(P[:, 1], model_y, image_y)
                us = side_u(P)
                ws *= sample(mask[..., None].astype(np.float32), us, vs)[:, 0]
                col = col * (1 - ws[:, None]) + sample(body_img, us, vs) * ws[:, None]
                col = col * (1 - w[:, None]) + c_face * w[:, None]
                # Nuca: de la vista de espalda.
                wb = smoothstep(0.15, 0.5, -Nn[:, 2])
                vb = np.interp(P[:, 1], model_y, image_y)
                c_back = sample(body_img, cx_back - P[:, 0] * s_body, vb)
                col = col * (1 - wb[:, None]) + c_back * wb[:, None]
            elif zone in ("neck", "torso", "hips", "leg"):
                vb = np.interp(P[:, 1], model_y, image_y)
                wf = smoothstep(0.2, 0.55, Nn[:, 2])
                wb = smoothstep(0.2, 0.55, -Nn[:, 2])
                uf, ub = cx_front + P[:, 0] * s_body, cx_back - P[:, 0] * s_body
                c_f = sample(body_img, uf, vb)
                c_b = sample(body_img, ub, vb)
                # Si cae en el fondo o en el contorno de la figura, no se usa.
                wf *= sample(mask[..., None].astype(np.float32), uf, vb)[:, 0]
                wb *= sample(mask[..., None].astype(np.float32), ub, vb)[:, 0]
                col = col * (1 - wf[:, None]) + c_f * wf[:, None]
                col = col * (1 - wb[:, None]) + c_b * wb[:, None]
                ws = smoothstep(0.35, 0.8, np.abs(Nn[:, 0])) * (1 - np.maximum(wf, wb))
                us = side_u(P)
                ws *= sample(mask[..., None].astype(np.float32), us, vb)[:, 0]
                col = col * (1 - ws[:, None]) + sample(body_img, us, vb) * ws[:, None]
            elif zone == "arm":
                side = "L" if P[:, 0].mean() > 0 else "R"
                for view, sign in (("front", 1.0), ("back", -1.0)):
                    u, v = arm_uv(P, side, view)
                    w = smoothstep(-0.1, 0.45, sign * Nn[:, 2])
                    w *= sample(mask[..., None].astype(np.float32), u, v)[:, 0]
                    col = col * (1 - w[:, None]) + sample(body_img, u, v) * w[:, None]
            # La oclusión ambiental se aplica suave: las imágenes ya traen su sombreado.
            col *= (0.7 + 0.3 * np.clip(occ, 0, 1))[:, None]
            ys, xs = np.nonzero(inside)
            tex[ys + y0, xs + x0] = col
            filled[ys + y0, xs + x0] = True
    # Rellena los huecos entre islas UV para que no se vean costuras al filtrar.
    for _ in range(6):
        empty = ~filled
        if not empty.any():
            break
        acc = np.zeros_like(tex)
        cnt = np.zeros((S, S), dtype=np.float32)
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            sh = np.roll(np.roll(tex, dy, 0), dx, 1)
            shf = np.roll(np.roll(filled, dy, 0), dx, 1)
            acc += sh * shf[..., None]
            cnt += shf
        grow = empty & (cnt > 0)
        tex[grow] = acc[grow] / cnt[grow][:, None]
        filled |= grow
    img = bpy.data.images.new(name + "_tex", S, S, alpha=False)
    rgba = np.concatenate([tex[::-1], np.ones((S, S, 1), dtype=np.float32)], axis=2)
    img.pixels.foreach_set(rgba.ravel())
    img.file_format = "JPEG"
    img.filepath_raw = os.path.abspath(os.path.join(OUT, f"{name}_textura.jpg"))
    os.makedirs(OUT, exist_ok=True)
    scene_settings = bpy.context.scene.render.image_settings
    scene_settings.quality = 88
    img.save()
    return img


def read_target(path):
    data = {}
    for line in open(path):
        if line.startswith("#") or not line.strip():
            continue
        i, x, y, z = line.split()
        data[int(i)] = (float(x), float(y), float(z))
    return data


def apply_target(verts, target, weight):
    for i, d in target.items():
        verts[i] += np.array(d) * weight


def rotate_about(points, origin, axis, angle):
    """Rota puntos alrededor de un eje que pasa por `origin` (fórmula de Rodrigues)."""
    k = axis / (np.linalg.norm(axis) + 1e-12)
    p = points - origin
    cos, sin = math.cos(angle), math.sin(angle)
    return origin + p * cos + np.cross(k, p) * sin + np.outer(p @ k, k) * (1 - cos)


def curl_fingers(verts, skel, weights_src):
    joints = skel["joints"]
    jp = lambda j: verts[joints[j]].mean(axis=0)
    for side in ("L", "R"):
        for finger in range(1, 6):
            angles = (0.12, 0.18, 0.12) if finger == 1 else (0.32, 0.42, 0.3)
            for seg in range(1, 4):
                bone = f"finger{finger}-{seg}.{side}"
                if bone not in skel["bones"]:
                    continue
                head, tail = jp(skel["bones"][bone]["head"]), jp(skel["bones"][bone]["tail"])
                # Vértices de este segmento y de los siguientes (se mueven juntos).
                amount = {}
                for later in range(seg, 4):
                    for vi, w in weights_src.get(f"finger{finger}-{later}.{side}", []):
                        amount[vi] = min(1.0, amount.get(vi, 0.0) + (w if later == seg else 1.0))
                if not amount:
                    continue
                idx = np.array(list(amount))
                wts = np.array([amount[i] for i in idx])
                # Eje de flexión: perpendicular al dedo y a la "anchura" de la mano;
                # el signo se elige para que la yema baje (hacia la palma en la pose en A).
                across = jp(f"finger2-1.{side}____head") - jp(f"finger5-1.{side}____head")
                axis = np.cross(tail - head, across)
                tip = tail
                if rotate_about(tip[None], head, axis, 0.3)[0][1] > tip[1]:
                    axis = -axis
                for i, w in zip(idx, wts):
                    verts[i] = rotate_about(verts[i][None], head, axis, angles[seg - 1] * w)[0]


# ---------------------------------------------------------------------------
# Construcción
# ---------------------------------------------------------------------------
def build(name, cfg):
    verts, uvs, faces = read_obj(os.path.join(MH, "base.obj"))
    skel = json.load(open(os.path.join(MH, "default.mhskel")))
    weights_src = json.load(open(os.path.join(MH, "default_weights.mhw")))["weights"]

    # Formas: sexo y edad, delgadez y estatura (archivos "target" de MakeHuman).
    target = lambda f, w: w and apply_target(verts, read_target(os.path.join(MH, f)), w)
    target("caucasian-male-young.target", cfg["male"] * (1 - cfg["age"]))
    target("caucasian-male-old.target", cfg["male"] * cfg["age"])
    target("universal-male-young-minmuscle-minweight.target", cfg["thin"])
    target("male-young-averagemuscle-minweight-maxheight.target", cfg["tall"])

    # De decímetros a metros; pies en el suelo, centrado.
    verts *= 0.1
    body_ids = sorted({i for g, f, _ in faces if g == "body" for i in f})
    body = verts[body_ids]
    verts[:, 1] -= body[:, 1].min()
    verts[:, 0] -= (body[:, 0].min() + body[:, 0].max()) * 0.5
    verts[:, 2] -= np.median(body[:, 2])

    joints = skel["joints"]
    jpos = lambda j: verts[joints[j]].mean(axis=0)

    # Cuello largo: estira todo lo que queda por encima de la base del cuello.
    neck_lo, neck_hi = jpos("neck01____head")[1], jpos("neck03____tail")[1]
    if cfg["neck_stretch"]:
        t = np.clip((verts[:, 1] - neck_lo) / (neck_hi - neck_lo), 0.0, 1.0)
        t = t * t * (3 - 2 * t)
        verts[:, 1] += t * cfg["neck_stretch"]

    # Estatura exacta.
    top = verts[body_ids][:, 1].max()
    verts *= cfg["height"] / (top + (0.012 if not cfg["mannequin"] else 0.0))

    # Manos relajadas: los dedos se curvan un poco hacia la palma (no abiertos como en la pose de modelado).
    curl_fingers(verts, skel, weights_src)

    # Pesos agrupados en el esqueleto simplificado.
    owner = {}
    for kept, _, _, _, absorbs in SKELETON:
        for b in absorbs:
            owner[b] = kept
    def kept_of(bone):
        while bone not in owner:
            bone = skel["bones"][bone]["parent"]
        return owner[bone]
    nv = len(verts)
    bone_names = [b[0] for b in SKELETON]
    W = np.zeros((nv, len(bone_names)))
    for bone, lst in weights_src.items():
        k = bone_names.index(kept_of(bone))
        for vi, w in lst:
            W[vi, k] += w

    # Solo la malla del cuerpo (y los ojos, que se añaden después).
    used = sorted({i for g, f, _ in faces if g == "body" for i in f})
    remap = {old: new for new, old in enumerate(used)}
    V = verts[used].copy()
    Wb = W[used]
    F = [[remap[i] for i in f] for g, f, _ in faces if g == "body"]
    FUV = [uv for g, f, uv in faces if g == "body"]

    # Zona dominante de cada vértice.
    zone_w = {}
    for k, b in enumerate(bone_names):
        z = ZONE_OF_BONE[b]
        zone_w[z] = zone_w.get(z, 0) + Wb[:, k]
    zones = list(zone_w)
    zone_idx = np.argmax(np.stack([zone_w[z] for z in zones], axis=1), axis=1)
    vzone = np.array(zones)[zone_idx]

    # Normales por vértice.
    N = np.zeros_like(V)
    for f in F:
        p = V[f]
        n = np.cross(p[1] - p[0], p[2] - p[0])
        if len(f) == 4:
            n += np.cross(p[2] - p[0], p[3] - p[0])
        N[f] += n
    N /= np.linalg.norm(N, axis=1, keepdims=True) + 1e-9

    # Vecinos (para suavizar).
    nbrs = [set() for _ in range(len(V))]
    for f in F:
        for a in range(len(f)):
            nbrs[f[a]].add(f[a - 1])
            nbrs[f[a]].add(f[(a + 1) % len(f)])
    nbrs = [list(s) for s in nbrs]

    def smooth_field(values, iters):
        for _ in range(iters):
            values = np.array([values[n].mean(axis=0) if n else values[i] for i, n in enumerate(nbrs)])
        return values

    eye_l, eye_r = jpos("eye.L____head"), jpos("eye.R____head")
    head_c = (eye_l + eye_r) * 0.5
    eye_y = head_c[1]
    pelvis_y = (jpos("upperleg01.L____head")[1] + jpos("upperleg01.R____head")[1]) * 0.5
    collar_y = jpos("neck01____head")[1] + 0.018 + (cfg["neck_stretch"] * 0.25)

    # Materiales por vértice.
    mat_of = np.array(["skin"] * len(V), dtype=object)
    if not cfg["mannequin"]:
        for i, (p, z) in enumerate(zip(V, vzone)):
            if z in ("torso", "arm"):
                mat_of[i] = "suit"
            elif z == "hips":
                mat_of[i] = "suit" if p[1] > pelvis_y - 0.11 else "trousers"
            elif z == "leg":
                # La chaqueta también cubre lo alto de los muslos (y la cadera por detrás).
                mat_of[i] = "suit" if p[1] > pelvis_y - 0.11 and abs(p[0]) > 0.035 else "trousers"
            elif z == "foot":
                mat_of[i] = "shoes"
            elif z == "hand":
                mat_of[i] = "gloves"
            elif z == "neck":
                mat_of[i] = "shirt" if p[1] < collar_y else "skin"
        # La "V" de la camisa en el pecho (y la corbata del Inquilino).
        v_bottom = collar_y - 0.24
        chest_z = jpos("spine02____head")[2]
        for i, p in enumerate(V):
            if cfg.get("jacket", True) and mat_of[i] == "suit" and v_bottom < p[1] < collar_y + 0.01 and N[i][2] > 0.25 and p[2] > chest_z:
                half = 0.075 * (p[1] - v_bottom) / (collar_y - v_bottom)
                if abs(p[0]) < half:
                    mat_of[i] = "tie" if cfg["tie"] and abs(p[0]) < 0.014 and p[1] < collar_y - 0.01 else "shirt"
        # Pelo: casquete peinado hacia atrás.
        for i, p in enumerate(V):
            if vzone[i] != "head":
                continue
            front = p[2] > head_c[2] + 0.03
            back = p[2] < head_c[2] - 0.035
            line = eye_y + (0.07 if front else (-0.005 if back else 0.035))
            if p[1] > line:
                mat_of[i] = "hair"

    # Bordes limpios entre materiales: cada zona se suaviza; el material lo decide la
    # mayor, y el color de cada vértice es la mezcla (transiciones suaves, sin dientes).
    kinds = sorted(set(mat_of.tolist()))
    ind = np.stack([(mat_of == k).astype(float) for k in kinds], axis=1)
    if not cfg["mannequin"]:
        ind = smooth_field(ind, 3)
        mat_of = np.array(kinds, dtype=object)[np.argmax(ind, axis=1)]
    ind /= ind.sum(axis=1, keepdims=True) + 1e-9
    print(name, {k: int((mat_of == k).sum()) for k in set(mat_of.tolist())})

    # Zapatos: los pies se alisan (sin dedos).
    if not cfg["mannequin"]:
        feet = np.where(vzone == "foot")[0]
        for _ in range(25):
            newV = V.copy()
            for i in feet:
                if nbrs[i]:
                    newV[i] = V[i] * 0.4 + V[nbrs[i]].mean(axis=0) * 0.6
            V = newV

    # Inflado de la ropa, suavizado para que no haya escalones.
    offs = np.array([INFLATE[z] if not cfg["mannequin"] else 0.0 for z in vzone])
    hair_v = mat_of == "hair"
    offs[hair_v] = 0.006 + 0.008 * np.clip((V[hair_v, 1] - eye_y - 0.05) / 0.06, 0, 1)
    if cfg.get("part") is not None:
        groove = hair_v & (np.abs(V[:, 0] - cfg["part"]) < 0.004) & (V[:, 1] > eye_y + 0.06)
        offs[groove] -= 0.003
    offs[mat_of == "skin"] = 0.0
    offs[mat_of == "shirt"] = np.maximum(offs[mat_of == "shirt"], 0.005)
    if not cfg["mannequin"] and not cfg.get("jacket", True):
        # Camisa (sin chaqueta): tela más fina pegada al cuerpo; pantalón algo holgado.
        offs[mat_of == "suit"] *= 0.45
        legs = mat_of == "trousers"
        offs[legs] += 0.004
    if not cfg["mannequin"] and cfg.get("jacket", True):
        # Faldón de la chaqueta: se separa de la cadera.
        waist_y = pelvis_y + 0.1
        skirt = (mat_of == "suit") & (V[:, 1] < waist_y)
        offs[skirt] += 0.05 * np.clip((waist_y - V[skirt, 1]) / 0.21, 0, 1) ** 1.2
        # Pantalón recto: la pierna se ensancha más donde es más estrecha (rodilla, tobillo).
        legs = mat_of == "trousers"
        knee_y = (jpos("lowerleg01.L____head")[1] + jpos("lowerleg01.R____head")[1]) * 0.5
        below = np.clip((knee_y + 0.15 - V[:, 1]) / 0.45, 0, 1)
        offs[legs] += 0.014 * below[legs]
        # Hombreras.
        sh = np.zeros(len(V))
        for side in ("L", "R"):
            c = jpos(f"shoulder01.{side}____tail")
            d = np.linalg.norm(V - c, axis=1)
            sh = np.maximum(sh, np.clip(1 - d / 0.09, 0, 1))
        offs += 0.012 * sh * (mat_of == "suit")
        # Solapas: un reborde a lo largo de la "V".
        v_bottom_ = collar_y - 0.24
        chest_z_ = jpos("spine02____head")[2]
        for i, p in enumerate(V):
            if mat_of[i] == "suit" and v_bottom_ < p[1] < collar_y and p[2] > chest_z_ and N[i][2] > 0.2:
                half = 0.075 * (p[1] - v_bottom_) / (collar_y - v_bottom_)
                if abs(p[0]) - half < 0.02:
                    offs[i] += 0.006
    offs = smooth_field(offs, 5)
    V = V + N * offs[:, None]

    # Residentes: cara sin rasgos (se alisa la parte delantera de la cabeza).
    if cfg["mannequin"]:
        face = np.where((vzone == "head") & (V[:, 2] > head_c[2] - 0.02) & (V[:, 1] < eye_y + 0.06))[0]
        face_set = set(face.tolist())
        for _ in range(60):
            newV = V.copy()
            for i in face:
                n = nbrs[i]
                if n:
                    newV[i] = V[i] * 0.3 + V[n].mean(axis=0) * 0.7
            V = newV

    # Residentes: juntas de maniquí (aros finos en las articulaciones).
    seams = np.zeros(len(V), dtype=bool)
    if cfg["mannequin"]:
        rings = [("neck01____head", "neck01____tail", 0.09)]
        for sd in ("L", "R"):
            rings += [(f"upperarm01.{sd}____head", f"upperarm01.{sd}____tail", 0.08),
                      (f"lowerarm01.{sd}____head", f"lowerarm01.{sd}____tail", 0.06),
                      (f"wrist.{sd}____head", f"wrist.{sd}____tail", 0.05),
                      (f"upperleg01.{sd}____head", f"upperleg01.{sd}____tail", 0.1),
                      (f"lowerleg01.{sd}____head", f"lowerleg01.{sd}____tail", 0.08),
                      (f"foot.{sd}____head", f"foot.{sd}____tail", 0.07)]
        rings.append(("spine03____head", "spine03____tail", 0.2))
        for h, t, radius in rings:
            c0, c1 = jpos(h), jpos(t)
            axis = (c1 - c0) / (np.linalg.norm(c1 - c0) + 1e-9)
            d = V - c0
            along = d @ axis
            radial = np.linalg.norm(d - np.outer(along, axis), axis=1)
            seams |= (np.abs(along) < 0.0035) & (radial < radius)

    # Oclusión ambiental: 24 rayos por vértice; cuantos más chocan con el cuerpo
    # a menos de 15 cm, más oscuro (axilas, cuello, entre las piernas, pliegues).
    tree = BVHTree.FromPolygons([tuple(p) for p in V], F)
    rng = np.random.default_rng(7)
    dirs = rng.normal(size=(24, 3))
    dirs /= np.linalg.norm(dirs, axis=1, keepdims=True)
    AO = np.ones(len(V))
    for i in range(len(V)):
        n = N[i]
        hits = 0
        total = 0
        origin = Vector(V[i] + n * 0.002)
        for d in dirs:
            if d @ n < 0:
                d = -d
            total += 1
            loc, _, _, _ = tree.ray_cast(origin, Vector(d), 0.15)
            if loc is not None:
                hits += 1
        AO[i] = 1.0 - hits / max(total, 1)
    AO = smooth_field(AO, 2)

    # Colores de vértice: albedo continuo (mezcla de zonas) x detalles.
    mann = cfg["mannequin"]
    zone_color = {
        "skin": cfg["skin"], "suit": cfg["suit"] or cfg["skin"], "trousers": cfg.get("trousers") or cfg["suit"] or cfg["skin"],
        "shirt": cfg["shirt"] or cfg["skin"], "tie": cfg["tie"] or cfg["skin"], "gloves": cfg["gloves"] or cfg["skin"],
        "shoes": cfg["shoes"] or cfg["skin"], "hair": cfg["hair"] or cfg["skin"],
    }
    A = ind @ np.array([zone_color[k] for k in kinds])
    C = np.ones((len(V), 3)) * (0.35 + 0.65 * np.clip(AO, 0, 1) ** 0.9)[:, None]
    C[seams] *= 0.5
    if not cfg["mannequin"]:
        oris = np.zeros(len(V))
        for b, lst in weights_src.items():
            if b.startswith("oris"):
                for vi, w in lst:
                    if vi in remap:
                        oris[remap[vi]] += w
        lips = np.clip(oris * 1.6, 0, 1)
        C = C * (1 - lips[:, None] * 0.25) + lips[:, None] * np.array([0.95, 0.72, 0.7]) * 0.25
        for eye in (eye_l, eye_r):
            d = V - eye
            front = V[:, 2] > eye[2] - 0.01
            brow = front & (d[:, 1] > 0.013) & (d[:, 1] < 0.024) & (np.abs(d[:, 0]) < 0.024)
            fall = np.clip(1 - np.abs(d[:, 0]) / 0.026, 0, 1)
            k = (brow * fall)[:, None]
            C = C * (1 - k * 0.85) + k * 0.85 * np.array(cfg["brows"]) / np.array(cfg["skin"])
            under = front & (d[:, 1] < -0.007) & (d[:, 1] > -0.022) & (np.abs(d[:, 0]) < 0.017)
            C[under] *= 1 - cfg["dark_circles"] * 0.3
            # Cuencas de los ojos y pómulos algo hundidos: más modelado en la cara.
            r = np.linalg.norm(d[:, :2], axis=1)
            socket = front & (r < 0.026)
            C[socket] *= (0.82 + 0.18 * np.clip(r[socket] / 0.026, 0, 1))[:, None]
            # Línea de pestañas: oscura arriba, más suave abajo.
            rim = front & (r > 0.0105) & (r < 0.0128) & (vzone == "head")
            C[rim & (d[:, 1] > -0.001)] *= 0.5
            C[rim & (d[:, 1] <= -0.001)] *= 0.82
            cheek = front & (d[:, 1] < -0.03) & (d[:, 1] > -0.055) & (np.abs(d[:, 0]) < 0.03) & (vzone == "head")
            C[cheek] *= 0.9
        chest_z = jpos("spine02____head")[2]
        # Pelo: mechones peinados hacia atrás (líneas finas) y la raya.
        hv = np.where(ind[:, kinds.index("hair")] > 0.5)[0] if "hair" in kinds else np.array([], int)
        strands = 0.84 + 0.16 * (0.5 + 0.5 * np.sin(V[hv, 0] * 430 + 3.0 * np.sin(V[hv, 2] * 70)))
        C[hv] *= strands[:, None]
        if cfg.get("part") is not None:
            line = (np.abs(V[hv, 0] - cfg["part"]) < 0.0025) & (V[hv, 1] > eye_y + 0.06)
            C[hv[line]] *= 0.45
        # Pliegue en el borde del cuello de la camisa.
        crease = (vzone == "neck") & (np.abs(V[:, 1] - collar_y) < 0.004)
        C[crease] *= 0.6
        jacket = cfg.get("jacket", True)
        # Camisa de cuadros (Elías): líneas finas en dos direcciones sobre la tela.
        if cfg.get("checks"):
            cloth = (mat_of == "suit") | (vzone == "neck") & (mat_of == "shirt")
            gx = np.abs(np.sin(V[:, 0] * 105.0))
            gy = np.abs(np.sin(V[:, 1] * 105.0))
            lines = np.maximum(np.clip((gx - 0.9) * 10, 0, 1), np.clip((gy - 0.9) * 10, 0, 1))
            C[cloth] *= (1 - 0.35 * lines[cloth])[:, None]
            C[cloth] *= np.array([1.0, 1.0, 1.05])
        # Pulsera de hospital en la muñeca izquierda.
        if cfg.get("wristband"):
            w0, w1 = jpos("wrist.L____head"), jpos("lowerarm02.L____head")
            axis = (w0 - w1) / np.linalg.norm(w0 - w1)
            d = V - (w0 - axis * 0.035)
            band = (np.abs(d @ axis) < 0.009) & (np.linalg.norm(d - np.outer(d @ axis, axis), axis=1) < 0.06)
            A[band] = np.array([0.95, 0.95, 0.93])
        # Línea del bajo de la chaqueta (sombra donde acaba la tela).
        jacket_bottom = pelvis_y - 0.11 if jacket else -1.0
        hem = (mat_of == "suit") & (V[:, 1] < jacket_bottom + 0.012)
        C[hem] *= 0.45
        # Abertura de la chaqueta: una línea por el centro, de la "V" al bajo.
        opening = jacket & (mat_of == "suit") & (V[:, 2] > jpos("spine02____head")[2]) & (np.abs(V[:, 0]) < 0.005) \
            & (V[:, 1] < collar_y - 0.24) & (N[:, 2] > 0.3)
        C[opening] *= 0.5
        # Solapas: un trazo oscuro a lo largo de los bordes de la "V".
        v_bottom = collar_y - 0.24
        for i, p in enumerate(V if jacket else []):
            if mat_of[i] in ("suit", "shirt") and v_bottom - 0.02 < p[1] < collar_y and p[2] > chest_z and N[i][2] > 0.2:
                half = 0.075 * max(0.0, (p[1] - v_bottom)) / (collar_y - v_bottom)
                edge = abs(abs(p[0]) - half)
                if mat_of[i] == "suit" and edge < 0.007:
                    C[i] *= 0.4
                # Botones de la chaqueta bajo la "V".
                if mat_of[i] == "suit" and abs(p[0]) < 0.008 and any(abs(p[1] - (v_bottom - k * 0.07)) < 0.007 for k in (1, 2)):
                    C[i] *= 0.25
        # "V" de la camisa y corbata con borde suave (función continua de la posición).
        def smoothstep(a, b, x):
            t = np.clip((x - a) / (b - a), 0, 1)
            return t * t * (3 - 2 * t)
        vb = collar_y - 0.24
        front_chest = (V[:, 2] > chest_z) & (N[:, 2] > 0.15) & (vzone != "head")
        half = 0.075 * np.clip((V[:, 1] - vb) / (collar_y - vb), 0, 1)
        shirt_w = smoothstep(half + 0.0025, half - 0.0025, np.abs(V[:, 0])) * smoothstep(vb - 0.005, vb + 0.01, V[:, 1]) * front_chest
        shirt_w *= ind[:, kinds.index("suit")] + (ind[:, kinds.index("shirt")] if "shirt" in kinds else 0)
        shirt_w *= 1.0 if jacket else 0.0
        A = A * (1 - shirt_w[:, None]) + shirt_w[:, None] * np.array(cfg["shirt"])
        if cfg["tie"]:
            tie_w = smoothstep(0.016, 0.011, np.abs(V[:, 0])) * smoothstep(vb, vb + 0.02, V[:, 1]) * smoothstep(collar_y + 0.005, collar_y - 0.015, V[:, 1]) * front_chest
            A = A * (1 - tie_w[:, None]) + tie_w[:, None] * np.array(cfg["tie"])
        # Sonrisa congelada del Inquilino: comisuras hacia arriba y hacia fuera.
        if cfg["smile"]:
            mouth = V[np.argmax(oris)] if oris.max() > 0 else head_c - np.array([0, 0.07, -0.08])
            for i in np.where(oris > 0.15)[0]:
                dx = V[i][0] - mouth[0]
                V[i][1] += 0.004 * cfg["smile"] * min(1.0, (abs(dx) / 0.025) ** 2)
                V[i][0] += 0.0015 * cfg["smile"] * np.sign(dx)

    # Textura pintada con las imágenes de referencia (Adrián y el Inquilino).
    tex_image = None
    if name in REFS:
        oris_w = np.zeros(len(V))
        for b, lst in weights_src.items():
            if b.startswith("oris"):
                for vi, w in lst:
                    if vi in remap:
                        oris_w[remap[vi]] += w
        mouth_y = float((V[:, 1] * oris_w).sum() / (oris_w.sum() + 1e-9))
        ao_full = np.clip(AO, 0, 1)
        bpy.ops.wm.read_factory_settings(use_empty=True)
        tex_image = bake_reference_texture(
            name, V, N, F, FUV, uvs, vzone, A * C, ao_full, eye_l, eye_r, eye_y, mouth_y,
            collar_y, pelvis_y - 0.085, cfg["height"],
            dict(
                spine_z=float(jpos("spine02____head")[2]),
                head_z=float(head_c[2]),
                arm_L=(jpos("upperarm01.L____head"), jpos("lowerarm01.L____head"), jpos("wrist.L____head")),
                arm_R=(jpos("upperarm01.R____head"), jpos("lowerarm01.R____head"), jpos("wrist.R____head")),
            ),
        )

    palette = {
        "skin": (cfg["skin"], 0.75 if mann else 0.55, 0.0),
        "suit": (cfg["suit"] or cfg["skin"], 0.72, 0.0),
        "trousers": (cfg["suit"] or cfg["skin"], 0.72, 0.0),
        "shirt": (cfg["shirt"] or cfg["skin"], 0.65, 0.0),
        "tie": (cfg["tie"] or cfg["skin"], 0.5, 0.0),
        "gloves": (cfg["gloves"] or cfg["skin"], 0.8, 0.0),
        "shoes": (cfg["shoes"] or cfg["skin"], 0.18, 0.0),
        "hair": (cfg["hair"] or cfg["skin"], 0.32, 0.0),
        "eyes": ((1.0, 1.0, 1.0), 0.08, 0.0),
        "keys": ((0.72, 0.58, 0.3), 0.3, 1.0),
    }
    PALETTE_OF = lambda m: palette[m]

    # ------------------------------------------------------------------ Blender
    if tex_image is None:
        bpy.ops.wm.read_factory_settings(use_empty=True)
    to_b = lambda p: Vector((p[0], -p[2], p[1]))  # Y-arriba (MakeHuman/glTF) -> Z-arriba (Blender)

    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    bverts = [bm.verts.new(to_b(p)) for p in V]
    bm.verts.ensure_lookup_table()
    bm.verts.index_update()  # sin esto, todos los vértices tienen índice -1 al pintar
    names_mat = ["skin", "suit", "trousers", "shirt", "tie", "gloves", "shoes", "hair", "eyes", "keys"]
    # Clases de material: lo que cambia entre ellas es el brillo, no el color.
    CLASS = {"skin": "skin", "suit": "fabric", "trousers": "fabric", "shirt": "fabric", "tie": "fabric",
             "gloves": "fabric", "shoes": "shoes", "hair": "hair", "eyes": "eyes", "keys": "keys", "metal": "keys"}
    classes = ["skin", "fabric", "shoes", "hair", "eyes", "keys"]
    uv_layer = bm.loops.layers.uv.new("UVMap")
    for f, fu in zip(F, FUV):
        try:
            face = bm.faces.new([bverts[i] for i in f])
        except ValueError:
            continue
        for loop, k in zip(face.loops, fu):
            if k >= 0:
                loop[uv_layer].uv = (uvs[k][0], uvs[k][1])
        counts = {}
        for i in f:
            counts[mat_of[i]] = counts.get(mat_of[i], 0) + 1
        face.material_index = classes.index(CLASS[max(counts, key=counts.get)])
        face.smooth = True
    col_layer = bm.loops.layers.float_color.new("Col")
    TEXTURED = {"skin", "fabric", "hair"} if tex_image is not None else set()
    for face in bm.faces:
        textured = classes[face.material_index] in TEXTURED
        for loop in face.loops:
            c = np.ones(3) if textured else C[loop.vert.index] * A[loop.vert.index]
            loop[col_layer] = (*np.clip(c, 0, 1.0).tolist(), 1.0)

    extra_groups = []  # (vértices nuevos, hueso)
    # Ojos: esferas con iris y pupila pintados.
    if not cfg["mannequin"]:
        for eye in (eye_l, eye_r):
            r = 0.0124
            c = to_b(eye + np.array([0, 0, 0.0004]))
            ret = bmesh.ops.create_uvsphere(bm, u_segments=20, v_segments=14, radius=r)
            ev = ret["verts"]
            for v in ev:
                v.co += c
            efaces = {f for v in ev for f in v.link_faces}
            for f in efaces:
                f.material_index = classes.index("eyes")
                f.smooth = True
                for loop in f.loops:
                    d = (loop.vert.co - c).normalized()
                    ang = math.acos(max(-1.0, min(1.0, -d.y)))  # 0 = mirando al frente (-Y en Blender)
                    if cfg.get("eyes_closed"):
                        col = tuple(x * 0.92 for x in cfg["skin"])
                    elif ang < 0.26:
                        col = (0.008, 0.008, 0.008)
                    elif ang < 0.62:
                        col = tuple(x * 0.55 for x in cfg["iris"])
                    else:
                        col = (0.5, 0.48, 0.45)
                    loop[col_layer] = (*col, 1.0)
            extra_groups.append((ev, "head"))

    # Aro de llaves en la cadera derecha del Inquilino.
    if cfg["keys"]:
        hip = to_b(np.array([-0.19 * cfg["height"] / 2.0, pelvis_y - 0.02, 0.06]))
        ret = bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=0.028, radius2=0.028, depth=0.004)
        kv = list(ret["verts"])
        for v in ret["verts"]:
            v.co = Vector((v.co.x, v.co.z, v.co.y)) + hip
        for k in range(5):
            ret = bmesh.ops.create_cube(bm, size=1.0)
            a = -0.9 + k * 0.4
            for v in ret["verts"]:
                v.co = Vector((v.co.x * 0.008, v.co.y * 0.003, v.co.z * 0.06))
                v.co.rotate(Euler((0, a, 0)))
                v.co += hip + Vector((math.sin(a) * 0.035, -0.002, -math.cos(a) * 0.035 - 0.02))
            kv += list(ret["verts"])
        for v in kv:
            for f in v.link_faces:
                f.material_index = classes.index("keys")
                for loop in f.loops:
                    loop[col_layer] = (0.72, 0.58, 0.3, 1)
        extra_groups.append((kv, "pelvis.R"))

    def paint(vs, mat_class, color):
        for v in vs:
            for f in v.link_faces:
                f.material_index = classes.index(mat_class)
                for loop in f.loops:
                    loop[col_layer] = (*color, 1.0)

    # Reloj de bolsillo de plata en la palma de la mano derecha de Adrián.
    if cfg.get("watch"):
        palm = (jpos("wrist.R____tail") * 0.55 + jpos("finger3-1.R____head") * 0.45) + np.array([0.0, -0.022, 0.0])
        ret = bmesh.ops.create_cone(bm, cap_ends=True, segments=16, radius1=0.021, radius2=0.021, depth=0.007)
        wv = list(ret["verts"])
        for v in wv:
            v.co = Vector((v.co.x, v.co.y, v.co.z)) + to_b(palm)
        paint(wv, "keys", (0.88, 0.88, 0.9))
        extra_groups.append((wv, "hand.R"))

    # Trapo blanco colgando de la mano izquierda del Inquilino.
    if cfg.get("cloth"):
        palm = (jpos("wrist.L____tail") * 0.5 + jpos("finger3-1.L____head") * 0.5) + np.array([0.0, -0.03, 0.0])
        ret = bmesh.ops.create_cube(bm, size=1.0)
        cv = list(ret["verts"])
        for v in cv:
            v.co = Vector((v.co.x * 0.11, v.co.y * 0.012, v.co.z * 0.2)) + to_b(palm) + Vector((0, 0, -0.1))
        paint(cv, "fabric", (0.9, 0.9, 0.87))
        extra_groups.append((cv, "hand.L"))

    bm.verts.index_update()
    extra_groups = [([v.index for v in vlist], bone) for vlist, bone in extra_groups]
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)

    def material(mname, color, rough=0.6, metal=0.0, image=None):
        m = bpy.data.materials.new(mname)
        m.use_nodes = True
        bsdf = m.node_tree.nodes["Principled BSDF"]
        bsdf.inputs["Base Color"].default_value = (*color, 1.0)
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metal
        if image is not None:
            # Textura pintada con las imágenes de referencia.
            tex = m.node_tree.nodes.new("ShaderNodeTexImage")
            tex.image = image
            m.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
        else:
            # El color real va en los vértices (COLOR_0): el material lo toma de ahí.
            attr = m.node_tree.nodes.new("ShaderNodeVertexColor")
            attr.layer_name = "Col"
            m.node_tree.links.new(attr.outputs["Color"], bsdf.inputs["Base Color"])
        return m

    class_rough = {"skin": 0.75 if mann else 0.5, "fabric": 0.72, "shoes": 0.18, "hair": 0.32, "eyes": 0.06, "keys": 0.3}
    for cname in classes:
        metal = 1.0 if cname == "keys" else 0.0
        img = tex_image if cname in TEXTURED else None
        obj.data.materials.append(material(f"{name}_{cname}", (1.0, 1.0, 1.0), class_rough[cname], metal, img))

    # Esqueleto.
    arm_data = bpy.data.armatures.new(name + "_rig")
    rig = bpy.data.objects.new(name + "_rig", arm_data)
    bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    # Las articulaciones se recalculan con el cuerpo ya deformado (cuello largo, estatura).
    scale = cfg["height"] / (verts[body_ids][:, 1].max() + 1e-9)
    def joint(j):
        idx = [remap[i] for i in joints[j] if i in remap]
        if idx:
            return V[idx].mean(axis=0)
        return verts[joints[j]].mean(axis=0)
    for bname, h, t, parent, _ in SKELETON:
        eb = arm_data.edit_bones.new(bname)
        eb.head = to_b(joint(h))
        eb.tail = to_b(joint(t))
        if (eb.tail - eb.head).length < 1e-4:
            eb.tail = eb.head + Vector((0, 0, 0.05))
        if parent:
            eb.parent = arm_data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")

    # Grupos de vértices con los pesos.
    for k, bname in enumerate(bone_names):
        g = obj.vertex_groups.new(name=bname)
        nz = np.where(Wb[:, k] > 0.001)[0]
        for i in nz:
            g.add([int(i)], float(Wb[i, k]), "REPLACE")
    for vlist, bname in extra_groups:
        g = obj.vertex_groups[bname]
        g.add(vlist, 1.0, "REPLACE")

    # Menos polígonos para el móvil (conserva pesos y colores).
    keep = obj.vertex_groups.new(name="detalle")
    detail_idx = [i for i in range(len(V)) if vzone[i] in ("head", "neck", "hand") or V[i][1] > collar_y - 0.3]
    keep.add(detail_idx, 1.0, "REPLACE")
    dec = obj.modifiers.new("menos", "DECIMATE")
    # La zona protegida es ~la mitad de la malla: 0,72 en total deja el resto al ~45 %.
    dec.ratio = 0.72
    dec.vertex_group = "detalle"
    dec.invert_vertex_group = True
    dec.vertex_group_factor = 1.0
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.modifier_apply(modifier="menos")
    obj.vertex_groups.remove(obj.vertex_groups["detalle"])
    # Como mucho 4 huesos por vértice (lo que admite el motor).
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.ops.object.vertex_group_limit_total(limit=4)
    bpy.ops.object.vertex_group_normalize_all(lock_active=False)

    # El exportador usa la capa de color "activa para render".
    attrs = obj.data.color_attributes
    if "Col" in attrs:
        attrs.active_color = attrs["Col"]
        attrs.render_color_index = attrs.find("Col")
    print("COLORES", [(a.name, a.domain, a.data_type) for a in attrs])

    obj.parent = rig
    mod = obj.modifiers.new("rig", "ARMATURE")
    mod.object = rig

    os.makedirs(OUT, exist_ok=True)
    bpy.ops.object.select_all(action="SELECT")
    path = os.path.join(OUT, f"{name}.glb")
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        use_selection=True,
        export_skins=True,
        export_animations=False,
        export_texcoords=tex_image is not None,
        export_image_format="AUTO",
        export_normals=True,
        export_colors=True,
        export_yup=True,
    )
    tris = sum(len(p.vertices) - 2 for p in obj.data.polygons)
    print(f"PERSONAJE {name}: {len(obj.data.vertices)} vértices, {tris} triángulos, {os.path.getsize(path) // 1024} KB")


for character, config in CHARACTERS.items():
    if len(ARGS) > 2 and character not in ARGS[2:]:
        continue
    build(character, config)

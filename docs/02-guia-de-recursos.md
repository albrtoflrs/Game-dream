# Guía para buscar y entregar recursos

Esta guía explica **qué buscar, dónde, en qué formato y cómo entregármelo**.
> **La lista detallada de lo que necesito, con prompts para IA, está en `03-encargo-recursos-cap1.md`.**
> **Qué imágenes buscar en internet como referencia: `06-busqueda-referencias-internet.md`.**

Vamos por fases: primero solo lo necesario para la **rebanada vertical del Capítulo 1**
(*La casa que respira*). No hace falta conseguirlo todo de golpe.

---

## 1. Dónde poner los archivos

Súbelos al repositorio con esta estructura (en GitHub: *Add file → Upload files*, eligiendo la carpeta),
o adjúntalos en el chat y yo los coloco:

```
referencias/                ← imágenes de inspiración (NO van dentro del juego)
  estilo/                   ← ambiente general, paletas, iluminación
  personajes/
    adrian/                 ← protagonista
    elias/                  ← paciente
    inquilino/              ← la entidad
  criaturas/
  entornos/
    cap1-casa/
  ui/                       ← menús, tipografías, HUD que te gusten
assets/                     ← recursos que SÍ van dentro del juego
  modelos/
  animaciones/
  texturas/
  hdri/
  audio/
    ambiente/
    efectos/
    musica/
  fuentes/
CREDITOS.md                 ← de dónde sale cada recurso y su licencia
```

**Nombres de archivo:** en minúsculas, sin espacios ni tildes, con guiones:
`casa-pasillo-noche-01.jpg`, `adrian-frente.png`.

**Límite de GitHub:** 25 MB por archivo si lo subes desde la web. Si algo pesa más, avísame
y configuramos Git LFS o lo pasamos de otra forma.

---

## 2. Formatos que necesito

| Tipo | Formato preferido | También sirve | Notas |
|------|-------------------|---------------|-------|
| Modelos 3D | **.glb / .gltf** | .fbx, .obj, .blend | Si tiene texturas, inclúyelas |
| Animaciones | **.fbx** (de Mixamo) | .glb | Ver sección 5 |
| Texturas PBR | **.png** o .jpg, de 2K (2048 px) | 4K para objetos principales | Necesito el juego completo: color/albedo, normal, roughness, (metallic), (AO) |
| Cielos e iluminación | **.hdr** o .exr, de 2K o 4K | | De noche, interiores oscuros y nublados |
| Imágenes de referencia | .jpg o .png | .webp | Cualquier tamaño |
| Audio | **.ogg** o .wav | .mp3 | Mejor sin música de fondo en los efectos |
| Fuentes | .ttf / .otf | | Que permitan uso comercial |

> Para texturas de suelo normal (*normal map*), si te dan a elegir **OpenGL o DirectX**, elige **OpenGL**.

---

## 3. Licencias (muy importante si algún día lo vendes)

- ✅ **CC0 / dominio público:** úsalo libremente. Lo ideal.
- ✅ **CC-BY:** se puede usar, pero hay que dar crédito. Apúntalo en `CREDITOS.md`.
- ✅ **Licencias "royalty-free" de tiendas** (Fab, Sketchfab Store, Unity Asset Store…): normalmente
  se pueden usar en un juego. Comprueba que permitan otros motores además de Unity o Unreal.
- ⚠️ **CC-BY-NC (no comercial):** solo si el juego nunca se va a vender.
- ❌ **"Editorial", "sin licencia", imágenes de Google sin fuente o fan-art:** solo como referencia
  de inspiración (carpeta `referencias/`), **nunca** dentro del juego.

Para cada recurso de `assets/` añade una línea a `CREDITOS.md`:
```
- assets/modelos/silla-vieja.glb — "Old Chair" de AutorX — Sketchfab — CC-BY 4.0 — https://...
```

---

## 4. Dónde buscar (y qué escribir en el buscador)

### Referencias e inspiración (carpeta `referencias/`)
| Sitio | Para qué | Búsquedas sugeridas |
|-------|----------|---------------------|
| **ArtStation** (artstation.com) | Arte conceptual profesional | `psychological horror environment`, `surreal nightmare concept art`, `liminal space`, `haunted house interior concept`, `horror creature design`, `asylum concept art` |
| **Pinterest** | Tableros de estilo rápido | `dark surreal photography`, `horror lighting`, `victorian house interior decay`, `dreamcore` |
| **Fotogramas de películas** | Iluminación y encuadre | Busca escenas de películas de terror psicológico que te gusten |
| **Pintores** | Atmósfera | Zdzisław Beksiński, Goya (Pinturas negras), Francis Bacon, Edward Hopper (soledad) |

### Recursos para el juego (carpeta `assets/`)
| Sitio | Qué tiene | Licencia | Búsquedas sugeridas |
|-------|-----------|----------|---------------------|
| **Poly Haven** (polyhaven.com) | Modelos, texturas PBR, HDRI de gran calidad | CC0 | Texturas: `wood floor`, `plaster`, `wallpaper`, `rotten`. HDRI: filtro *Night* y *Indoor* |
| **ambientCG** (ambientcg.com) | Texturas y materiales PBR | CC0 | `Wood`, `Wallpaper`, `Concrete`, `Rust`, `Tiles`, `Fabric` |
| **Sketchfab** (sketchfab.com) | Modelos 3D de todo tipo | Varía | Activa el filtro **Downloadable**. Busca `victorian furniture`, `old house props`, `abandoned room`, `hospital bed`, `doll horror` |
| **Fab** (fab.com) | Megascans (escaneos fotorrealistas) y packs | Varía, hay gratuitos | `abandoned`, `decay`, `victorian`, `debris` |
| **Mixamo** (mixamo.com) | Personajes con esqueleto y **animaciones** | Gratis para juegos | Ver sección 5 |
| **Freesound** (freesound.org) | Efectos de sonido | Filtra por CC0 o CC-BY | `house creak`, `whisper`, `heartbeat`, `door slam`, `drone dark`, `footsteps wood` |
| **Sonniss GDC Bundle** (sonniss.com/gameaudiogdc) | Packs de sonido profesionales gratis | Royalty-free | Descarga los packs de *horror*, *ambience* y *foley* |

---

## 5. Personajes: qué necesito exactamente

### Hoja de personaje (para cada personaje principal)
Si tienes o generas una **hoja de personaje**, lo ideal es:
- **Turnaround**: el personaje de **frente, perfil, espalda y 3/4**, de pie, en pose
  neutra (pose en T o en A), con **fondo liso**.
- **Primer plano de la cara** (frente y 3/4) con expresión neutra.
- **Detalles**: ropa, accesorios, cicatrices, objetos característicos.
- **Paleta de colores** del personaje.
- Una o dos imágenes "de ambiente" (cómo se ve en una escena).

Si no hay hoja, sirven **5 a 15 imágenes** de referencia (actores, ropa, peinados, expresiones)
y una frase de descripción: *"Adrián: 38 años, delgado, ojeras, gabardina gris, aspecto de mago venido a menos."*

### Personaje jugable con animaciones (Mixamo)
1. Entra en mixamo.com (cuenta gratuita de Adobe).
2. Pestaña **Characters**: elige un personaje humano parecido a Adrián, o sube el tuyo.
3. Pestaña **Animations**: descarga cada una con estos ajustes:
   - **Format:** FBX Binary (.fbx)
   - **Skin:** *With Skin* solo en la primera; *Without Skin* en el resto
   - **Frames per second:** 30
   - Activa **"In Place"** cuando aparezca (correr y caminar sin desplazarse)
4. Animaciones para la rebanada vertical (busca estos nombres o parecidos):
   - Movimiento: `Idle`, `Walking`, `Running`, `Crouched Walking`, `Jump`, `Falling Idle`, `Landing`
   - Exploración: `Looking Around`, `Opening Door`, `Picking Up`, `Pushing`
   - Combate: `Sword And Shield Slash` (o cualquier golpe con objeto), `Punching`,
     `Pistol Idle`, `Pistol Walk`, `Shooting`, `Dodge` (roll), `Hit Reaction`, `Death`
   - Miedo: `Terrified`, `Scared`, `Breathing Idle` (agotado)

---

## 6. Lista de compra para la rebanada vertical (Capítulo 1: *La casa que respira*)

Prioridad 1 = lo que necesito primero.

| Prioridad | Qué | Cantidad | Carpeta |
|-----------|-----|----------|---------|
| 1 | Moodboard de estilo general (ambiente, luz, color) | 10–20 imágenes | `referencias/estilo/` |
| 1 | Referencias de la casa (exterior, pasillos, cocina, dormitorio infantil, sótano, ático) | 15–30 imágenes | `referencias/entornos/cap1-casa/` |
| 1 | Referencias o hoja de Adrián | 5–15 imágenes | `referencias/personajes/adrian/` |
| 1 | Personaje Mixamo + animaciones de la sección 5 | 1 + ~20 | `assets/animaciones/` |
| 2 | Materiales PBR: suelo de madera vieja, papel pintado, yeso agrietado, baldosa, tela | 8–12 | `assets/texturas/` |
| 2 | 2–3 HDRI nocturnos o nublados | 2–3 | `assets/hdri/` |
| 2 | Muebles y objetos de casa antigua (sillas, mesa, cama, armario, lámparas, marcos, juguetes) | 20–40 | `assets/modelos/` |
| 3 | Referencias de Elías y del Inquilino | 5–15 cada uno | `referencias/personajes/...` |
| 3 | Referencias de 2–3 criaturas del Capítulo 1 | 5–10 cada una | `referencias/criaturas/` |
| 3 | Sonidos: crujidos, susurros, latido, pasos en madera, puertas, ambiente grave | 20–30 | `assets/audio/` |
| 4 | Música de ambiente (si tienes compositor o librería) | — | `assets/audio/musica/` |

> **Truco:** con cada carpeta de referencias añade un `notas.md` corto diciendo qué te gusta de esas
> imágenes ("la luz verdosa", "el pasillo infinito", "la cara deformada"). Me ayuda muchísimo.

---

## 7. Grabación de voces (las grabas tú)

Yo escribiré los guiones con un **identificador por frase**, por ejemplo:
```
C1_ADRIAN_0012 | (susurrando, con miedo) "Esta puerta no estaba aquí hace un minuto."
```
Cada frase se graba en **un archivo con ese nombre exacto**: `C1_ADRIAN_0012.wav`.

### Ajustes de grabación
- **Formato:** WAV, **48 kHz, 24 bits, mono**. Si tu programa no lo permite, 44,1 kHz y 16 bits también sirven.
- **Sin efectos:** no añadas reverberación, eco ni distorsión. Los efectos (la voz del Inquilino,
  las Voces deformadas, el eco de la casa) los aplica el motor del juego en tiempo real, según el lugar y la Lucidez.
- **Medio segundo de silencio** antes y después de cada frase.
- **Volumen:** que los picos más fuertes lleguen a unos −6 dB y nunca saturen (rojo). Los gritos,
  más lejos del micrófono.
- **3 tomas** de cada frase importante (`C1_ADRIAN_0012_t1.wav`, `_t2`, `_t3`); elegimos la mejor.

### El sitio y el equipo
- Una habitación pequeña con ropa, cortinas, colchón o mantas, que suene "seca" (un armario con ropa funciona muy bien).
- Micrófono a **15–20 cm**, ligeramente de lado, con **antipop** (sirve una media sobre una percha).
- Graba **10 segundos de silencio de la sala** (*room tone*) en cada sesión: sirve para limpiar el ruido.
- Programa gratuito recomendado: **Audacity** o **Reaper** (de prueba).

### Interpretación
- En terror, los **susurros, respiraciones, jadeos y gemidos** valen tanto como las frases. Grabaré
  listas aparte de "sonidos vocales" (`C1_ADRIAN_RESP_001` = respiración agitada, etc.).
- Puedes dar voz a varios personajes. Las **Voces** y el **Inquilino** pueden ser tu voz procesada
  (cambio de tono, capas, inversión), lo cual encaja con la historia: todo sale de una misma mente.
- Para personajes de otra edad o género (la madre de Elías, una niña…), lo ideal es pedir ayuda a
  amigos o familiares; si no, lo resolvemos con procesado o con voz sintética como último recurso.

### Dónde ponerlas
```
assets/audio/voces/
  adrian/
  elias/
  inquilino/
  voces/
```

---

## 8. Mientras tanto

Lo que **no** depende de los recursos lo puedo ir construyendo con formas simples ("caja gris"):
el proyecto en Rust y Bevy, el control en tercera persona, la cámara, la iluminación oscura con
niebla volumétrica y el primer prototipo de combate. Cuando lleguen tus recursos, sustituimos las
cajas por los modelos reales.

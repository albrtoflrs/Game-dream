# Encargo de recursos: Capítulo 1, *La casa que respira* (rebanada vertical)

Este documento dice **exactamente** qué recursos necesito, cuántos, con qué nombre de archivo y,
cuando toque usar IA de imagen, **el prompt listo para copiar**.

> **Diseños provisionales.** Para poder darte prompts concretos he decidido el aspecto de los personajes,
> la época y el tipo de casa. Si algo no te gusta, dímelo **antes de generar** y cambio los prompts.
> Los puntos más importantes que puedes cambiar:
> - **Escenario:** una *casona antigua latinoamericana* (patio interior, baldosas hidráulicas, rejas de
>   hierro forjado), en recuerdos de **finales de los años 90**. Alternativa: casa victoriana clásica.
> - **Aspecto de Adrián, Elías y el Inquilino** (sección 3).
> - **Armas provisionales:** atizador de chimenea, revólver del padre y el reloj de bolsillo de
>   Adrián como foco de los poderes mentales.

---

## 0. Cómo usar este documento

### Orden de trabajo (importante)
1. **Primero, el estilo** (sección 2): genera las 3 imágenes de estilo. Elige la que más te guste:
   será la **imagen maestra de estilo** y la usarás como referencia en todo lo demás.
2. **Después, los personajes** (sección 3), empezando por Adrián y el Inquilino.
3. Luego los entornos, criaturas, objetos, texturas e interfaz, en ese orden.
4. Sube cada tanda y la reviso antes de que sigas con la siguiente. Así no gastas créditos en algo que luego cambiamos.

### Qué herramienta usar
Sirven Midjourney, ChatGPT o DALL·E, Gemini o Imagen, Flux, Stable Diffusion, Leonardo, Higgsfield, etc.
- **Escribe los prompts en inglés**, tal cual están: casi todas entienden mejor el inglés.
- **Formato (aspect ratio):** cada prompt indica el suyo. En Midjourney va al final (`--ar 16:9`);
  en otras herramientas elígelo en el menú o escribe "16:9 aspect ratio".
- **Resolución:** la máxima que permita la herramienta (usa "upscale" si existe).
- **Prompt negativo:** si tu herramienta tiene un campo "negative prompt", pega esto:
  ```
  text, watermark, logo, signature, caption, frame, border, blurry, low resolution, jpeg artifacts,
  deformed hands, extra fingers, extra limbs, cartoon, anime, chibi, cel shading, oversaturated, cute
  ```
  (Para las criaturas, quita `extra limbs`.)

### Consistencia (que todo parezca del mismo juego)
- Usa la **imagen maestra de estilo** como *style reference*: en Midjourney, `--sref` + URL;
  en ChatGPT, Gemini u otras, adjunta la imagen y añade *"match the style of the attached image"*.
- Para que un personaje sea siempre el mismo, usa su hoja de personaje como *character reference*:
  en Midjourney, `--oref` (o `--cref` en versiones antiguas); en otras, adjunta la imagen y escribe
  *"same character as the attached image"*.

### Cuántas variantes y qué subir
- Genera **4 variantes** por prompt y sube **la mejor** (y una segunda si dudas).
- Usa **exactamente el nombre de archivo** que indico (por ejemplo `P01-adrian-hoja.png`).
- En la carpeta, añade un `notas.md` con: herramienta usada, el prompt final (si lo cambiaste)
  y qué te gusta o no de la imagen.

### Imágenes "listas para 3D"
Algunos recursos llevan la etiqueta **[3D]**. Esa imagen sirve para convertirla en un modelo 3D con
IA (imagen → 3D: Meshy, Tripo, Hunyuan3D, Rodin o Higgsfield 3D). Reglas para esas imágenes:
fondo liso, **un solo objeto o personaje**, centrado, completo (sin cortar pies ni bordes), luz
plana y sin sombras dramáticas. Si haces tú la conversión a 3D, exporta en **.glb** con texturas.

---

## 1. Bloques de estilo reutilizables

En los prompts verás `[ESTILO-ESCENA]`, `[ESTILO-HOJA]`, `[ESTILO-3D]` y `[ESTILO-OBJETO]`:
**sustitúyelos por el texto de abajo** antes de pegar el prompt.

**[ESTILO-ESCENA]** (concept art de ambientes y escenas):
```
stylized realism, AAA psychological horror video game concept art, cinematic composition,
volumetric fog, motivated practical lighting, deep crushed shadows, sickly amber light against
cold desaturated teal shadows, subtle film grain, painterly detail, dreamlike distortion,
high detail, 8k
```

**[ESTILO-HOJA]** (hojas de personaje):
```
character design sheet, stylized realism, AAA video game character concept art, neutral flat
light grey background, even soft studio lighting, no dramatic shadows, clean presentation,
highly detailed clothing materials, consistent proportions across views
```

**[ESTILO-3D]** (imagen para convertir a 3D):
```
single subject, centered, full body fully visible, plain pure white background, soft even
diffuse lighting, no cast shadows, no ambient occlusion on floor, orthographic front view,
neutral pose, sharp details, game asset reference
```

**[ESTILO-OBJETO]** (objetos):
```
game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter
view, soft rim light, highly detailed worn materials, AAA horror game asset
```

---

## 2. Estilo general (genera esto PRIMERO)

Carpeta: `referencias/estilo/`

### S01: Imagen maestra de la casa (16:9)
Archivo: `S01-estilo-maestra.png`
```
A massive old Latin American colonial mansion at night, seen from a cracked tiled interior courtyard
with a dry stone fountain in the center, two floors of arched corridors with wrought iron railings,
one single window glowing with warm amber light, thick fog crawling on the floor, the walls of the
house subtly bulging as if breathing, dead plants in clay pots, a lone man in a long charcoal coat
standing small in the foreground holding a glowing pocket watch, [ESTILO-ESCENA] --ar 16:9
```

### S02: Variante con la mente "corrompida" (16:9)
Archivo: `S02-estilo-corrupcion.png`
```
The same colonial mansion courtyard at night but deeply corrupted by a nightmare: the arched
corridors stretch impossibly upward into darkness, doors appear on the walls at wrong angles,
the floor tiles float and rotate slowly, dozens of family portraits hang from the sky on threads,
the dry fountain overflows with black ink, cold red light leaking through cracks in the walls,
[ESTILO-ESCENA] --ar 16:9
```

### S03: Paleta y atmósfera del interior (16:9)
Archivo: `S03-estilo-interior.png`
```
Interior of an old Latin American house from the late 1990s at night, long hallway with patterned
hydraulic cement floor tiles, peeling green wallpaper, a CRT television glowing with static at the end
of the corridor casting cold blue light, a wall full of framed family photos with faces scratched out,
a crucifix-shaped pale mark on the wall where something used to hang, warm amber bulb flickering,
dust particles in the air, [ESTILO-ESCENA] --ar 16:9
```

---

## 3. Personajes

Carpeta: `referencias/personajes/<nombre>/`

Para **cada personaje principal** necesito estos 4 entregables:
| Código | Qué es | Formato |
|--------|--------|---------|
| `-hoja` | Hoja de personaje: frente, perfil, espalda y 3/4 | 16:9 |
| `-cara` | Hoja de expresiones de la cara | 1:1 |
| `-3d` | Imagen lista para convertir a 3D **[3D]** | 3:4 |
| `-escena` | El personaje dentro del juego, para ver cómo luce con la iluminación | 16:9 |

---

### P01: Adrián Vela (protagonista, el mentalista)

**Descripción:** 38 años, hispano, delgado y alto (1,82 m). Pelo negro ondulado algo largo, peinado hacia atrás,
con canas en las sienes. Barba de 3 días, ojeras marcadas y mirada intensa y cansada. Viste un
abrigo largo de lana gris carbón, chaleco oscuro, camisa blanca con las mangas remangadas, pantalón de
vestir y botas de cuero gastadas. Siempre lleva un **reloj de bolsillo de latón** con cadena (su
herramienta de hipnosis). Tiene una cicatriz fina en la palma de la mano izquierda. Transmite
la imagen de un ilusionista elegante venido a menos.

**P01-adrian-hoja.png** (16:9)
```
Character turnaround of Adrián Vela, a 38-year-old Hispanic male mentalist, tall and lean,
wavy black hair slicked back with grey streaks at the temples, three-day stubble, dark circles
under intense tired eyes, long charcoal grey wool overcoat, dark waistcoat, white shirt with rolled
sleeves, dark dress trousers, worn brown leather boots, brass pocket watch on a chain hanging from
the waistcoat, thin scar across left palm, elegant but worn-out stage magician vibe, shown in four
views side by side: front view, side view, back view, three-quarter view, standing in a relaxed A-pose,
[ESTILO-HOJA] --ar 16:9
```

**P01-adrian-cara.png** (1:1)
```
Facial expression sheet of the same character Adrián Vela, 38-year-old Hispanic man, wavy black
slicked-back hair with grey temples, stubble, tired intense eyes, grid of 6 head portraits:
neutral, focused concentration, terrified, angry shouting, exhausted and in pain, faint ironic smile,
[ESTILO-HOJA] --ar 1:1
```

**P01-adrian-3d.png** (3:4) **[3D]**
```
Adrián Vela, 38-year-old Hispanic male mentalist, tall and lean, wavy black slicked-back hair with
grey temples, stubble, long charcoal grey wool overcoat open, dark waistcoat, white shirt with rolled
sleeves, dark trousers, brown leather boots, brass pocket watch chain on waistcoat, standing in
A-pose with arms 45 degrees away from the body, palms facing down, feet shoulder width apart, neutral
expression, [ESTILO-3D] --ar 3:4
```

**P01-adrian-escena.png** (16:9)
```
Over-the-shoulder third person video game view of Adrián Vela, a tall lean man in a long charcoal
coat, walking through a dark hallway of an old colonial house, holding up a brass pocket watch that
emits a soft golden glow lighting the fog around him, patterned floor tiles, peeling wallpaper,
shadows moving on the walls, [ESTILO-ESCENA] --ar 16:9
```

---

### P02: Elías Ferrer, adulto (el paciente, mundo real)

**Descripción:** 27 años, pálido y muy delgado. Pelo negro despeinado y algo largo, ojos grandes
oscuros y asustados, barba irregular. Sudadera gris desgastada con capucha, pantalón de chándal, pulsera
de hospital en la muñeca. Postura encogida, se muerde las uñas. Hay inteligencia en su mirada: no es
un "loco", es alguien sufriendo.

**P02-elias-hoja.png** (16:9)
```
Character turnaround of Elías Ferrer, a 27-year-old pale and very thin Hispanic man, messy shoulder
length black hair, large dark frightened but intelligent eyes, patchy beard, worn grey hoodie, grey
sweatpants, plastic hospital wristband, white sneakers without laces, slightly hunched protective
posture, sympathetic and fragile, not monstrous, shown in four views side by side: front view,
side view, back view, three-quarter view, standing in a relaxed A-pose, [ESTILO-HOJA] --ar 16:9
```

**P02-elias-cara.png** (1:1)
```
Facial expression sheet of the same character Elías Ferrer, pale thin 27-year-old Hispanic man with
messy black hair and large dark eyes, grid of 6 head portraits: neutral distant stare, listening to
something nobody else hears, panic, quiet crying, sudden lucid trust, unsettling blank smile,
[ESTILO-HOJA] --ar 1:1
```

**P02-elias-3d.png** (3:4) **[3D]**
```
Elías Ferrer, pale very thin 27-year-old Hispanic man, messy black hair, patchy beard, worn grey
hoodie, grey sweatpants, hospital wristband, white sneakers, standing in A-pose with arms 45 degrees
away from the body, neutral expression, [ESTILO-3D] --ar 3:4
```

---

### P03: Elías niño (dentro de la mente)

**Descripción:** 9 años. Es la versión de Elías que aparece en la casa: a veces guía y a veces huye.
Pijama de rayas azul descolorido, pies descalzos, pelo negro despeinado, ojos enormes, lleva un
**walkie-talkie** de juguete roto con el que "habla con las Voces". Nunca da miedo directamente: da pena e inquietud.

**P03-elias-nino-hoja.png** (16:9)
```
Character turnaround of a 9-year-old Hispanic boy, young version of Elías, messy black hair, huge
dark eyes, faded blue striped pajamas, barefoot, holding a broken yellow toy walkie-talkie with a bent
antenna, small and fragile, melancholic not creepy, shown in four views side by side: front view,
side view, back view, three-quarter view, standing in a relaxed A-pose, [ESTILO-HOJA] --ar 16:9
```

**P03-elias-nino-escena.png** (16:9)
```
A 9-year-old boy in faded blue striped pajamas standing barefoot at the end of a long dark hallway
in an old colonial house, holding a toy walkie-talkie to his ear, lit only by the cold blue glow of a
CRT television with static, his shadow on the wall is much taller than him and slightly wrong,
[ESTILO-ESCENA] --ar 16:9
```

---

### P04: El Inquilino (el antagonista)

**Descripción:** Figura humanoide de 2,3 m, extremadamente delgada y de extremidades largas. Viste un
traje antiguo de tres piezas, negro y polvoriento, con un sombrero de ala corta. **No tiene cara: en su
lugar hay una cerradura antigua de latón**, y de ella sale una luz rojiza. De su cinturón cuelga un
enorme aro de llaves de hierro que tintinean. Manos de dedos demasiado largos con guantes blancos sucios.
Se mueve con calma, como el dueño de la casa. Es icónico: debe reconocerse por la silueta.

**P04-inquilino-hoja.png** (16:9)
```
Character turnaround of "The Tenant", an extremely tall and thin humanoid entity 2.3 meters tall
with unnaturally long limbs, wearing an old-fashioned dusty black three-piece suit and a short-brimmed
black hat, it has no face, in place of the face there is a large antique brass keyhole plate with a
faint red glow coming from inside the keyhole, a huge iron ring of old keys hanging from its belt,
very long fingers in dirty white gloves, elegant and calm posture like the owner of a house, iconic
readable silhouette, shown in four views side by side: front view, side view, back view,
three-quarter view, [ESTILO-HOJA] --ar 16:9
```

**P04-inquilino-detalle.png** (1:1)
```
Close-up portrait of the faceless entity "The Tenant", an antique engraved brass keyhole plate where
the face should be, set into pale grey skin under a black short-brimmed hat, faint red light and thin
smoke leaking from the keyhole, black suit collar, dirty white gloved hand with very long fingers
holding an old iron key near the keyhole, [ESTILO-ESCENA] --ar 1:1
```

**P04-inquilino-3d.png** (3:4) **[3D]**
```
"The Tenant", extremely tall thin humanoid with long limbs, dusty black three-piece suit, black
short-brimmed hat, antique brass keyhole plate instead of a face, ring of iron keys on the belt,
long fingers in white gloves, standing in A-pose with arms slightly away from the body,
[ESTILO-3D] --ar 3:4
```

**P04-inquilino-escena.png** (16:9)
```
Terrifying cinematic shot of a 2.3-meter-tall faceless entity in a black suit and hat with a glowing
brass keyhole instead of a face, standing perfectly still at the top of a grand colonial staircase,
holding a ring of keys, a small man in a charcoal coat at the bottom of the stairs looking up,
red light leaking from cracks in the walls, fog, [ESTILO-ESCENA] --ar 16:9
```

---

### P05: Marta Ferrer, la madre (en recuerdos)
**Descripción:** 45 años en los recuerdos. Delantal de cocina con flores, pelo recogido, rostro amable pero
agotado. En fotos y recuerdos aparece normal; su versión "pesadilla" es la criatura C03.

**P05-marta-hoja.png** (16:9)
```
Character turnaround of Marta, a 45-year-old Hispanic woman from the late 1990s, dark hair in a loose
bun, kind but exhausted face, floral kitchen apron over a simple beige dress, cardigan, slippers,
gentle and sad presence, shown in four views side by side: front view, side view, back view,
three-quarter view, [ESTILO-HOJA] --ar 16:9
```

### P06: Ramón Ferrer, el padre (en recuerdos)
**Descripción:** 50 años en los recuerdos. Radioaficionado obsesivo: pasaba noches en el sótano
escuchando estática. Camisa de manga corta, bigote, gafas gruesas, auriculares antiguos al cuello.
Su versión "pesadilla" es el jefe del capítulo (C04).

**P06-ramon-hoja.png** (16:9)
```
Character turnaround of Ramón, a 50-year-old Hispanic man from the late 1990s, thick mustache,
heavy thick-rimmed glasses, receding hair, short-sleeve beige button-up shirt, brown trousers,
old bulky radio headphones around his neck, stern and obsessive expression, ham radio operator,
shown in four views side by side: front view, side view, back view, three-quarter view,
[ESTILO-HOJA] --ar 16:9
```

---

## 4. Criaturas y enemigos

Carpeta: `referencias/criaturas/`
Para cada criatura: **hoja** (16:9), **[3D]** (3:4) y **escena** (16:9).

### C01: El Retratado (enemigo común, cuerpo a cuerpo)
**Descripción:** Figuras que salen de los retratos familiares. Cuerpos humanos de tamaño normal, pero
**planos como una fotografía** vistos de lado, con bordes de marco dorado roto incrustados en la carne.
La cara está **rayada y tachada** como en las fotos de la casa. Se mueven a tirones, como un vídeo con fotogramas perdidos.

```
Creature design sheet of "The Portrayed", a human-sized horror enemy that has crawled out of an old
family portrait, its body looks like a flat aged photograph turned into flesh, very thin when seen from
the side, broken gilded picture frame pieces embedded in its shoulders and ribs, its face violently
scratched out with deep pen scribbles, sepia and faded colors on its skin, wearing 1990s family clothes,
jerky stop-motion posture, front view, side view and three-quarter view, [ESTILO-HOJA] --ar 16:9
```
Archivos: `C01-retratado-hoja.png`, `C01-retratado-3d.png`, `C01-retratado-escena.png`.
Para `-3d` y `-escena` usa el texto de la descripción con `[ESTILO-3D]` (3:4) o `[ESTILO-ESCENA]` (16:9).

### C02: Enjambre de susurros (enemigo pequeño en grupo)
**Descripción:** Polillas grises del tamaño de una mano. En las alas tienen dibujada **una boca humana**
en lugar de los ojos típicos. Vuelan en enjambre alrededor de las luces y, al acercarse, se oyen susurros.
```
Creature design of "Whisper Moths", hand-sized dusty grey moths with a realistic human mouth pattern
printed on each wing instead of eye spots, some mouths slightly open showing teeth, furry bodies,
swarming around a single bare hanging light bulb in a dark room, one moth shown large in close-up
detail and the swarm in the background, [ESTILO-ESCENA] --ar 16:9
```
Archivos: `C02-polillas-concepto.png` y `C02-polilla-3d.png` (una sola polilla con las alas abiertas, vista desde arriba, con `[ESTILO-3D]`, 1:1).

### C03: La Madre Hueca (enemigo élite, zona de la cocina)
**Descripción:** Figura femenina de 2,1 m, delantal de flores manchado, brazos muy largos. **La cara es
una máscara de porcelana agrietada y vacía por dentro**, y de las grietas sale vapor. Tararea una nana.
Lleva un cucharón y unas tijeras de costura enormes. Representa el miedo de Elías a perder a su madre.
```
Creature design sheet of "The Hollow Mother", a 2.1-meter-tall gaunt female horror figure wearing a
stained floral kitchen apron over a beige dress, very long thin arms, her face is a cracked white
porcelain mask that is hollow and empty inside, steam leaking from the cracks, hair in a loose bun,
holding giant rusty sewing scissors in one hand and a ladle in the other, sad rather than evil,
front view, side view and three-quarter view, [ESTILO-HOJA] --ar 16:9
```
Archivos: `C03-madre-hueca-hoja.png`, `C03-madre-hueca-3d.png`, `C03-madre-hueca-escena.png`.

### C04: El Hombre de la Estática (jefe del Capítulo 1, sótano)
**Descripción:** Versión pesadilla del padre. Torso humano fundido con muebles: **en lugar de cabeza
tiene un televisor de tubo** que muestra estática y a veces la cara de Ramón. Antenas de radio como
espinas en la espalda, cables por venas, brazos hechos con patas de mesa y auriculares. Mide unos 3,5 m.
Ataca con ondas de sonido.
```
Boss creature design sheet of "The Static Man", a 3.5-meter-tall nightmare fusion of a middle-aged man
and old electronics furniture, his head is an old CRT television screen showing white static with a
faint distorted mustached face inside it, radio antennas growing like spines from his back, tangled
cables like veins under grey skin, one arm made of wooden table legs, the other ending in a huge
vintage radio speaker, beige short-sleeve shirt torn and fused into the body, thick glasses melted
onto the screen, front view, side view and three-quarter view, [ESTILO-HOJA] --ar 16:9
```
Archivos: `C04-estatica-hoja.png`, `C04-estatica-3d.png`, `C04-estatica-escena.png` (en el sótano lleno de radios, luz verde de válvulas y estática).

---

## 5. Entornos (concept art)

Carpeta: `referencias/entornos/cap1-casa/`
Todos en **16:9**, con `[ESTILO-ESCENA]` al final.
Para los marcados con ★ genera también una **versión de Lucidez baja** añadiendo al final del prompt:
`the same scene corrupted by nightmare, walls breathing like flesh, impossible geometry, red light leaking from cracks`
y guárdala con el sufijo `-pesadilla` (por ejemplo `E04-patio-pesadilla.png`).

| Código | Lugar | Prompt (añade `[ESTILO-ESCENA] --ar 16:9`) |
|--------|-------|--------------------------------------------|
| **E01** | Consulta de Adrián (prólogo, mundo real) | `A dim private therapy office at night in the city, rain streaking down a tall window, a worn leather hypnosis recliner chair in the center, a wooden metronome and a vintage reel-to-reel tape recorder on a side table, bookshelves full of psychology books, a single green banker's lamp, a thin pale young man in a grey hoodie sitting in the recliner with eyes closed, warm and quiet but tense atmosphere` |
| **E02** ★ | Exterior de la casona en la niebla | `Exterior of an isolated old Latin American colonial mansion at night on a forgotten street, peeling ochre and white facade, tall wooden double door, wrought iron window bars, a crooked bougainvillea vine dead and black, a single flickering street lamp, thick fog, the house is slightly too big and its windows look like eyes` |
| **E03** ★ | Vestíbulo y pasillo infinito | `Entrance hall of an old colonial house that continues into an impossibly long corridor stretching into darkness, hydraulic cement floor tiles with geometric pattern, identical wooden doors repeating along both walls, a hanging bare bulb every few meters, the same family photo repeated on the walls` |
| **E04** ★ | Patio interior (zona abierta central) | `Interior courtyard of a colonial mansion seen from the second floor balcony, dry cracked stone fountain in the center, clay pots with dead plants, arched corridors on all sides, a rusty child's bicycle on the floor, clothesline with white sheets moving although there is no wind, moonlight through fog` |
| **E05** ★ | Sala con chimenea y retratos | `Living room of a late 1990s Latin American house, old stone fireplace with dying embers, heavy dark wood furniture covered in white sheets, a wall covered by dozens of framed family portraits with every face scratched out, a grandfather clock with no hands, a CRT television on a wooden stand, warm firelight and deep shadows` |
| **E06** ★ | Cocina | `Old Latin American kitchen from the late 1990s at night, yellow and white tiled walls, a gas stove with a pot still boiling over, a wooden table set for three with one chair knocked over, a calendar from 1998 with one day circled in red, flickering fluorescent tube light, steam filling the room` |
| **E07** | Dormitorio de Elías niño | `A 9-year-old boy's bedroom in the late 1990s at night, small bed with a dinosaur blanket, glow-in-the-dark stars on the ceiling, drawings on the walls that show a tall faceless man in a black suit, toys on the floor, a toy walkie-talkie on the pillow, a closet door slightly open with darkness inside, nightlight casting soft blue light` |
| **E08** | Sótano del padre (arena del jefe) | `Large basement of an old house transformed into a ham radio room, walls covered floor to ceiling with vintage radios, oscilloscopes and CRT screens all showing static, tangled cables hanging from the ceiling like vines, green glow of vacuum tubes, a central desk with a microphone, puddles of water on the concrete floor, wide open space suitable for a boss fight` |
| **E09** | Escalera principal | `Grand wooden staircase inside a colonial mansion, the steps continue upward far beyond the second floor into darkness, carved banister, a stained glass window at the landing showing a keyhole shape, cold moonlight projecting colored patterns through the fog` |
| **E10** ★ | Calle del barrio (exploración libre) | `A quiet residential street of a Latin American neighborhood in the late 1990s at night, colorful low houses with iron gates that repeat identically, old cars parked, a corner kiosk with its shutter half open, hanging power lines, orange sodium street lamps, the street curves upward into the sky in the distance like a dream` |

Detalles adicionales (1:1, `[ESTILO-ESCENA] --ar 1:1`), archivo `E11-detalles-XX.png`:
- `close-up of hydraulic cement floor tiles with a geometric pattern, one tile replaced by a tile with a keyhole design`
- `close-up of a wall of scratched-out family photos, one photo still intact showing a smiling family of three`
- `close-up of a door covered in dozens of different old locks and a brass plate engraved "NO ENTRES"`

---

## 6. Objetos importantes (props)

Carpeta: `referencias/objetos/`
Cada objeto: **concepto** (1:1, con `[ESTILO-OBJETO]`) y **[3D]** (1:1, con `[ESTILO-3D]`).
Archivos: `O0X-nombre-concepto.png` y `O0X-nombre-3d.png`.

| Código | Objeto | Uso en el juego | Prompt base |
|--------|--------|-----------------|-------------|
| O01 | Reloj de bolsillo de Adrián | Foco de los poderes mentales | `antique brass pocket watch open, engraved lid with a spiral pattern, cracked glass, the hands spinning backwards, faint golden glow, long chain` |
| O02 | Atizador de chimenea | Arma cuerpo a cuerpo | `old wrought iron fireplace poker, twisted handle, hooked tip blackened by soot, small rust spots, worn leather grip wrapped around the handle` |
| O03 | Revólver del padre | Arma de fuego (poca munición) | `old 1970s six-shot revolver, worn black metal, cracked wooden grip with initials "R.F." carved in it, slightly dreamlike distorted barrel` |
| O04 | Fragmento de memoria | Coleccionable de lore | `old polaroid photograph floating in the air, glowing soft white light from its edges, slightly burned corner, the image inside is blurred and moving` |
| O05 | Caja de música | Acertijo | `wooden music box with mother-of-pearl inlay, open lid, tiny porcelain ballerina with no face, brass cylinder with pins visible, small keyhole on the front` |
| O06 | Radio de válvulas | Punto de guardado | `1960s wooden tube radio with fabric speaker grille, big bakelite tuning knobs, warm orange dial glowing, faint whispering sound waves visible in the air` |
| O07 | Llave del Inquilino | Abre puertas, coleccionable | `antique long iron skeleton key with an ornate bow shaped like a closed eye, red faint glow, rusty texture` |
| O08 | Walkie-talkie de juguete | Objeto de Elías niño, pistas | `1990s yellow plastic toy walkie-talkie, bent antenna, cracked casing, stickers of stars on it, small red LED glowing` |
| O09 | Retrato familiar | Decorado y acertijo | `old family portrait in a heavy ornate gilded frame, a father with mustache, mother and a 9-year-old boy, the faces scratched out with pen, glass cracked` |
| O10 | Metrónomo de la consulta | Prólogo, acertijo de hipnosis | `antique wooden pyramid metronome with brass pendulum, slightly worn varnish, side view` |

---

## 7. Texturas y materiales

Carpeta: `assets/texturas/<material>/`

### 7.1 Materiales normales: descárgalos de bibliotecas (no uses IA)
Necesito materiales **PBR completos** (color, normal, roughness y, si existen, AO y altura), a **2K**,
en PNG o JPG, de **ambientCG** (ambientcg.com) o **Poly Haven** (polyhaven.com/textures).
Busca con estas palabras y elige el que más se parezca a la descripción:

| Carpeta | Búsqueda | Qué buscar |
|---------|----------|------------|
| `suelo-madera` | `Wood Floor` | Tablas oscuras y gastadas, con arañazos |
| `baldosa-hidraulica` | `Tiles` | Baldosas con dibujo geométrico (si no hay, usa la IA de 7.2) |
| `yeso-pared` | `Plaster` | Yeso agrietado y algo sucio |
| `papel-pintado` | `Wallpaper` | Papel pintado envejecido, a ser posible verde o crema |
| `ladrillo` | `Bricks` | Ladrillo viejo para el sótano |
| `hormigon` | `Concrete` | Hormigón húmedo y manchado (sótano) |
| `piedra-patio` | `Paving Stones` o `Cobblestone` | Piedra irregular del patio |
| `madera-muebles` | `Wood` | Madera barnizada oscura |
| `tela` | `Fabric` | Tela de sábana blanca y de sofá antiguo |
| `metal-oxidado` | `Rust` o `Metal` | Hierro oxidado para rejas |

### 7.2 Materiales especiales: con IA
Para estos necesito **solo la imagen de color** (1:1, repetible); los demás mapas los genero yo a partir de ella.
Añade al final de cada prompt:
```
seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows,
no perspective, high detail, 4k --ar 1:1 --tile
```
(`--tile` solo existe en Midjourney; en otras herramientas basta con "seamless tileable".)

| Archivo | Prompt |
|---------|--------|
| `T01-baldosa-hidraulica.png` | `Latin American hydraulic cement floor tiles, geometric floral pattern in faded red, ochre, black and cream, worn and slightly cracked` |
| `T02-papel-que-respira.png` | `old green damask wallpaper slowly turning into pale human skin with veins and pores, organic and disturbing` |
| `T03-pared-con-venas.png` | `cracked white plaster wall with dark red veins growing inside the cracks, slightly wet` |
| `T04-suelo-de-fotos.png` | `floor completely covered by overlapping old family photographs, all faces scratched out, sepia tones` |
| `T05-estatica.png` | `analog television static noise, black and white grain with faint scanlines` |
| `T06-tinta-negra.png` | `pool of thick black ink with oily iridescent reflections and small ripples` |

### 7.3 Cielos (HDRI)
Carpeta: `assets/hdri/`. De **Poly Haven → HDRIs**, a **2K, formato .hdr**:
- 1 nocturno con luna y nubes (filtro *Night*).
- 1 nublado oscuro o crepuscular (filtro *Overcast* o *Sunrise/Sunset*).
- 1 interior oscuro (filtro *Indoor*).

---

## 8. Interfaz y arte clave

Carpeta: `referencias/ui/`

| Archivo | Formato | Prompt |
|---------|---------|--------|
| `U01-arte-clave.png` | 16:9 | `Key art poster for a psychological horror video game, a man in a charcoal coat holding a glowing pocket watch in the foreground, behind him a giant faceless figure in a black suit with a brass keyhole for a face looming over a colonial mansion that is breathing, the mansion merges into the silhouette of a human head, red and amber light, fog, epic cinematic composition, empty space at the top for the title, [ESTILO-ESCENA] --ar 16:9` |
| `U02-fondo-menu.png` | 16:9 | `Main menu background for a horror game, an old wooden door slightly ajar in total darkness, red light leaking through the keyhole and the gap, fog on the floor, lots of empty dark space on the left side for menu text, [ESTILO-ESCENA] --ar 16:9` |
| `U03-iconos.png` | 1:1 | `Set of 8 minimalist game UI icons, engraved brass style on black background, consistent line weight: pocket watch, brain with cracks, old key, polaroid photo, eye, ear, heart, revolver bullet, grid layout, clean, no text --ar 1:1` |
| `U04-medidor-lucidez.png` | 16:9 | `Video game HUD concept for a sanity meter called "Lucidity", an antique brass pocket watch where the glowing golden liquid inside drains as sanity decreases, cracks appearing on the glass at low levels, three states side by side: full, half, almost empty and cracked, black background --ar 16:9` |

**Título del juego:** aún no está decidido, así que todavía no generes el logo.

**Tipografías** (gratuitas para uso comercial, de Google Fonts): descarga **Cormorant Garamond**
(títulos), **EB Garamond** (textos de lore) y **Inter** (menús y subtítulos) → `assets/fuentes/`.

---

## 9. Sonidos (efectos)

Carpeta: `assets/audio/efectos/` y `assets/audio/ambiente/`.
Puedes **grabarlos tú** (es lo mejor, y muchos son fáciles) o buscarlos en **Freesound** (filtrando por licencia CC0)
o en el **Sonniss GDC Bundle**. WAV u OGG, sin música.

| Archivo | Qué es | Cómo conseguirlo |
|---------|--------|------------------|
| `pasos-madera-01..08` | 8 pasos distintos sobre madera, caminando | Grábalo: camina con zapatos sobre un suelo de madera |
| `pasos-baldosa-01..08` | 8 pasos sobre baldosa | Grábalo en una cocina o un baño |
| `pasos-correr-01..06` | Pasos corriendo | Grábalo |
| `puerta-abrir-lenta`, `puerta-portazo`, `puerta-cerrada-forcejeo` | Puertas | Grábalo: puertas viejas de casa |
| `crujido-casa-01..10` | Crujidos de madera del edificio | Freesound: `house creak`, `wood creak` |
| `respiracion-casa-loop` | La casa "respirando": aire grave y lento | Grábate respirando muy lento y cerca del micro; yo lo proceso |
| `latido-loop` | Latido de corazón | Freesound: `heartbeat` |
| `estatica-tv-loop`, `estatica-radio-loop` | Estática | Freesound: `tv static`, `radio static` |
| `reloj-tictac-loop` | Tic-tac del reloj de bolsillo | Grábalo con un reloj real, muy cerca |
| `polillas-aleteo-loop` | Aleteo de enjambre | Freesound: `moth wings`, `insects flutter`, o grábalo frotando papel |
| `golpe-metal-carne-01..05` | Impactos del atizador | Grábalo: golpea una sandía o una col con un hierro (sí, así se hace en el cine) |
| `revolver-disparo-01..03`, `revolver-recarga`, `revolver-vacio` | Revólver | Sonniss GDC (packs de armas) |
| `caja-musica-nana` | Melodía de caja de música | Podemos componerla; de momento cualquier CC0 de Freesound: `music box` |
| `ambiente-casa-noche-loop` | Ambiente base: tono grave, viento lejano | Freesound: `dark ambience`, `drone horror` |
| `ambiente-lluvia-ventana-loop` | Lluvia en la ventana (prólogo) | Grábalo un día de lluvia, o Freesound: `rain window` |

Las **voces y sonidos vocales** las grabas tú siguiendo la guía (`02-guia-de-recursos.md`, sección 7).
Te enviaré los guiones con los identificadores de cada frase cuando cerremos la trama del Capítulo 1.

---

## 10. Animaciones (Mixamo)

Sigue la sección 5 de `02-guia-de-recursos.md`. Cuando tengamos el modelo 3D de Adrián (P01-adrian-3d),
súbelo a Mixamo con *Upload Character* para que las animaciones se ajusten a su cuerpo.
Mientras tanto, usa el personaje **"Y Bot"** de Mixamo para que pueda empezar a programar el movimiento.

---

## 11. Lista de control (márcala al subir)

**Tanda 1: estilo y protagonistas** (lo primero)
- [ ] S01, S02, S03 (estilo)
- [ ] P01 Adrián: hoja, cara, 3D y escena
- [ ] P04 Inquilino: hoja, detalle, 3D y escena
- [ ] Mixamo: Y Bot y animaciones básicas

**Tanda 2: entornos**
- [ ] E01 a E10 (y las versiones de pesadilla ★)
- [ ] E11 detalles
- [ ] Texturas 7.1 y HDRI 7.3

**Tanda 3: resto de personajes y criaturas**
- [ ] P02, P03, P05 y P06
- [ ] C01, C02, C03 y C04

**Tanda 4: objetos, texturas especiales, interfaz y sonido**
- [ ] O01 a O10
- [ ] T01 a T06
- [ ] U01 a U04 y tipografías
- [ ] Sonidos de la sección 9

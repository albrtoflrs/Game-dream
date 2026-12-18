# Encargo de recursos: Capítulo 1, *La casa que respira* (rebanada vertical)

> **Versión 2.** Rehecha según tu dirección artística: escenarios **liminales, limpios y oscuros**,
> desorden **mental** (geometría imposible, repetición y bucles, cambios sutiles), **finales de los 90 y
> principios de los 2000**, criaturas **limpias e inquietantes** y personajes **fuera de lo normal con
> rasgos obsesivo-compulsivos**. Ver `04-direccion-de-arte.md`.

> **¿Usas Nano Banana?** Copia los prompts ya completos de `05-prompts-nanobanana.md`,
> que además explica cómo mantener a los personajes y el estilo con imágenes de referencia.

Este documento dice **exactamente** qué recursos necesito, cuántos, con qué nombre de archivo y,
cuando toque usar IA de imagen, **el prompt listo para copiar**.

---

## 0. Cómo usar este documento

### Orden de trabajo (importante)
1. **Primero, el estilo** (sección 2): genera las 3 imágenes de estilo y elige la mejor. Será la
   **imagen maestra de estilo** y la usarás como referencia en todo lo demás.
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
  dirt, grime, rust, blood, gore, decay, debris, cobwebs, peeling paint, broken objects, clutter,
  mess, graffiti, text, watermark, logo, signature, caption, frame, border, blurry, low resolution,
  deformed hands, extra fingers, cartoon, anime, chibi, oversaturated, cute, bright daylight
  ```
  En Midjourney se hace con `--no`, por ejemplo: `--no dirt, rust, blood, decay, clutter, text`.

### Consistencia (que todo parezca del mismo juego)
- Usa la **imagen maestra de estilo** como *style reference*: en Midjourney, `--sref` + URL;
  en ChatGPT, Gemini u otras, adjunta la imagen y añade *"match the style of the attached image"*.
- Para que un personaje sea siempre el mismo, usa su hoja de personaje como *character reference*:
  en Midjourney, `--oref` (o `--cref` en versiones antiguas); en otras, adjunta la imagen y escribe
  *"same character as the attached image"*.

### Cuántas variantes y qué subir
- Genera **4 variantes** por prompt y sube **la mejor** (y una segunda si dudas).
- Usa **exactamente el nombre de archivo** que indico.
- En cada carpeta, añade un `notas.md` con: herramienta usada, el prompt final (si lo cambiaste)
  y qué te gusta o no de la imagen.

### Imágenes "listas para 3D"
Los recursos con la etiqueta **[3D]** sirven para convertirlos en modelo 3D con IA (imagen → 3D:
Meshy, Tripo, Hunyuan3D, Rodin o Higgsfield 3D). Reglas: fondo liso, **un solo sujeto**, centrado, completo
(sin cortar pies ni bordes), luz plana y sin sombras. Si haces tú la conversión, exporta en **.glb** con texturas.

---

## 1. Bloques de estilo reutilizables

En los prompts verás `[ESTILO-ESCENA]`, `[ESTILO-HOJA]`, `[ESTILO-3D]` y `[ESTILO-OBJETO]`:
**sustitúyelos por el texto de abajo** antes de pegar el prompt.

**[ESTILO-ESCENA]** (concept art de ambientes y escenas):
```
clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces,
no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night
atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness,
uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and
cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror
video game concept art, cinematic, high detail
```

**[ESTILO-HOJA]** (hojas de personaje):
```
character design sheet, stylized realism, AAA psychological horror video game character concept art,
neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation,
immaculate clothing with precise folds, consistent proportions across views
```

**[ESTILO-3D]** (imagen para convertir a 3D):
```
single subject, centered, full body fully visible, plain pure white background, soft even diffuse
lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference
```

**[ESTILO-OBJETO]** (objetos):
```
game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view,
soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design,
AAA psychological horror game asset
```

---

## 2. Estilo general (genera esto PRIMERO)

Carpeta: `referencias/estilo/`

### S01: Imagen maestra (16:9)
Archivo: `S01-estilo-maestra.png`
```
Interior of a large minimalist modern house built in the late 1990s, seen at night, a double-height
living room with white walls, polished pale concrete floor and a huge black glass window wall reflecting
the room, low beige leather sofas arranged in perfect symmetry, a single warm lamp on, everything
immaculate, the same hallway visible through three different doorways at once, a tall thin man in a dark
navy suit standing perfectly still in the center, [ESTILO-ESCENA] --ar 16:9
```

### S02: Repetición y bucles (16:9)
Archivo: `S02-estilo-repeticion.png`
```
A long clean white hallway inside a minimalist late 1990s house at night, identical white doors repeating
on both sides into infinity, identical framed family photos between every door, a recessed ceiling light
every few meters, beige carpet, at the far end the hallway seems to continue into a copy of itself,
cold quiet atmosphere, [ESTILO-ESCENA] --ar 16:9
```

### S03: Geometría imposible (16:9)
Archivo: `S03-estilo-geometria.png`
```
A clean minimalist white staircase inside a late 1990s modern house at night that loops into itself like
an impossible Penrose staircase, floating white concrete steps, thin steel handrail, doors placed on the
walls at wrong angles, a window showing the same room from outside, calm precise cold lighting,
[ESTILO-ESCENA] --ar 16:9
```

---

## 3. Personajes

Todos los personajes comparten un rasgo: **son personas reales pero inquietantes**, ligeramente fuera
de lo normal (proporciones, quietud, mirada) y con **rasgos obsesivo-compulsivos visibles**: ropa
impecable y simétrica, todo abrochado, gestos repetidos, objetos alineados y guantes o limpieza
constante. **No son monstruos:** la inquietud viene de que son *demasiado* correctos.

Carpeta: `referencias/personajes/<nombre>/`

Para **cada personaje principal** necesito estos 4 entregables:
| Código | Qué es | Formato |
|--------|--------|---------|
| `-hoja` | Hoja de personaje: frente, perfil, espalda y 3/4 | 16:9 |
| `-cara` | Hoja de expresiones de la cara | 1:1 |
| `-3d` | Imagen lista para convertir a 3D **[3D]** | 3:4 |
| `-escena` | El personaje dentro del juego, con la iluminación del juego | 16:9 |

---

### P01: Adrián Vela (protagonista, el mentalista)

**Descripción:** 38 años. **Altísimo (1,95 m) y demacrado**, con un cuello y unos dedos algo
demasiado largos. Piel pálida, pelo negro con **raya lateral perfectamente recta**, afeitado sin un solo
pelo y ojos gris claro que **casi nunca parpadean**. Traje azul marino oscuro abotonado por completo, camisa
blanca abrochada hasta arriba sin corbata, **guantes de algodón blancos** (los cambia a menudo) y zapatos
negros relucientes. Lleva un **reloj de bolsillo de plata pulido como un espejo**.
**Rasgos obsesivos:** cuenta todo de cuatro en cuatro, toca el reloj 4 veces antes de usar un poder,
alinea los objetos que encuentra y no pisa las juntas del suelo. En el juego, estas manías son
también **mecánicas**: sus rituales le dan control dentro del caos.

**P01-adrian-hoja.png** (16:9)
```
Character turnaround of Adrián Vela, a 38-year-old Hispanic male mentalist, extremely tall and gaunt,
slightly too long neck and unusually long thin fingers, pale skin, black hair with a perfectly straight
ruler-precise side part, flawlessly clean-shaven, pale grey unblinking eyes, immaculate dark navy suit
with every button fastened, white shirt buttoned to the very top with no tie, spotless white cotton
gloves, mirror-polished black shoes, a mirror-polished silver pocket watch chain on the waistcoat,
perfectly symmetrical rigid posture, obsessive-compulsive neatness, unsettling but elegant, shown in four
views side by side: front view, side view, back view, three-quarter view, standing in a relaxed A-pose,
[ESTILO-HOJA] --ar 16:9
```

**P01-adrian-cara.png** (1:1)
```
Facial expression sheet of the same character Adrián Vela, gaunt pale 38-year-old Hispanic man with
black hair in a perfectly straight side part, clean-shaven, pale grey unblinking eyes, grid of 6 head
portraits: neutral unblinking stare, intense focused concentration, contained terror with a perfectly
still face, cold anger, exhausted with one hair out of place, small polite smile that does not reach
the eyes, [ESTILO-HOJA] --ar 1:1
```

**P01-adrian-3d.png** (3:4) **[3D]**
```
Adrián Vela, extremely tall and gaunt 38-year-old Hispanic man, long neck, long thin fingers, black hair
with a perfectly straight side part, clean-shaven, immaculate dark navy suit fully buttoned, white shirt
buttoned to the top without tie, white cotton gloves, polished black shoes, silver pocket watch chain,
standing in A-pose with arms 45 degrees away from the body, palms facing down, feet shoulder width apart,
neutral expression, [ESTILO-3D] --ar 3:4
```

**P01-adrian-escena.png** (16:9)
```
Over-the-shoulder third person video game view of Adrián Vela, an extremely tall gaunt man in an
immaculate dark navy suit and white gloves, walking through a long clean white hallway of a minimalist
late 1990s house at night, holding up a mirror-polished silver pocket watch that emits a soft cold light,
carefully stepping only in the center of each floor tile, identical doors repeating ahead,
[ESTILO-ESCENA] --ar 16:9
```

---

### P04: El Inquilino (el antagonista)

**Descripción:** Un hombre de **edad imposible de calcular**, de 2,05 m. **Cara perfectamente simétrica,
como si fuera una mitad reflejada en un espejo**, con la piel demasiado lisa (sin poros, sin arrugas)
y una **sonrisa amable que nunca se mueve**. Pelo peinado hacia atrás en una forma rígida, como un casco.
Traje beige de los 90, como el de un agente inmobiliario o el casero de un edificio, impecable. Guantes
blancos. Lleva un **aro de llaves, cada una con una etiqueta escrita a mano** (el nombre de una
habitación o de un recuerdo). Siempre está limpiando, enderezando o colocando algo.
**Lore:** él es quien mantiene la mente de Elías *limpia y ordenada*: todo lo doloroso está guardado
bajo llave. Cuanto más se deteriora Elías, más le cuesta mantener el orden… y más peligroso se vuelve.

**P04-inquilino-hoja.png** (16:9)
```
Character turnaround of "The Tenant", an unsettling man of impossible-to-guess age, 2.05 meters tall
and thin, his face is perfectly symmetrical as if one half were mirrored, unnaturally smooth poreless
skin, a kind frozen smile that never moves, hair combed back into a rigid helmet-like shape, immaculate
beige late 1990s real estate agent suit, white gloves, a ring of many keys on his belt each with a small
handwritten paper tag, holding a folded white cleaning cloth, perfectly upright posture, polite and
terrifying, shown in four views side by side: front view, side view, back view, three-quarter view,
[ESTILO-HOJA] --ar 16:9
```

**P04-inquilino-cara.png** (1:1)
```
Facial expression sheet of the same character "The Tenant", man with an unnaturally symmetrical poreless
face and rigid combed-back hair, grid of 6 head portraits where the frozen kind smile never changes but
the eyes do: polite welcome, attentive listening, quiet disapproval, cold fury, the head tilted at an
impossible angle, eyes perfectly wide open, [ESTILO-HOJA] --ar 1:1
```

**P04-inquilino-3d.png** (3:4) **[3D]**
```
"The Tenant", tall thin man with a perfectly symmetrical smooth face and frozen kind smile, rigid
combed-back hair, immaculate beige late 1990s suit, white gloves, ring of labeled keys on the belt,
standing in A-pose with arms slightly away from the body, [ESTILO-3D] --ar 3:4
```

**P04-inquilino-escena.png** (16:9)
```
Cinematic shot of a tall thin man in an immaculate beige 1990s suit with a perfectly symmetrical face
and a frozen kind smile, standing at the end of a clean dark minimalist living room, carefully
straightening a picture frame with white gloved hands while looking directly at the viewer, a ring of
labeled keys at his belt, a single cold light above him, [ESTILO-ESCENA] --ar 16:9
```

---

### P02: Elías Ferrer, adulto (el paciente, mundo real)

**Descripción:** 27 años, pálido y muy delgado, pelo negro corto y **muy bien peinado** (se lo peina
cuando está nervioso), ojos grandes y oscuros. Camisa de cuadros abotonada hasta arriba, metida por dentro
del pantalón, y pulsera de hospital. Sentado siempre con las manos juntas y simétricas. Frágil, inteligente y amable.

**P02-elias-hoja.png** (16:9)
```
Character turnaround of Elías Ferrer, a pale very thin 27-year-old Hispanic man, short black hair
carefully combed, large dark gentle frightened eyes, clean-shaven, checkered shirt buttoned to the top
and tucked into beige trousers, plastic hospital wristband, clean white sneakers with perfectly tied
laces, hands held together symmetrically, fragile and sympathetic, not monstrous, shown in four views
side by side: front view, side view, back view, three-quarter view, standing in a relaxed A-pose,
[ESTILO-HOJA] --ar 16:9
```

**P02-elias-cara.png** (1:1)
```
Facial expression sheet of the same character Elías Ferrer, pale thin 27-year-old Hispanic man with
carefully combed short black hair and large dark eyes, grid of 6 head portraits: neutral distant stare,
listening to something nobody else hears, panic, quiet crying, sudden lucid trust, unsettling blank
smile, [ESTILO-HOJA] --ar 1:1
```

**P02-elias-3d.png** (3:4) **[3D]**: el texto de la hoja, en A-pose, con `[ESTILO-3D] --ar 3:4`.

---

### P03: Elías niño (dentro de la mente)

**Descripción:** 9 años. Pijama azul claro **perfectamente planchado y abrochado**, pelo peinado con
raya, zapatillas de casa alineadas. Lleva un **walkie-talkie** de juguete con el que "habla con las Voces".
Es educado y muy quieto. Da pena e inquietud a la vez, nunca miedo directo.

**P03-elias-nino-hoja.png** (16:9)
```
Character turnaround of a 9-year-old Hispanic boy, young version of Elías, neatly combed black hair with
a side part, huge dark eyes, perfectly ironed light blue pajamas buttoned to the top, clean house
slippers, holding a yellow toy walkie-talkie with both hands, very still polite posture, melancholic
not creepy, shown in four views side by side: front view, side view, back view, three-quarter view,
standing in a relaxed A-pose, [ESTILO-HOJA] --ar 16:9
```

**P03-elias-nino-escena.png** (16:9)
```
A 9-year-old boy in perfectly ironed light blue pajamas standing very still at the end of a long clean
white hallway at night, holding a yellow toy walkie-talkie to his ear, lit by the cold light of a
television in a dark room beside him, his shadow on the wall is slightly taller than it should be,
[ESTILO-ESCENA] --ar 16:9
```

---

### P05: Marta Ferrer, la madre (en recuerdos)
**Descripción:** 45 años en los recuerdos. Parece salida de un anuncio de electrodomésticos de los 90:
peinado perfecto e inmóvil, conjunto de punto color crema, perlas y una sonrisa de anuncio. Limpia
superficies que ya están limpias y pone la mesa siempre para tres.

**P05-marta-hoja.png** (16:9)
```
Character turnaround of Marta, a 45-year-old Hispanic woman who looks like she stepped out of a late
1990s home appliance advertisement, perfectly set immobile hairstyle, cream knit twin set, pearl
necklace, pressed beige skirt, spotless slippers, a fixed advertising smile, holding a folded white
dish towel, obsessively neat, sad eyes, shown in four views side by side: front view, side view,
back view, three-quarter view, [ESTILO-HOJA] --ar 16:9
```

### P06: Ramón Ferrer, el padre (en recuerdos)
**Descripción:** 50 años en los recuerdos. **Arquitecto**: diseñó la casa en la que vive la familia.
Perfeccionista extremo, con gafas de montura fina, camisa blanca impecable, pantalón gris con raya
marcada y un portaminas siempre en el bolsillo. Mide las cosas con la mirada. Es el jefe del capítulo
en su versión pesadilla (C04).

**P06-ramon-hoja.png** (16:9)
```
Character turnaround of Ramón, a 50-year-old Hispanic architect from the late 1990s, thin rimless
glasses, short grey hair cut with geometric precision, immaculate white shirt, sharply creased grey
trousers, a mechanical pencil and a small folding ruler in his shirt pocket, stern perfectionist
expression, measuring everything with his eyes, shown in four views side by side: front view,
side view, back view, three-quarter view, [ESTILO-HOJA] --ar 16:9
```

---

## 4. Criaturas y enemigos (limpias e inquietantes)

Carpeta: `referencias/criaturas/`
Para cada criatura: **hoja** (16:9), **[3D]** (3:4) y **escena** (16:9).
Archivos: `C0X-nombre-hoja.png`, `C0X-nombre-3d.png`, `C0X-nombre-escena.png`.
Para `-3d` y `-escena` usa la descripción de la hoja con `[ESTILO-3D]` (3:4) o `[ESTILO-ESCENA]` (16:9).

### C01: Los Residentes (enemigo común)
**Descripción:** Personas de tamaño normal con ropa de los 90, pero con la **piel lisa como un
maniquí**, sin uñas, sin pelo en las cejas y **sin rasgos en la cara** (solo una forma suave de nariz y
ojos cerrados). Solo se mueven **cuando no los miras**: cada vez que vuelves la cámara están más cerca y
en una postura distinta.
```
Creature design sheet of "The Residents", human-sized uncanny figures dressed in neat late 1990s
casual clothes, smooth seamless matte skin like a mannequin, no fingernails, no eyebrows, featureless
face with only a soft suggestion of a nose and closed eyelids, perfectly clean, standing in slightly
unnatural frozen poses, front view, side view and three-quarter view, [ESTILO-HOJA] --ar 16:9
```

### C02: Los Repetidos (enemigo en bucle)
**Descripción:** Copias idénticas de un mismo hombre con camisa blanca y corbata, que **repiten la
misma acción en bucle** (abrir y cerrar un cajón, alinear un vaso, contar en voz baja). Si
**interrumpes su ritual**, todas las copias se giran a la vez y te persiguen. Son el miedo de Elías
a romper las reglas.
```
Creature design of "The Repeated", a group of identical copies of the same pale man in a white
short-sleeve shirt and thin dark tie, all performing the same obsessive ritual in perfect sync,
aligning glasses of water on a long white table, counting silently with moving lips, faces calm and
blank, perfectly clean minimalist room, one copy turning its head toward the viewer,
[ESTILO-ESCENA] --ar 16:9
```

### C03: La Anfitriona (enemigo élite, zona de la cocina)
**Descripción:** Versión pesadilla de la madre. Igual de impecable, pero mide 2,4 m, tiene **los brazos
el doble de largos** y su **sonrisa de anuncio es el doble de ancha**, aunque perfecta y limpia. Su cuello
gira demasiado. Limpia sin parar, y si ve "suciedad" (a ti) va a por ella.
```
Creature design sheet of "The Hostess", a 2.4-meter-tall nightmare version of a perfect late 1990s
housewife, immaculate cream knit twin set and pearls, perfectly set immobile hairstyle, arms twice as
long as normal holding a spotless white towel, an advertising smile twice as wide as a human smile but
clean and perfect, neck slightly too long and turned at a wrong angle, no blood, no dirt, front view,
side view and three-quarter view, [ESTILO-HOJA] --ar 16:9
```

### C04: El Arquitecto (jefe del Capítulo 1)
**Descripción:** Versión pesadilla del padre. Mide 4 m y su cuerpo es **perfectamente recto y
geométrico**: extremidades que se doblan en ángulos de exactamente 90°, piel lisa como papel de
calco con **líneas de plano dibujadas** que se mueven por ella, y una cabeza con gafas sin montura que
proyectan una cuadrícula de luz sobre la sala. Durante el combate **reconfigura la habitación**: mueve
paredes, cambia el suelo y repite el espacio.
```
Boss creature design sheet of "The Architect", a 4-meter-tall nightmare version of a perfectionist
architect, a perfectly straight geometric body whose limbs bend only at exact 90 degree angles, smooth
pale skin like tracing paper with thin blue architectural blueprint lines moving across it, white shirt
and creased grey trousers fused into the body, a calm human face with thin rimless glasses projecting
a grid of cold light, a mechanical pencil as long as a spear in one hand, clean and precise, no gore,
front view, side view and three-quarter view, [ESTILO-HOJA] --ar 16:9
```
`C04-arquitecto-escena.png`: en su estudio, rodeado de maquetas blancas de la casa, con la cuadrícula
de luz proyectada sobre las paredes mientras la sala se pliega.

---

## 5. Entornos (concept art)

Carpeta: `referencias/entornos/cap1-casa/`
**La casa:** una casa **moderna y minimalista de finales de los 90** diseñada por el padre (arquitecto):
blanca, de líneas rectas, grandes cristaleras, hormigón pulido y moqueta beige, con muebles de la época
perfectamente alineados. De noche, limpia, silenciosa y vacía.

Todos en **16:9**, con `[ESTILO-ESCENA] --ar 16:9` al final.
Para los marcados con ★ genera también una **versión de anomalía** (lo que ocurre cuando baja la Lucidez)
añadiendo al final del prompt:
`the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still`
y guárdala con el sufijo `-anomalia` (por ejemplo `E04-salon-anomalia.png`).

| Código | Lugar | Prompt (añade `[ESTILO-ESCENA] --ar 16:9`) |
|--------|-------|--------------------------------------------|
| **E01** | Consulta de Adrián (prólogo, mundo real) | `A private therapy office at night in a city high-rise, obsessively tidy, books arranged by color and height, pencils aligned at exact right angles on a glass desk, a black leather hypnosis recliner in the exact center of the room, a wooden metronome, a large window with rain and blurred city lights, cold blue night light and one warm desk lamp, a thin young man sitting in the recliner with eyes closed` |
| **E02** ★ | Exterior de la casa | `A minimalist white modern house built in the late 1990s standing alone in the middle of a perfectly mowed flat lawn at night, large black glass windows, every window lit with exactly the same warm light, a perfectly straight concrete path leading to the door, identical young trees in a row, fog low on the ground, no neighbors, no sky details, only darkness` |
| **E03** ★ | Recibidor y pasillo que se repite | `Entrance hall of a minimalist late 1990s house at night continuing into a long white hallway with identical doors on both sides, identical framed family portraits between every door, beige carpet, recessed ceiling lights, at the end of the hallway the same entrance hall appears again` |
| **E04** ★ | Salón de doble altura (zona central) | `Double-height minimalist living room of a late 1990s modern house at night, polished pale concrete floor, low beige leather sofas in perfect symmetry, a glass coffee table with three identical objects perfectly aligned, a huge black glass window wall reflecting the room, an upper walkway with a thin steel railing, a CRT television on a low white cabinet, one warm floor lamp` |
| **E05** ★ | Piscina de noche | `Rectangular outdoor swimming pool of a minimalist late 1990s house at night, perfectly still turquoise water lit from underwater lights, white square tiles, white lounge chairs aligned at equal distances, the pool is far longer than the house, the far end disappears into darkness, a single towel folded perfectly on one chair` |
| **E06** ★ | Cocina | `Spotless white minimalist late 1990s kitchen at night, glossy white cabinets with no handles, a long white counter with three identical plates, glasses and cutlery set with ruler precision, the refrigerator door slightly open emitting cold light, a wall calendar from 1999 with every day crossed out with identical neat lines, a cold fluorescent light under the cabinets` |
| **E07** | Dormitorio de Elías niño | `A 9-year-old boy's bedroom in a minimalist late 1990s house at night, the bed made perfectly flat, toys arranged on shelves by size and color, drawings on the wall all identical showing a tall man in a beige suit, a toy walkie-talkie centered on the pillow, a closet door open exactly a few centimeters with darkness inside, a soft blue nightlight` |
| **E08** | Estudio del arquitecto (arena del jefe) | `Large architect's studio at night inside a minimalist house, white walls covered with precise blueprints of the same house, a central white table holding a detailed white scale model of the house, many smaller identical scale models on shelves around the room, drafting lamps casting cold precise light, polished concrete floor with a faint grid, wide open space suitable for a boss fight` |
| **E09** | Escalera imposible | `Floating white concrete staircase inside a minimalist late 1990s house at night that impossibly connects back to its own beginning, thin steel handrail, tall narrow window showing the same staircase outside, calm cold light, clean shadows` |
| **E10** ★ | Barrio residencial (exploración libre) | `An empty early 2000s suburban neighborhood at night, identical white houses with identical cars in identical driveways repeating to the horizon, perfectly mowed lawns, garden sprinklers running in sync, orange street lamps at equal distances, no people, a single lit window in every house at the same position, the street curves upward gently in the distance like a dream` |

**Detalles adicionales** (1:1, `[ESTILO-ESCENA] --ar 1:1`), archivos `E11-detalle-01.png` a `E11-detalle-03.png`:
- `close-up of a hallway wall with framed family portraits of a father, mother and boy, in every frame the family is identical except the boy is turned slightly more away each time`
- `close-up of a perfectly organized white drawer with objects aligned at right angles, among them one key with a handwritten paper tag that reads a single word in Spanish`
- `close-up of a white door with seven identical locks arranged in a perfect vertical line, a small brass plaque, clean and polished`

---

## 6. Objetos importantes (props)

Carpeta: `referencias/objetos/`
Cada objeto: **concepto** (1:1, con `[ESTILO-OBJETO] --ar 1:1`) y **[3D]** (1:1, con `[ESTILO-3D] --ar 1:1`).
Archivos: `O0X-nombre-concepto.png` y `O0X-nombre-3d.png`.

> Las armas siguen siendo provisionales hasta que cerremos el diseño del combate.

| Código | Objeto | Uso en el juego | Prompt base |
|--------|--------|-----------------|-------------|
| O01 | Reloj de bolsillo de Adrián | Foco de los poderes mentales | `mirror-polished silver pocket watch open, flawless engraved lid with concentric circles, four small marks on the dial instead of twelve numbers, the hands moving backwards, faint cold white glow, long silver chain` |
| O02 | Palo de golf del padre | Arma cuerpo a cuerpo | `late 1990s steel golf iron club, perfectly polished, clean black leather grip, the head reflecting cold light, initials "R.F." engraved precisely on the shaft` |
| O03 | Revólver del padre | Arma de fuego (poca munición) | `clean stainless steel six-shot revolver from the 1990s, immaculate polish, black rubber grip, kept inside an open white foam-lined case with exactly six bullets aligned` |
| O04 | Fragmento de memoria | Coleccionable de lore | `a single polaroid photograph floating perfectly level in the air, clean white border, soft cold glow, the image inside is slightly out of focus and shows a family of three` |
| O05 | Caja de música | Acertijo | `minimalist white lacquered music box from the 1990s, open lid, tiny porcelain figure of a boy in pajamas, visible brass cylinder, small keyhole on the front` |
| O06 | Contestador automático | Punto de guardado (escuchas mensajes de las Voces) | `late 1990s home answering machine with microcassette, beige plastic, blinking red message light showing the number 4, clean and new, placed perfectly centered on a white side table` |
| O07 | Llave etiquetada del Inquilino | Abre puertas, coleccionable | `a single brass door key on a small ring with a handwritten white paper tag tied with string, clean polished metal, the tag written in neat handwriting` |
| O08 | Walkie-talkie de juguete | Objeto de Elías niño, pistas | `1990s yellow plastic toy walkie-talkie, clean and new, antenna perfectly straight, small red LED glowing` |
| O09 | Retrato familiar de estudio | Decorado y acertijo | `late 1990s professional studio family portrait in a thin silver frame, father with rimless glasses, mother with pearls, 9-year-old boy in a sweater, all smiling identically, plain blue photo studio background` |
| O10 | Metrónomo de la consulta | Prólogo, acertijo de hipnosis | `minimalist black wooden pyramid metronome with a silver pendulum, flawless glossy finish, side view` |
| O11 | Maqueta de la casa | Acertijo central y arena del jefe | `white architectural scale model of a minimalist late 1990s house on a white base, extremely precise, tiny furniture inside, one window glowing with real light` |

---

## 7. Texturas y materiales

Carpeta: `assets/texturas/<material>/`

### 7.1 Materiales normales: descárgalos de bibliotecas (no uses IA)
Materiales **PBR completos** (color, normal, roughness y, si existen, AO y altura), a **2K**, en PNG o
JPG, de **ambientCG** (ambientcg.com) o **Poly Haven** (polyhaven.com/textures). Elige versiones
**limpias** (sin manchas ni desgaste fuerte):

| Carpeta | Búsqueda | Qué buscar |
|---------|----------|------------|
| `hormigon-pulido` | `Concrete` | Hormigón claro, liso y pulido |
| `yeso-blanco` | `Plaster` | Pared blanca lisa, casi sin textura |
| `moqueta` | `Carpet` | Moqueta beige de pelo corto |
| `madera-clara` | `Wood Floor` | Parquet claro de roble, limpio |
| `azulejo-blanco` | `Tiles` | Azulejo blanco cuadrado con junta fina (piscina y cocina) |
| `terrazo` | `Terrazzo` | Terrazo claro de grano fino |
| `marmol` | `Marble` | Mármol blanco con vetas suaves |
| `cuero` | `Leather` | Cuero liso beige o negro (sofás, sillón) |
| `metal-cepillado` | `Metal` | Acero inoxidable cepillado |
| `cesped` | `Grass` | Césped corto y uniforme |

### 7.2 Materiales especiales: con IA
Para estos necesito **solo la imagen de color** (1:1, repetible); los demás mapas los genero yo a partir de ella.
Añade al final de cada prompt:
```
seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows,
no perspective, clean, high detail, 4k --ar 1:1 --tile
```
(`--tile` solo existe en Midjourney; en otras herramientas basta con "seamless tileable".)

| Archivo | Prompt |
|---------|--------|
| `T01-papel-pintado-90s.png` | `subtle late 1990s wallpaper with a small repeating geometric pattern in off-white and pale beige` |
| `T02-papel-pintado-anomalia.png` | `subtle late 1990s off-white wallpaper with a small repeating geometric pattern where one motif in each repetition is slightly rotated and misaligned` |
| `T03-planos.png` | `clean white paper with precise thin blue architectural blueprint lines of house floor plans` |
| `T04-moqueta-patron.png` | `late 1990s hotel style carpet with a geometric pattern in muted beige, grey and dark teal` |
| `T05-estatica.png` | `analog television static noise, black and white grain with faint scanlines` |

### 7.3 Cielos (HDRI)
Carpeta: `assets/hdri/`. De **Poly Haven → HDRIs**, a **2K, formato .hdr**:
- 1 noche despejada y oscura (filtro *Night*).
- 1 noche urbana con luces lejanas (para la consulta del prólogo).
- 1 interior oscuro y limpio (filtro *Indoor*).

---

## 8. Interfaz y arte clave

Carpeta: `referencias/ui/`

| Archivo | Formato | Prompt |
|---------|---------|--------|
| `U01-arte-clave.png` | 16:9 | `Key art for a psychological horror video game, an extremely tall gaunt man in an immaculate navy suit and white gloves holding a glowing silver pocket watch, standing in a perfectly clean endless white hallway with identical doors, behind him in the distance a tall man in a beige suit with a symmetrical face and frozen smile holding a ring of labeled keys, dark and quiet, empty space at the top for the title, [ESTILO-ESCENA] --ar 16:9` |
| `U02-fondo-menu.png` | 16:9 | `Main menu background for a horror game, a single clean white door in a dark minimalist hallway, a thin line of cold light under the door, perfectly symmetrical composition, large empty dark space on the left for menu text, [ESTILO-ESCENA] --ar 16:9` |
| `U03-iconos.png` | 1:1 | `Set of 8 minimalist game UI icons, thin clean white line art on black background, consistent line weight: pocket watch, key with tag, polaroid photo, eye, ear, answering machine, golf club, revolver bullet, grid layout, no text --ar 1:1` |
| `U04-medidor-lucidez.png` | 16:9 | `Minimalist video game HUD concept for a sanity meter called "Lucidity", a clean silver pocket watch dial whose four marks fade one by one as sanity decreases, at the lowest level the marks duplicate and rotate slightly out of place, three states side by side: full, half, almost empty, black background --ar 16:9` |

**Título del juego:** aún no está decidido, así que todavía no generes el logo.

**Tipografías** (gratuitas para uso comercial, de Google Fonts): **Cormorant Garamond** (títulos),
**IBM Plex Mono** (notas, etiquetas de las llaves, ambiente noventero) e **Inter** (menús y
subtítulos) → `assets/fuentes/`.

---

## 9. Sonidos (efectos)

Carpeta: `assets/audio/efectos/` y `assets/audio/ambiente/`.
En un juego limpio y liminal, el sonido es **silencio con zumbidos**: neveras, fluorescentes, filtros de
piscina. Puedes **grabarlos tú** (muchos son de tu propia casa) o buscarlos en **Freesound** (filtrando por
licencia CC0) o en el **Sonniss GDC Bundle**. WAV u OGG, sin música.

| Archivo | Qué es | Cómo conseguirlo |
|---------|--------|------------------|
| `pasos-moqueta-01..08` | Pasos sobre moqueta | Grábalo: camina con zapatos de vestir sobre una alfombra |
| `pasos-hormigon-01..08` | Pasos sobre suelo duro y liso | Grábalo con zapatos de suela dura |
| `pasos-correr-01..06` | Pasos corriendo | Grábalo |
| `puerta-abrir`, `puerta-cerrar-suave`, `puerta-cerrada-pomo` | Puertas modernas | Grábalo en casa |
| `zumbido-fluorescente-loop` | Zumbido de tubo fluorescente | Freesound: `fluorescent hum` |
| `zumbido-nevera-loop` | Nevera | Grábalo: el micro pegado a tu nevera |
| `filtro-piscina-loop` | Agua de piscina y filtro | Freesound: `pool filter`, `pool ambience night` |
| `aspersores-loop` | Aspersores de jardín | Freesound: `sprinkler` |
| `reloj-tictac-loop` | Tic-tac del reloj de bolsillo | Grábalo con un reloj real, muy cerca |
| `llaves-tintineo-01..05` | Aro de llaves del Inquilino | Grábalo: agita un manojo de llaves despacio |
| `tela-limpiar-01..05` | Trapo frotando una superficie | Grábalo: frota un trapo sobre una mesa |
| `contestador-pitido`, `contestador-cinta` | Contestador automático | Freesound: `answering machine beep` |
| `estatica-tv-loop` | Estática de tele de tubo | Freesound: `tv static` |
| `golpe-palo-01..05` | Impactos del palo de golf | Grábalo: golpea una col o una almohada con un palo |
| `revolver-disparo-01..03`, `revolver-recarga`, `revolver-vacio` | Revólver | Sonniss GDC (packs de armas) |
| `caja-musica-nana` | Melodía de caja de música | Podemos componerla; de momento cualquier CC0 de Freesound: `music box` |
| `ambiente-casa-noche-loop` | Silencio de casa: tono grave casi inaudible | Grábalo: 2 minutos de "silencio" de tu casa de noche |
| `ambiente-lluvia-ventana-loop` | Lluvia en la ventana (prólogo) | Grábalo un día de lluvia, o Freesound: `rain window` |

Las **voces y sonidos vocales** las grabas tú siguiendo la guía (`02-guia-de-recursos.md`, sección 7).
Te enviaré los guiones con los identificadores de cada frase cuando cerremos la trama del Capítulo 1.

---

## 10. Animaciones (Mixamo)

Sigue la sección 5 de `02-guia-de-recursos.md`. Cuando tengamos el modelo 3D de Adrián (P01-adrian-3d),
súbelo a Mixamo con *Upload Character* para que las animaciones se ajusten a su cuerpo.
Mientras tanto, usa el personaje **"Y Bot"** de Mixamo para que pueda empezar a programar el movimiento.
Añade también, para los rasgos de los personajes: `Standing Idle` (rígido), `Counting`, `Wiping`
(limpiar) y `Looking At Watch`, o lo más parecido que encuentres.

---

## 11. Lista de control (márcala al subir)

**Tanda 1: estilo y protagonistas** (lo primero)
- [ ] S01, S02, S03 (estilo)
- [ ] P01 Adrián: hoja, cara, 3D y escena
- [ ] P04 Inquilino: hoja, cara, 3D y escena
- [ ] Mixamo: Y Bot y animaciones básicas

**Tanda 2: entornos**
- [ ] E01 a E10 (y las versiones de anomalía ★)
- [ ] E11 detalles
- [ ] Texturas 7.1 y HDRI 7.3

**Tanda 3: resto de personajes y criaturas**
- [ ] P02, P03, P05 y P06
- [ ] C01, C02, C03 y C04

**Tanda 4: objetos, texturas especiales, interfaz y sonido**
- [ ] O01 a O11
- [ ] T01 a T05
- [ ] U01 a U04 y tipografías
- [ ] Sonidos de la sección 9

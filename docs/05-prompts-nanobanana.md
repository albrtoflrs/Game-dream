# Prompts para Nano Banana (listos para copiar y pegar)

Este archivo tiene **los 79 prompts del encargo ya completos**: los bloques de estilo están dentro y el
formato va escrito al final. Solo tienes que copiar el bloque y pegarlo. Qué es cada recurso y para qué
sirve está en `03-encargo-recursos-cap1.md`; aquí está solo cómo generarlo.

> Este archivo se genera a partir de `03-encargo-recursos-cap1.md`. Si cambiamos un diseño, lo regenero.

---

## Cómo usar Nano Banana en este proyecto

### 1. Dónde generar
- **Google AI Studio** (aistudio.google.com) es la mejor opción: en el panel de la derecha puedes elegir
  el **formato (aspect ratio)** y la **resolución**. Elige el modelo de imagen de Gemini (Nano Banana).
- **App de Gemini** (gemini.google.com o el móvil): también sirve; elige la opción de crear imágenes.
- Si tienes **Nano Banana Pro**, úsalo: da más resolución (2K y 4K) y mantiene mejor a los personajes.
- Descarga siempre la imagen **a tamaño completo**.

### 2. El formato (16:9, 3:4, 1:1)
Cada prompt termina en *"Aspect ratio 16:9."* (o el que toque). Si Nano Banana lo ignora:
1. En AI Studio, elígelo en el panel de la derecha.
2. Si no hay opción, **adjunta el lienzo gris** del formato correcto que he dejado en
   `referencias/plantillas/` (`lienzo-16x9.png`, `lienzo-3x4.png` o `lienzo-1x1.png`) y empieza el
   prompt con: `Use the attached grey image only as the canvas size and aspect ratio.`

### 3. No hay prompt negativo
Nano Banana no tiene campo de prompt negativo. Lo que no queremos (suciedad, sangre, desorden) ya está
dentro del texto. Si aun así aparece algo, **corrígelo hablando con él** en la misma conversación:
`Keep everything exactly the same but remove the dirt on the walls.`

### 4. Consistencia: el paso más importante
Nano Banana mantiene a los personajes y el estilo **si le adjuntas imágenes de referencia**:

1. **Primero la imagen de estilo.** Genera S01, S02 y S03 y elige la mejor: esa es tu
   **imagen maestra de estilo**.
2. **Una conversación por personaje.** Empieza por la hoja (`-hoja`). Si las 4 vistas no se parecen
   entre sí, genera primero solo la vista de frente y después pide:
   `Using this exact character, create a turnaround sheet with front, side, back and three-quarter views.`
3. **Para la cara, el 3D y la escena** del mismo personaje, sigue en esa conversación o abre otra
   adjuntando la hoja, y **pon esta frase al principio del prompt**:
   ```
   Use the attached character sheet as the exact reference for this character: same face, proportions, hairstyle and clothes.
   ```
4. **Para todos los entornos y escenas**, adjunta la imagen maestra de estilo y **pon esta frase al principio**:
   ```
   Match the lighting, color palette, level of detail and overall style of the attached reference image.
   ```
   Si en la escena sale un personaje, adjunta también su hoja (Nano Banana acepta varias imágenes).
5. **Versiones de anomalía (★):** lo mejor es generarlas **justo después de la escena normal, en la misma
   conversación**, con este texto (así se mantiene la misma habitación):
   ```
   Now show exactly the same scene, same camera angle and lighting, but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still.
   ```
   El prompt completo de abajo sirve si prefieres generarla por separado.
6. **Corrige en vez de repetir.** Si una imagen está casi bien, pide el cambio en la conversación
   (`Keep everything identical but make his neck slightly longer`). Es más rápido y mantiene lo que te gustaba.

### 5. Marca de agua
Algunas versiones de Gemini añaden un pequeño logo en una esquina. En las **referencias no importa**. En las
**texturas (T01–T05)** y las imágenes **3D**, súbelas igual: yo las recorto y arreglo al procesarlas.

### 6. Al terminar cada tanda
Súbelas con los nombres exactos a sus carpetas (ver `02-guia-de-recursos.md`) y añade un `notas.md` diciendo
qué prompts modificaste y qué correcciones pediste en la conversación.

---

## Tanda 1: estilo y protagonistas

### `S01-estilo-maestra.png` · formato 16:9
```
Interior of a large minimalist modern house built in the late 1990s, seen at night, a double-height living room with white walls, polished pale concrete floor and a huge black glass window wall reflecting the room, low beige leather sofas arranged in perfect symmetry, a single warm lamp on, everything immaculate, the same hallway visible through three different doorways at once, a tall thin man in a dark navy suit standing perfectly still in the center, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `S02-estilo-repeticion.png` · formato 16:9
```
A long clean white hallway inside a minimalist late 1990s house at night, identical white doors repeating on both sides into infinity, identical framed family photos between every door, a recessed ceiling light every few meters, beige carpet, at the far end the hallway seems to continue into a copy of itself, cold quiet atmosphere, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `S03-estilo-geometria.png` · formato 16:9
```
A clean minimalist white staircase inside a late 1990s modern house at night that loops into itself like an impossible Penrose staircase, floating white concrete steps, thin steel handrail, doors placed on the walls at wrong angles, a window showing the same room from outside, calm precise cold lighting, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `P01-adrian-hoja.png` · formato 16:9
```
Character turnaround of Adrián Vela, a 38-year-old Hispanic male mentalist, extremely tall and gaunt, slightly too long neck and unusually long thin fingers, pale skin, black hair with a perfectly straight ruler-precise side part, flawlessly clean-shaven, pale grey unblinking eyes, immaculate dark navy suit with every button fastened, white shirt buttoned to the very top with no tie, spotless white cotton gloves, mirror-polished black shoes, a mirror-polished silver pocket watch chain on the waistcoat, perfectly symmetrical rigid posture, obsessive-compulsive neatness, unsettling but elegant, shown in four views side by side: front view, side view, back view, three-quarter view, standing in a relaxed A-pose, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `P01-adrian-cara.png` · formato 1:1
```
Facial expression sheet of the same character Adrián Vela, gaunt pale 38-year-old Hispanic man with black hair in a perfectly straight side part, clean-shaven, pale grey unblinking eyes, grid of 6 head portraits: neutral unblinking stare, intense focused concentration, contained terror with a perfectly still face, cold anger, exhausted with one hair out of place, small polite smile that does not reach the eyes, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 1:1.
```

### `P01-adrian-3d.png` · formato 3:4
```
Adrián Vela, extremely tall and gaunt 38-year-old Hispanic man, long neck, long thin fingers, black hair with a perfectly straight side part, clean-shaven, immaculate dark navy suit fully buttoned, white shirt buttoned to the top without tie, white cotton gloves, polished black shoes, silver pocket watch chain, standing in A-pose with arms 45 degrees away from the body, palms facing down, feet shoulder width apart, neutral expression, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `P01-adrian-escena.png` · formato 16:9
```
Over-the-shoulder third person video game view of Adrián Vela, an extremely tall gaunt man in an immaculate dark navy suit and white gloves, walking through a long clean white hallway of a minimalist late 1990s house at night, holding up a mirror-polished silver pocket watch that emits a soft cold light, carefully stepping only in the center of each floor tile, identical doors repeating ahead, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `P04-inquilino-hoja.png` · formato 16:9
```
Character turnaround of "The Tenant", an unsettling man of impossible-to-guess age, 2.05 meters tall and thin, his face is perfectly symmetrical as if one half were mirrored, unnaturally smooth poreless skin, a kind frozen smile that never moves, hair combed back into a rigid helmet-like shape, immaculate beige late 1990s real estate agent suit, white gloves, a ring of many keys on his belt each with a small handwritten paper tag, holding a folded white cleaning cloth, perfectly upright posture, polite and terrifying, shown in four views side by side: front view, side view, back view, three-quarter view, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `P04-inquilino-cara.png` · formato 1:1
```
Facial expression sheet of the same character "The Tenant", man with an unnaturally symmetrical poreless face and rigid combed-back hair, grid of 6 head portraits where the frozen kind smile never changes but the eyes do: polite welcome, attentive listening, quiet disapproval, cold fury, the head tilted at an impossible angle, eyes perfectly wide open, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 1:1.
```

### `P04-inquilino-3d.png` · formato 3:4
```
"The Tenant", tall thin man with a perfectly symmetrical smooth face and frozen kind smile, rigid combed-back hair, immaculate beige late 1990s suit, white gloves, ring of labeled keys on the belt, standing in A-pose with arms slightly away from the body, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `P04-inquilino-escena.png` · formato 16:9
```
Cinematic shot of a tall thin man in an immaculate beige 1990s suit with a perfectly symmetrical face and a frozen kind smile, standing at the end of a clean dark minimalist living room, carefully straightening a picture frame with white gloved hands while looking directly at the viewer, a ring of labeled keys at his belt, a single cold light above him, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```


---

## Tanda 2: entornos

### `E01-consulta.png` · formato 16:9
*Consulta de Adrián (prólogo, mundo real)*

```
A private therapy office at night in a city high-rise, obsessively tidy, books arranged by color and height, pencils aligned at exact right angles on a glass desk, a black leather hypnosis recliner in the exact center of the room, a wooden metronome, a large window with rain and blurred city lights, cold blue night light and one warm desk lamp, a thin young man sitting in the recliner with eyes closed, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E02-exterior.png` · formato 16:9
*Exterior de la casa*

```
A minimalist white modern house built in the late 1990s standing alone in the middle of a perfectly mowed flat lawn at night, large black glass windows, every window lit with exactly the same warm light, a perfectly straight concrete path leading to the door, identical young trees in a row, fog low on the ground, no neighbors, no sky details, only darkness, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E02-exterior-anomalia.png` · formato 16:9
> Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).

```
A minimalist white modern house built in the late 1990s standing alone in the middle of a perfectly mowed flat lawn at night, large black glass windows, every window lit with exactly the same warm light, a perfectly straight concrete path leading to the door, identical young trees in a row, fog low on the ground, no neighbors, no sky details, only darkness, the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E03-pasillo.png` · formato 16:9
*Recibidor y pasillo que se repite*

```
Entrance hall of a minimalist late 1990s house at night continuing into a long white hallway with identical doors on both sides, identical framed family portraits between every door, beige carpet, recessed ceiling lights, at the end of the hallway the same entrance hall appears again, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E03-pasillo-anomalia.png` · formato 16:9
> Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).

```
Entrance hall of a minimalist late 1990s house at night continuing into a long white hallway with identical doors on both sides, identical framed family portraits between every door, beige carpet, recessed ceiling lights, at the end of the hallway the same entrance hall appears again, the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E04-salon.png` · formato 16:9
*Salón de doble altura (zona central)*

```
Double-height minimalist living room of a late 1990s modern house at night, polished pale concrete floor, low beige leather sofas in perfect symmetry, a glass coffee table with three identical objects perfectly aligned, a huge black glass window wall reflecting the room, an upper walkway with a thin steel railing, a CRT television on a low white cabinet, one warm floor lamp, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E04-salon-anomalia.png` · formato 16:9
> Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).

```
Double-height minimalist living room of a late 1990s modern house at night, polished pale concrete floor, low beige leather sofas in perfect symmetry, a glass coffee table with three identical objects perfectly aligned, a huge black glass window wall reflecting the room, an upper walkway with a thin steel railing, a CRT television on a low white cabinet, one warm floor lamp, the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E05-piscina.png` · formato 16:9
*Piscina de noche*

```
Rectangular outdoor swimming pool of a minimalist late 1990s house at night, perfectly still turquoise water lit from underwater lights, white square tiles, white lounge chairs aligned at equal distances, the pool is far longer than the house, the far end disappears into darkness, a single towel folded perfectly on one chair, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E05-piscina-anomalia.png` · formato 16:9
> Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).

```
Rectangular outdoor swimming pool of a minimalist late 1990s house at night, perfectly still turquoise water lit from underwater lights, white square tiles, white lounge chairs aligned at equal distances, the pool is far longer than the house, the far end disappears into darkness, a single towel folded perfectly on one chair, the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E06-cocina.png` · formato 16:9
*Cocina*

```
Spotless white minimalist late 1990s kitchen at night, glossy white cabinets with no handles, a long white counter with three identical plates, glasses and cutlery set with ruler precision, the refrigerator door slightly open emitting cold light, a wall calendar from 1999 with every day crossed out with identical neat lines, a cold fluorescent light under the cabinets, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E06-cocina-anomalia.png` · formato 16:9
> Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).

```
Spotless white minimalist late 1990s kitchen at night, glossy white cabinets with no handles, a long white counter with three identical plates, glasses and cutlery set with ruler precision, the refrigerator door slightly open emitting cold light, a wall calendar from 1999 with every day crossed out with identical neat lines, a cold fluorescent light under the cabinets, the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E07-dormitorio-nino.png` · formato 16:9
*Dormitorio de Elías niño*

```
A 9-year-old boy's bedroom in a minimalist late 1990s house at night, the bed made perfectly flat, toys arranged on shelves by size and color, drawings on the wall all identical showing a tall man in a beige suit, a toy walkie-talkie centered on the pillow, a closet door open exactly a few centimeters with darkness inside, a soft blue nightlight, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E08-estudio.png` · formato 16:9
*Estudio del arquitecto (arena del jefe)*

```
Large architect's studio at night inside a minimalist house, white walls covered with precise blueprints of the same house, a central white table holding a detailed white scale model of the house, many smaller identical scale models on shelves around the room, drafting lamps casting cold precise light, polished concrete floor with a faint grid, wide open space suitable for a boss fight, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E09-escalera.png` · formato 16:9
*Escalera imposible*

```
Floating white concrete staircase inside a minimalist late 1990s house at night that impossibly connects back to its own beginning, thin steel handrail, tall narrow window showing the same staircase outside, calm cold light, clean shadows, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E10-barrio.png` · formato 16:9
*Barrio residencial (exploración libre)*

```
An empty early 2000s suburban neighborhood at night, identical white houses with identical cars in identical driveways repeating to the horizon, perfectly mowed lawns, garden sprinklers running in sync, orange street lamps at equal distances, no people, a single lit window in every house at the same position, the street curves upward gently in the distance like a dream, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E10-barrio-anomalia.png` · formato 16:9
> Mejor: en la misma conversación, después de la imagen anterior, pide "Now show the same scene but subtly wrong: ..." (ver el apartado de consistencia).

```
An empty early 2000s suburban neighborhood at night, identical white houses with identical cars in identical driveways repeating to the horizon, perfectly mowed lawns, garden sprinklers running in sync, orange street lamps at equal distances, no people, a single lit window in every house at the same position, the street curves upward gently in the distance like a dream, the same scene but subtly wrong: the room is slightly longer than it should be, one object duplicated, a door that was not there before, a distant figure standing perfectly still, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `E11-detalle-01.png` · formato 1:1
```
close-up of a hallway wall with framed family portraits of a father, mother and boy, in every frame the family is identical except the boy is turned slightly more away each time, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 1:1.
```

### `E11-detalle-02.png` · formato 1:1
```
close-up of a perfectly organized white drawer with objects aligned at right angles, among them one key with a handwritten paper tag that reads a single word in Spanish, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 1:1.
```

### `E11-detalle-03.png` · formato 1:1
```
close-up of a white door with seven identical locks arranged in a perfect vertical line, a small brass plaque, clean and polished, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 1:1.
```


---

## Tanda 3: personajes secundarios y criaturas

### `P02-elias-hoja.png` · formato 16:9
```
Character turnaround of Elías Ferrer, a pale very thin 27-year-old Hispanic man, short black hair carefully combed, large dark gentle frightened eyes, clean-shaven, checkered shirt buttoned to the top and tucked into beige trousers, plastic hospital wristband, clean white sneakers with perfectly tied laces, hands held together symmetrically, fragile and sympathetic, not monstrous, shown in four views side by side: front view, side view, back view, three-quarter view, standing in a relaxed A-pose, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `P02-elias-cara.png` · formato 1:1
```
Facial expression sheet of the same character Elías Ferrer, pale thin 27-year-old Hispanic man with carefully combed short black hair and large dark eyes, grid of 6 head portraits: neutral distant stare, listening to something nobody else hears, panic, quiet crying, sudden lucid trust, unsettling blank smile, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 1:1.
```

### `P02-elias-3d.png` · formato 3:4
```
Elías Ferrer, pale very thin 27-year-old Hispanic man, short carefully combed black hair, large dark gentle eyes, clean-shaven, checkered shirt buttoned to the top tucked into beige trousers, plastic hospital wristband, clean white sneakers, standing in A-pose with arms 45 degrees away from the body, neutral expression, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `P03-elias-nino-hoja.png` · formato 16:9
```
Character turnaround of a 9-year-old Hispanic boy, young version of Elías, neatly combed black hair with a side part, huge dark eyes, perfectly ironed light blue pajamas buttoned to the top, clean house slippers, holding a yellow toy walkie-talkie with both hands, very still polite posture, melancholic not creepy, shown in four views side by side: front view, side view, back view, three-quarter view, standing in a relaxed A-pose, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `P03-elias-nino-escena.png` · formato 16:9
```
A 9-year-old boy in perfectly ironed light blue pajamas standing very still at the end of a long clean white hallway at night, holding a yellow toy walkie-talkie to his ear, lit by the cold light of a television in a dark room beside him, his shadow on the wall is slightly taller than it should be, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `P05-marta-hoja.png` · formato 16:9
```
Character turnaround of Marta, a 45-year-old Hispanic woman who looks like she stepped out of a late 1990s home appliance advertisement, perfectly set immobile hairstyle, cream knit twin set, pearl necklace, pressed beige skirt, spotless slippers, a fixed advertising smile, holding a folded white dish towel, obsessively neat, sad eyes, shown in four views side by side: front view, side view, back view, three-quarter view, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `P06-ramon-hoja.png` · formato 16:9
```
Character turnaround of Ramón, a 50-year-old Hispanic architect from the late 1990s, thin rimless glasses, short grey hair cut with geometric precision, immaculate white shirt, sharply creased grey trousers, a mechanical pencil and a small folding ruler in his shirt pocket, stern perfectionist expression, measuring everything with his eyes, shown in four views side by side: front view, side view, back view, three-quarter view, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `C01-residentes-hoja.png` · formato 16:9
```
Creature design sheet of "The Residents", human-sized uncanny figures dressed in neat late 1990s casual clothes, smooth seamless matte skin like a mannequin, no fingernails, no eyebrows, featureless face with only a soft suggestion of a nose and closed eyelids, perfectly clean, standing in slightly unnatural frozen poses, front view, side view and three-quarter view, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `C01-residentes-3d.png` · formato 3:4
```
A single uncanny human-sized figure dressed in neat late 1990s casual clothes, beige sweater and grey trousers, smooth seamless matte skin like a mannequin, no fingernails, no eyebrows, featureless face with only a soft suggestion of a nose and closed eyelids, standing in A-pose with arms slightly away from the body, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `C01-residentes-escena.png` · formato 16:9
```
Several uncanny featureless mannequin-like people in neat late 1990s clothes standing perfectly still in a clean dark minimalist living room at night, each one frozen in a slightly different unnatural pose, all of them closer to the viewer than they should be, smooth matte skin, closed eyelids, one warm lamp, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `C02-repetidos-concepto.png` · formato 16:9
```
Creature design of "The Repeated", a group of identical copies of the same pale man in a white short-sleeve shirt and thin dark tie, all performing the same obsessive ritual in perfect sync, aligning glasses of water on a long white table, counting silently with moving lips, faces calm and blank, perfectly clean minimalist room, one copy turning its head toward the viewer, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `C02-repetidos-3d.png` · formato 3:4
```
A single pale man in a white short-sleeve shirt, thin dark tie and grey trousers, calm blank face, neatly combed hair, standing in A-pose with arms slightly away from the body, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `C03-anfitriona-hoja.png` · formato 16:9
```
Creature design sheet of "The Hostess", a 2.4-meter-tall nightmare version of a perfect late 1990s housewife, immaculate cream knit twin set and pearls, perfectly set immobile hairstyle, arms twice as long as normal holding a spotless white towel, an advertising smile twice as wide as a human smile but clean and perfect, neck slightly too long and turned at a wrong angle, no blood, no dirt, front view, side view and three-quarter view, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `C03-anfitriona-3d.png` · formato 3:4
```
"The Hostess", a 2.4-meter-tall gaunt woman in an immaculate cream knit twin set, pearls and beige skirt, perfectly set immobile hairstyle, arms twice as long as normal, a perfect clean advertising smile twice as wide as a human smile, slightly too long neck, standing in A-pose with the long arms slightly away from the body, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `C03-anfitriona-escena.png` · formato 16:9
```
A 2.4-meter-tall woman in a cream twin set and pearls with arms twice as long as normal and an advertising smile twice as wide as a human smile, wiping an already spotless white kitchen counter in a minimalist late 1990s kitchen at night, her neck turned at a wrong angle to look at the viewer, cold under-cabinet light, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `C04-arquitecto-hoja.png` · formato 16:9
```
Boss creature design sheet of "The Architect", a 4-meter-tall nightmare version of a perfectionist architect, a perfectly straight geometric body whose limbs bend only at exact 90 degree angles, smooth pale skin like tracing paper with thin blue architectural blueprint lines moving across it, white shirt and creased grey trousers fused into the body, a calm human face with thin rimless glasses projecting a grid of cold light, a mechanical pencil as long as a spear in one hand, clean and precise, no gore, front view, side view and three-quarter view, character design sheet, stylized realism, AAA psychological horror video game character concept art, neutral flat light grey background, even soft studio lighting, no dramatic shadows, clean presentation, immaculate clothing with precise folds, consistent proportions across views. Aspect ratio 16:9.
```

### `C04-arquitecto-3d.png` · formato 3:4
```
"The Architect", a 4-meter-tall geometric humanoid with a perfectly straight body and limbs that bend only at exact 90 degree angles, smooth pale tracing-paper skin with thin blue blueprint lines, white shirt and creased grey trousers fused into the body, calm human face with thin rimless glasses, standing in A-pose, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 3:4.
```

### `C04-arquitecto-escena.png` · formato 16:9
```
Boss fight scene in a large architect's studio at night, a 4-meter-tall geometric humanoid with limbs bent at exact right angles and blueprint lines moving on its pale skin, its rimless glasses projecting a grid of cold light across the walls, white scale models of the same house all around, the walls and floor of the room folding and rearranging like paper, a tall thin man in a navy suit in the foreground holding a glowing pocket watch, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```


---

## Tanda 4: objetos, texturas e interfaz

### `O01-reloj-concepto.png` · formato 1:1
*Reloj de bolsillo de Adrián*

```
mirror-polished silver pocket watch open, flawless engraved lid with concentric circles, four small marks on the dial instead of twelve numbers, the hands moving backwards, faint cold white glow, long silver chain, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O01-reloj-3d.png` · formato 1:1
```
a single mirror-polished silver pocket watch open, flawless engraved lid with concentric circles, four small marks on the dial instead of twelve numbers, the hands moving backwards, faint cold white glow, long silver chain, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O02-palo-golf-concepto.png` · formato 1:1
*Palo de golf del padre*

```
late 1990s steel golf iron club, perfectly polished, clean black leather grip, the head reflecting cold light, initials "R.F." engraved precisely on the shaft, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O02-palo-golf-3d.png` · formato 1:1
```
a single late 1990s steel golf iron club, perfectly polished, clean black leather grip, the head reflecting cold light, initials "R.F." engraved precisely on the shaft, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O03-revolver-concepto.png` · formato 1:1
*Revólver del padre*

```
clean stainless steel six-shot revolver from the 1990s, immaculate polish, black rubber grip, kept inside an open white foam-lined case with exactly six bullets aligned, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O03-revolver-3d.png` · formato 1:1
```
a single clean stainless steel six-shot revolver from the 1990s, immaculate polish, black rubber grip, kept inside an open white foam-lined case with exactly six bullets aligned, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O04-fragmento-concepto.png` · formato 1:1
*Fragmento de memoria*

```
a single polaroid photograph floating perfectly level in the air, clean white border, soft cold glow, the image inside is slightly out of focus and shows a family of three, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O04-fragmento-3d.png` · formato 1:1
```
a single a single polaroid photograph floating perfectly level in the air, clean white border, soft cold glow, the image inside is slightly out of focus and shows a family of three, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O05-caja-musica-concepto.png` · formato 1:1
*Caja de música*

```
minimalist white lacquered music box from the 1990s, open lid, tiny porcelain figure of a boy in pajamas, visible brass cylinder, small keyhole on the front, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O05-caja-musica-3d.png` · formato 1:1
```
a single minimalist white lacquered music box from the 1990s, open lid, tiny porcelain figure of a boy in pajamas, visible brass cylinder, small keyhole on the front, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O06-contestador-concepto.png` · formato 1:1
*Contestador automático*

```
late 1990s home answering machine with microcassette, beige plastic, blinking red message light showing the number 4, clean and new, placed perfectly centered on a white side table, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O06-contestador-3d.png` · formato 1:1
```
a single late 1990s home answering machine with microcassette, beige plastic, blinking red message light showing the number 4, clean and new, placed perfectly centered on a white side table, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O07-llave-concepto.png` · formato 1:1
*Llave etiquetada del Inquilino*

```
a single brass door key on a small ring with a handwritten white paper tag tied with string, clean polished metal, the tag written in neat handwriting, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O07-llave-3d.png` · formato 1:1
```
a single a single brass door key on a small ring with a handwritten white paper tag tied with string, clean polished metal, the tag written in neat handwriting, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O08-walkie-concepto.png` · formato 1:1
*Walkie-talkie de juguete*

```
1990s yellow plastic toy walkie-talkie, clean and new, antenna perfectly straight, small red LED glowing, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O08-walkie-3d.png` · formato 1:1
```
a single 1990s yellow plastic toy walkie-talkie, clean and new, antenna perfectly straight, small red LED glowing, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O09-retrato-concepto.png` · formato 1:1
*Retrato familiar de estudio*

```
late 1990s professional studio family portrait in a thin silver frame, father with rimless glasses, mother with pearls, 9-year-old boy in a sweater, all smiling identically, plain blue photo studio background, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O09-retrato-3d.png` · formato 1:1
```
a single late 1990s professional studio family portrait in a thin silver frame, father with rimless glasses, mother with pearls, 9-year-old boy in a sweater, all smiling identically, plain blue photo studio background, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O10-metronomo-concepto.png` · formato 1:1
*Metrónomo de la consulta*

```
minimalist black wooden pyramid metronome with a silver pendulum, flawless glossy finish, side view, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O10-metronomo-3d.png` · formato 1:1
```
a single minimalist black wooden pyramid metronome with a silver pendulum, flawless glossy finish, side view, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `O11-maqueta-concepto.png` · formato 1:1
*Maqueta de la casa*

```
white architectural scale model of a minimalist late 1990s house on a white base, extremely precise, tiny furniture inside, one window glowing with real light, game prop concept art, stylized realism, isolated on plain dark grey background, three-quarter view, soft clean studio light with subtle rim light, immaculate polished materials, late 1990s design, AAA psychological horror game asset. Aspect ratio 1:1.
```

### `O11-maqueta-3d.png` · formato 1:1
```
a single white architectural scale model of a minimalist late 1990s house on a white base, extremely precise, tiny furniture inside, one window glowing with real light, single subject, centered, full body fully visible, plain pure white background, soft even diffuse lighting, no cast shadows, orthographic front view, neutral pose, sharp details, game asset reference. Aspect ratio 1:1.
```

### `T01-papel-pintado-90s.png` · formato 1:1
> Textura: revisa que no haya marca de agua (ver notas).

```
subtle late 1990s wallpaper with a small repeating geometric pattern in off-white and pale beige, seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows, no perspective, clean, high detail. Aspect ratio 1:1.
```

### `T02-papel-pintado-anomalia.png` · formato 1:1
> Textura: revisa que no haya marca de agua (ver notas).

```
subtle late 1990s off-white wallpaper with a small repeating geometric pattern where one motif in each repetition is slightly rotated and misaligned, seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows, no perspective, clean, high detail. Aspect ratio 1:1.
```

### `T03-planos.png` · formato 1:1
> Textura: revisa que no haya marca de agua (ver notas).

```
clean white paper with precise thin blue architectural blueprint lines of house floor plans, seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows, no perspective, clean, high detail. Aspect ratio 1:1.
```

### `T04-moqueta-patron.png` · formato 1:1
> Textura: revisa que no haya marca de agua (ver notas).

```
late 1990s hotel style carpet with a geometric pattern in muted beige, grey and dark teal, seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows, no perspective, clean, high detail. Aspect ratio 1:1.
```

### `T05-estatica.png` · formato 1:1
> Textura: revisa que no haya marca de agua (ver notas).

```
analog television static noise, black and white grain with faint scanlines, seamless tileable texture, flat top-down orthographic view, even flat lighting, no shadows, no perspective, clean, high detail. Aspect ratio 1:1.
```

### `U01-arte-clave.png` · formato 16:9
```
Key art for a psychological horror video game, an extremely tall gaunt man in an immaculate navy suit and white gloves holding a glowing silver pocket watch, standing in a perfectly clean endless white hallway with identical doors, behind him in the distance a tall man in a beige suit with a symmetrical face and frozen smile holding a ring of labeled keys, dark and quiet, empty space at the top for the title, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `U02-fondo-menu.png` · formato 16:9
```
Main menu background for a horror game, a single clean white door in a dark minimalist hallway, a thin line of cold light under the door, perfectly symmetrical composition, large empty dark space on the left for menu text, clean liminal space, late 1990s and early 2000s interior design, immaculate spotless surfaces, no dirt no decay no clutter, perfectly aligned objects, symmetrical composition, dark and quiet night atmosphere, few precise light sources, clean soft shadows falling into deep darkness, eerie stillness, uncanny emptiness, something subtly wrong with the space, muted palette of off-white, pale beige and cold blue with a single warm accent light, subtle film grain, stylized realism, AAA psychological horror video game concept art, cinematic, high detail. Aspect ratio 16:9.
```

### `U03-iconos.png` · formato 1:1
```
Set of 8 minimalist game UI icons, thin clean white line art on black background, consistent line weight: pocket watch, key with tag, polaroid photo, eye, ear, answering machine, golf club, revolver bullet, grid layout, no text. Aspect ratio 1:1.
```

### `U04-medidor-lucidez.png` · formato 16:9
```
Minimalist video game HUD concept for a sanity meter called "Lucidity", a clean silver pocket watch dial whose four marks fade one by one as sanity decreases, at the lowest level the marks duplicate and rotate slightly out of place, three states side by side: full, half, almost empty, black background. Aspect ratio 16:9.
```


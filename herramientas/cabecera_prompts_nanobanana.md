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

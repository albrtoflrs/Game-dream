# Registro de decisiones

Cada decisión tomada queda aquí con su fecha. Si algo cambia, se tacha y se añade la nueva.

| Fecha | Tema | Decisión | Notas |
|-------|------|----------|-------|
| 2026-12-18 | Lenguaje | **Rust** | Requisito del proyecto |
| 2026-12-18 | Motor | **Bevy** (propuesto, pendiente de confirmar) | Alternativa: Fyrox |
| 2026-12-18 | Cámara | **Tercera persona**, cámara al hombro | Se verán el personaje y sus animaciones: hacen falta modelo con rig y animaciones |
| 2026-12-18 | Combate | **Combate completo** | Ver preguntas abiertas abajo |
| 2026-12-18 | Recursos | **Los proporciona el usuario** siguiendo `02-guia-de-recursos.md` | Imágenes, hojas de personaje, referencias, modelos y audio |
| 2026-12-18 | Voces | **Las graba el usuario** (ver guía, sección 7) | Efectos de voz aplicados en el motor |
| 2026-12-18 | Estilo | Realista estilizado (por defecto, pendiente de confirmar) | |
| 2026-12-18 | Escenarios | **Liminales, limpios y oscuros**; el desorden es **mental**, no físico | Ver `04-direccion-de-arte.md` |
| 2026-12-18 | Desorden mental | **Geometría imposible, repetición y bucles, cambios sutiles** | Descartado: escala y lugar incorrectos (se puede usar de forma puntual) |
| 2026-12-18 | Iluminación | **Oscuro pero limpio** | Pocas luces precisas y una luz cálida como ancla |
| 2026-12-18 | Época | **Finales de los 90 y principios de los 2000** | |
| 2026-12-18 | Capítulo 1 | ~~Casona antigua latinoamericana~~ → **casa moderna minimalista de finales de los 90** | El padre es el arquitecto que la diseñó |
| 2026-12-18 | Criaturas | **Limpias e inquietantes** (maniquíes, caras sin rasgos, sonrisas perfectas) | Sin sangre ni suciedad al principio |
| 2026-12-18 | Evolución visual | **El estilo se degrada con la salud mental de Elías**, como el avance de una enfermedad | Tabla por capítulos en `04-direccion-de-arte.md` |
| 2026-12-18 | Personajes | **Personas inquietantes, fuera de lo normal, con rasgos obsesivo-compulsivos** | Rediseñados Adrián y el Inquilino (ya no tiene cerradura en la cara) |
| 2026-12-18 | Generador de imágenes | **Nano Banana** (Gemini) | Prompts adaptados en `05-prompts-nanobanana.md` |
| 2026-12-18 | Plataforma | **Móvil, en el navegador** (WebAssembly + WebGL2), además de ordenador | El usuario no tiene PC. Android e iPhone. Más adelante, posible app nativa |
| 2026-12-18 | Interfaz | **Minimalista y cinematográfica**: título condensado y fino, menú vertical a la izquierda, acento cálido, iconos de línea fina | Según la referencia de menú que envió el usuario |
| 2026-12-18 | Armas (provisional) | ~~Atizador~~ → **palo de golf**, revólver del padre y poderes con el reloj | Pendiente del diseño del combate |
| 2026-12-18 | Estilo de combate | **Pesado y táctico** (survival horror): pocas balas, recarga bala a bala, golpes con peso | Por defecto, se puede cambiar. Ver `07-prototipo.md` |
| 2026-12-18 | Vida | **La Lucidez es la vida**; a cero, Adrián se desploma y despierta en el último punto de control | |
| 2026-12-18 | Primer poder | **Detener el tiempo** con el reloj (gasta Lucidez) | Adrián nunca suelta el reloj: las armas van en la mano izquierda |
| 2026-12-18 | Android | **APK nativo** compilado en GitHub Actions, con **OpenGL ES** (no Vulkan) y escena a 480 px de alto | El Vulkan del teléfono de prueba se cerraba en `wgpu-hal/vulkan/descriptor.rs` |
| 2026-12-18 | Cámara | Sensibilidad más baja y **recolocación automática** detrás de Adrián al caminar | Petición del usuario |

## Preguntas abiertas que surgen del combate completo

Con combate completo hay que decidir cómo encaja en una mente que no es "real":

1. **¿Con qué se pelea?** Propuestas:
   - *Manifestaciones*: armas que salen de los recuerdos de Elías (el atizador de la chimenea,
     el revólver del padre, unas tijeras de quirófano…). Cada capítulo da armas nuevas ligadas a su tema.
   - *Poderes mentales*: empuje telequinético, destello de luz, hipnosis que paraliza, "romper la
     ilusión" de un enemigo.
   - Una mezcla de ambas (recomendado): cuerpo a cuerpo y armas de memoria, más poderes que gastan Lucidez.
2. **¿Estilo de combate?** Pesado y táctico (esquivar, apuntar, poca munición, tipo survival
   horror moderno) o rápido y fluido (combos, tipo acción).
3. **¿Cuánto combate respecto a exploración y acertijos?** Por ejemplo: 30 % combate,
   40 % exploración, 30 % acertijos y minijuegos.
4. **¿Las armas son armas de fuego?** Dentro de la mente podrían "fallar", mentir o convertirse
   en otra cosa con poca Lucidez.
5. **¿Jefes por capítulo?** Propuesta: un jefe principal por capítulo (la "forma" del miedo de
   ese lugar) y jefes opcionales en el mundo abierto.

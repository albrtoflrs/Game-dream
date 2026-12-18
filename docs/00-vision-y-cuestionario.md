# Game-dream — Documento de visión y cuestionario de diseño

> Estado: **borrador v0.1**. Todo lo que aparece aquí es una *propuesta* para discutir.
> Los nombres, giros de trama y mecánicas se pueden cambiar.

---

## 1. Concepto en una frase

Un mentalista entra en la mente de un paciente con esquizofrenia para ayudarlo, queda atrapado
y tiene que recorrer sus pesadillas (paranormales, absurdas y terroríficas) para encontrar la
salida, sin saber nunca del todo qué es real, qué es del paciente… y qué es suyo.

**Género:** terror psicológico, aventura y exploración en mundo semiabierto, con acertijos y minijuegos.
**Motor:** Rust (propuesta: Bevy, ver sección 6).
**Duración objetivo:** 6 capítulos de ~3,5 h o más cada uno (unas 21 h o más en total).

---

## 2. Propuesta inicial de trama (para discutir)

### Personajes

- **El mentalista (protagonista).** Nombre provisional: *Adrián Vela*. Tiene un don real
  o una técnica experimental (a decidir) para entrar en la mente de otras personas. Es arrogante
  con su método y arrastra una culpa: un caso anterior que salió mal.
- **El paciente.** Nombre provisional: *Elías Ferrer*. Tiene esquizofrenia paranoide. Es
  brillante, sensible y está asustado. Sus delirios tienen lógica interna: cada pesadilla es una
  forma de proteger algo.
- **"El Inquilino".** Una presencia que vive en la mente de Elías y cierra la salida cuando Adrián
  entra. ¿Es un síntoma, un trauma con forma, una entidad paranormal real o una parte del propio
  Adrián? Esa ambigüedad sostiene todo el juego.
- **Las Voces.** Personajes recurrentes (cada una con personalidad) que hablan al jugador. Algunas
  ayudan, otras mienten y otras cambian de bando.

### Estructura en 6 capítulos (propuesta)

| # | Título provisional | Lugar de la mente | Tema emocional | Revelación al cerrar |
|---|--------------------|-------------------|----------------|----------------------|
| 1 | **La casa que respira** | La casa de la infancia de Elías, viva y deformada | Miedo, primeras reglas de la mente | La salida existe, pero alguien la ha cerrado desde dentro |
| 2 | **El hospital de las mil puertas** | Recuerdos de los internamientos | Pérdida de control, desconfianza | Elías no confía en los "doctores", y Adrián lo es |
| 3 | **La ciudad sin rostros** | Una ciudad paranoica donde todos vigilan | Paranoia, vigilancia | El Inquilino conoce el pasado de Adrián |
| 4 | **El bosque de las voces** | Las alucinaciones auditivas convertidas en criaturas | Soledad, sonido como amenaza | Una de las Voces es la del paciente anterior de Adrián |
| 5 | **El teatro de la memoria rota** | El trauma de origen, representado una y otra vez | Culpa y verdad | Las mentes de Adrián y Elías se han mezclado |
| 6 | **El umbral** | El núcleo de ambas mentes | Aceptación o negación | Finales múltiples según las decisiones |

### Ideas para el giro principal (a elegir o combinar)

- A) El Inquilino es la parte de Adrián que quedó atrapada en el caso anterior.
- B) Adrián es en realidad el paciente, y "Elías" es su terapeuta intentando sacarlo.
- C) El Inquilino es real (paranormal) y se alimenta de mentes frágiles: Elías era solo el cebo.
- D) Ambigüedad total: el juego nunca lo confirma y los finales dan interpretaciones distintas.

---

## 3. Propuesta de mecánicas principales (para discutir)

- **Lucidez.** Un recurso que baja con el miedo, las Voces y el tiempo en zonas hostiles. Con poca
  lucidez el mundo cambia: aparecen caminos ocultos *y* peligros. No es solo una barra de "vida
  mental": se usa a propósito.
- **Lente de percepción.** Una habilidad para ver capas de la realidad (lo que Elías ve, lo que es
  recuerdo y lo que es del Inquilino). Base de muchos acertijos.
- **Las Voces como sistema.** Te dan pistas en tiempo real; tienes que aprender a quién creer.
  Las relaciones con ellas cambian la historia.
- **Fragmentos de memoria.** Coleccionables que reconstruyen el lore y desbloquean finales.
- **Arquitectura mental.** La mente se reorganiza: las puertas cambian de destino, los pasillos se
  alargan… Exploración sin mapas fijos en ciertas zonas.
- **Herramientas de mentalista.** Hipnosis, lectura en frío, sugestión: se usan sobre los
  "habitantes" de la mente para obtener información o calmar amenazas.

### Ideas de acertijos y minijuegos

- Acertijos de perspectiva (alinear fragmentos para formar objetos o caminos).
- Acertijos de sonido (seguir o silenciar Voces, partituras, frecuencias).
- Reconstrucción de recuerdos (ordenar escenas, detectar la mentira dentro del recuerdo).
- Hipnosis: minijuego de ritmo y concentración.
- Lectura en frío: diálogo deductivo para "leer" a un personaje.
- Cartas o tarot de la mente: un juego de cartas opcional con su propia progresión.
- Ajedrez o juegos de mesa contra el Inquilino, con reglas que se corrompen.
- Cajas de música, cerraduras de combinación y mecanismos dentro de la casa.

### Mundo abierto

Propuesta: **un mundo semiabierto por capítulo** (un "barrio" grande de la mente que exploras con
libertad), conectado a un **hub central** (el "vestíbulo" de la mente) al que puedes volver para
revisitar zonas, hacer misiones secundarias y buscar secretos.

---

## 4. Ambiente visual (propuesta)

- Oscuro pero dinámico: niebla volumétrica, luces que respiran, geometría que se mueve y colores
  que cambian según la lucidez.
- Cada capítulo con una paleta propia (ámbar enfermizo en la casa, verde clínico en el hospital,
  neón frío en la ciudad, azul y negro en el bosque, rojo teatral en el teatro…).
- Efectos de postprocesado: aberración cromática, grano, distorsión y glitches mentales.

---

## 5. Hablando claro sobre el alcance

Un juego de unas 21 h con gráficos "AAA" es un proyecto enorme: los estudios profesionales usan
equipos de 50 a 300 personas durante varios años. **Se puede hacer**, pero hay que planificarlo bien:

- **El código** (motor, movimiento, sistemas, IA, acertijos, guardado, shaders y efectos) lo puedo
  escribir contigo paso a paso en Rust.
- **Los recursos artísticos** (modelos 3D, texturas, animaciones, voces y música) son lo más caro.
  Opciones: bibliotecas gratuitas o de pago (Quixel/Fab, Poly Haven, Mixamo…), generación con IA
  (imágenes, 3D, voces), un artista, o tú mismo con Blender.
- **Estrategia recomendada:** construir primero una **"rebanada vertical"**: unos 30–60 min del
  Capítulo 1 con calidad final. Sirve para validar el estilo, el movimiento y las mecánicas antes
  de producir 21 h de contenido.

---

## 6. Propuesta técnica

- **Motor:** [Bevy](https://bevyengine.org) (Rust, ECS, renderizado PBR, niebla volumétrica,
  bloom, SSAO, TAA y sombras de calidad). Alternativa: **Fyrox** (Rust, incluye editor visual de
  escenas, más parecido a Unity).
- **Física:** Avian o Rapier.
- **Audio:** Kira (audio espacial y dinámico, clave para las Voces).
- **Escenas y niveles:** Blender → glTF → Bevy (con un flujo tipo "Blender como editor").
- **Diálogos:** Yarn Spinner para Rust (o un sistema propio basado en datos).

---

## 7. CUESTIONARIO COMPLETO

Responde lo que quieras, en el orden que quieras. "No sé, decide tú" también es una respuesta válida.

### A. Visión y alcance
1. ¿Es un proyecto personal o de aprendizaje, o quieres venderlo (Steam, consolas)?
2. ¿Trabajas solo o hay más personas (programadores, artistas, músicos)?
3. ¿Tienes presupuesto para recursos (modelos, música, actores de voz)? ¿Cuánto, aproximadamente?
4. ¿Cuánto tiempo a la semana le vas a dedicar? ¿Tienes alguna fecha objetivo?
5. ¿Aceptas empezar con una rebanada vertical del Capítulo 1 antes de producir el resto?

### B. Plataforma y hardware
6. ¿En qué plataformas debe correr? (Windows, Linux, macOS, Steam Deck, consolas)
7. ¿Qué PC tienes para probarlo? (tarjeta gráfica, CPU y RAM)
8. ¿Mando, teclado y ratón, o ambos?
9. ¿Qué experiencia tienes con Rust y con la programación en general?

### C. Cámara y movimiento
10. ¿Primera persona, tercera persona (cámara al hombro) o cámara fija o cinematográfica?
11. ¿Qué movimientos quieres? (correr, agacharse, saltar, trepar, deslizarse, esconderse, nadar…)
12. ¿El movimiento debe ser pesado y realista o ágil y fluido?
13. ¿Hay algún juego cuyo "feeling" de movimiento te guste como referencia?

### D. Protagonista
14. ¿Te gustan los nombres "Adrián Vela" y "Elías Ferrer"? ¿Género, edad y nacionalidad?
15. ¿Su poder de mentalista es un **don sobrenatural**, una **técnica científica experimental** o
    algo **ambiguo**?
16. ¿El protagonista habla (con voz) o es silencioso?
17. ¿Qué personalidad tiene? (cínico, empático, arrogante, atormentado…)

### E. El paciente y la representación de la esquizofrenia
18. ¿La esquizofrenia de Elías debe tratarse de forma respetuosa y realista (con el terror
    como metáfora) o de forma totalmente fantástica? *(Recomiendo lo primero: el juego gana
    profundidad y evitas estigmatizar a personas reales.)*
19. ¿Quieres un mensaje o tema de fondo? (empatía, culpa, identidad, la frontera entre cordura y locura…)
20. ¿Qué pasó en la vida de Elías? ¿Tienes ya ideas sobre su trauma?

### F. Trama, giro y finales
21. ¿Qué giro te gusta más: A, B, C o D (sección 2)? ¿O tienes otro?
22. ¿Quieres finales múltiples? ¿Cuántos? ¿Final "verdadero" oculto?
23. ¿Las decisiones del jugador cambian la historia (como en un juego narrativo) o es una historia fija?
24. ¿Te gustan los 6 capítulos propuestos? ¿Quieres cambiar, quitar o añadir lugares?
25. ¿Hay otros personajes que quieras sí o sí? (familia de Elías, el paciente anterior, una niña…)

### G. Tono y terror
26. ¿Qué tipo de miedo prefieres? (atmosférico y lento, sustos, criaturas que persiguen,
    horror corporal, terror existencial, surrealismo absurdo…) Pon un porcentaje si puedes.
27. ¿Hay límites de contenido? (gore, autolesiones, violencia explícita…) ¿Clasificación +16 o +18?
28. ¿Momentos de calma o humor entre el terror?

### H. Combate y amenazas
29. ¿Hay combate? Opciones: **sin combate** (huir, esconderse, usar la mente), **combate ligero**
    (habilidades mentales, sin armas) o **combate completo**.
30. ¿Puede morir el jugador? ¿Qué pasa al morir? (reaparecer, perder lucidez, el mundo cambia…)
31. ¿Jefes finales en cada capítulo?

### I. Mecánicas
32. ¿Qué te parecen Lucidez, Lente de percepción, Voces, Fragmentos y Herramientas de mentalista?
33. ¿Quieres progresión? (árbol de habilidades, mejoras, objetos)
34. ¿Inventario? ¿Libre o limitado (estilo survival horror)?
35. ¿Sistema de guardado libre o en puntos concretos?

### J. Acertijos y minijuegos
36. ¿Dificultad de los acertijos? (accesibles, medios o muy difíciles, tipo "papel y lápiz")
37. ¿Sistema de pistas opcional?
38. De la lista de minijuegos, ¿cuáles te gustan más? ¿Alguna otra idea?
39. ¿Los minijuegos son obligatorios o opcionales con recompensas?

### K. Mundo abierto y exploración
40. ¿Te convence "un mapa semiabierto por capítulo + hub central"? ¿O prefieres un único mundo
    continuo que cambia?
41. ¿Qué tipo de contenido secundario quieres? (misiones de Voces, coleccionables, zonas secretas,
    jefes opcionales, historias de otros "habitantes"…)
42. ¿Mapa en pantalla? ¿O un mapa que no es fiable (porque la mente miente)?
43. ¿Ciclo día/noche o clima dinámico dentro de la mente?

### L. Estilo visual
44. ¿Fotorrealista o realista estilizado (más fácil de conseguir con buena calidad)?
45. Referencias visuales que te gusten (juegos, películas, pintores, fotógrafos).
46. ¿Te gusta la idea de una paleta de color distinta por capítulo?

### M. Audio
47. ¿Música orquestal, electrónica o ambiental, o una mezcla?
48. ¿Diálogos con voces? ¿En qué idioma o idiomas?
49. ¿Audio binaural o 3D para las Voces (recomendado con auriculares)?

### N. Interfaz, idioma y accesibilidad
50. ¿Idioma principal: español? ¿Traducciones?
51. ¿HUD mínimo (inmersivo) o información visible?
52. ¿Opciones de accesibilidad? (subtítulos, reducir destellos, modo sin sustos, daltonismo…)

### O. Nombre
53. ¿Tienes nombre para el juego? Ideas provisionales: *Umbral*, *Inquilino*, *Mente Ajena*,
    *Las Voces de Elías*, *Fractura*.

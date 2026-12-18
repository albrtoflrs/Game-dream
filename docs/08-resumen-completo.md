# Game-dream · Resumen completo del proyecto

> Documento de referencia con **todo el contexto del juego**: historia, personajes, estilo,
> mecánicas, controles, decisiones tomadas, estado técnico y lo que falta.
> Última actualización: 18 de diciembre de 2026.

---

## 1. El juego en pocas palabras

**Título del Capítulo 1:** *La casa que respira*
**Género:** terror psicológico en tercera persona, con exploración en mundo semiabierto, acertijos,
minijuegos y combate.
**Premisa:** un mentalista, **Adrián Vela**, entra en la mente de su paciente con esquizofrenia,
**Elías Ferrer**, para ayudarle… y queda atrapado. Para salir tiene que recorrer sus pesadillas
(paranormales, absurdas y terroríficas) sin saber nunca del todo qué es real, qué es de Elías y qué
es suyo.
**Duración prevista:** 6 capítulos de unas 3,5 horas o más cada uno (más de 21 horas en total).
**Hecho en:** Rust, con el motor **Bevy 0.20** y la física **Avian 0.8**.
**Plataformas:** móvil (por el navegador y como app de Android) y ordenador.

---

## 2. Historia y lore

### Personajes principales

| Personaje | Quién es | Aspecto y rasgos |
|-----------|----------|------------------|
| **Adrián Vela** (protagonista) | Mentalista de 38 años. Arrogante con su método; arrastra la culpa de un caso anterior que salió mal. | Altísimo (1,95 m) y demacrado, cuello y dedos algo demasiado largos, piel pálida, pelo negro con raya lateral perfecta, ojos gris claro que casi no parpadean. Traje azul marino abotonado entero, camisa blanca abrochada hasta arriba sin corbata, **guantes blancos**, zapatos relucientes y un **reloj de bolsillo de plata**. Obsesivo: cuenta de cuatro en cuatro, toca el reloj cuatro veces, alinea objetos y no pisa las juntas del suelo. **Nunca suelta el reloj.** |
| **Elías Ferrer** (el paciente) | 27 años, esquizofrenia paranoide. Brillante, sensible y asustado. Sus delirios tienen lógica: cada pesadilla protege algo. Tres ingresos; nadie ha conseguido entrar en su mente. | Pálido, muy delgado, pelo negro corto muy bien peinado, ojos grandes y oscuros, camisa de cuadros abotonada hasta arriba, pulsera de hospital, manos siempre juntas y simétricas. |
| **Elías niño** (dentro de la mente) | Su versión de 9 años, que "habla con las Voces". | Pijama azul claro perfectamente planchado, walkie-talkie de juguete amarillo, muy quieto y educado. Da pena e inquietud, nunca miedo directo. |
| **El Inquilino** (antagonista) | La presencia que vive en la mente de Elías y **cierra la salida** cuando Adrián entra. Mantiene la mente *limpia y ordenada*: todo lo doloroso está guardado bajo llave. Cuanto más se deteriora Elías, más le cuesta mantener el orden y más peligroso se vuelve. | 2,05 m, edad imposible de calcular, cara perfectamente simétrica, piel sin poros, **sonrisa amable que nunca se mueve**, pelo peinado como un casco, traje beige de los 90 (de agente inmobiliario), guantes blancos y un **aro de llaves con etiquetas escritas a mano**. Siempre limpiando o enderezando algo. |
| **Marta Ferrer** (la madre, en recuerdos) | Ama de casa perfecta. | Parece salida de un anuncio de los 90: peinado inmóvil, conjunto de punto crema, perlas, sonrisa de anuncio. Limpia lo que ya está limpio y **pone la mesa siempre para tres**. |
| **Ramón Ferrer** (el padre, en recuerdos) | **Arquitecto**: diseñó la casa de la familia. Perfeccionista extremo. | Gafas finas, camisa blanca impecable, portaminas en el bolsillo; mide las cosas con la mirada. |
| **Las Voces** | Personajes recurrentes que hablan al jugador. | Unas ayudan, otras mienten y otras cambian de bando. |

### Los 6 capítulos

| # | Título | Lugar de la mente | Tema | Revelación al cerrarlo |
|---|--------|-------------------|------|------------------------|
| 1 | **La casa que respira** | La casa minimalista de los 90 donde creció Elías, diseñada por su padre: impecable y llena de anomalías | Miedo, primeras reglas de la mente | La salida existe, pero alguien la ha cerrado desde dentro |
| 2 | **El hospital de las mil puertas** | Los recuerdos de los internamientos | Pérdida de control, desconfianza | Elías no confía en los "doctores", y Adrián lo es |
| 3 | **La ciudad sin rostros** | Una ciudad paranoica donde todos vigilan | Paranoia, vigilancia | El Inquilino conoce el pasado de Adrián |
| 4 | **El bosque de las voces** | Las alucinaciones auditivas convertidas en criaturas | Soledad, el sonido como amenaza | Una de las Voces es la del paciente anterior de Adrián |
| 5 | **El teatro de la memoria rota** | El trauma de origen, representado una y otra vez | Culpa y verdad | Las mentes de Adrián y Elías se han mezclado |
| 6 | **El umbral** | El núcleo de ambas mentes | Aceptación o negación | Finales múltiples según las decisiones |

### Posibles giros finales (por decidir; se pueden combinar)

- **A)** El Inquilino es la parte de Adrián que quedó atrapada en el caso anterior.
- **B)** Adrián es en realidad el paciente, y "Elías" es su terapeuta intentando sacarlo.
- **C)** El Inquilino es real (paranormal) y se alimenta de mentes frágiles: Elías era el cebo.
- **D)** Ambigüedad total: el juego nunca lo confirma y cada final da una interpretación.

### Nota de sensibilidad

La esquizofrenia y el trastorno obsesivo-compulsivo son condiciones reales. El juego las usa como
**lenguaje visual y emocional**, nunca como burla: los personajes sufren, tienen lógica y merecen
empatía. Las criaturas son *símbolos* de miedos, no retratos de personas enfermas.

---

## 3. Estilo visual (dirección de arte)

**La idea:** la mente de Elías es un lugar **limpio, ordenado y vacío**… y ese orden es lo que da miedo.

- **Espacios liminales:** pasillos, salas de espera, piscinas vacías, salones demasiado grandes,
  barrios sin gente.
- **Limpio pero oscuro:** sin polvo ni manchas al principio, todo alineado y simétrico; pocas luces,
  precisas y frías. Cada **luz cálida** es un refugio emocional.
- **Época:** finales de los 90 y principios de los 2000 (moqueta beige, teles de tubo, arquitectura
  minimalista de revista).
- **El desorden es mental, no físico:** geometría imposible, repetición y bucles, y cambios sutiles
  (al darte la vuelta algo ha cambiado).
- **Personas inquietantes con rasgos obsesivo-compulsivos:** demasiado correctas, quietas, simétricas,
  con gestos y rituales repetidos. Esos rituales también son mecánicas.
- **Criaturas limpias:** maniquíes, caras sin rasgos, sonrisas perfectas; sin sangre ni suciedad al
  principio.
- **Paleta:** blanco roto, beige, gris hormigón, sombras azul casi negro y **una sola luz ámbar** por
  escena. Nada de rojo en el Capítulo 1: el peligro se nota cuando la luz cálida parpadea o se apaga.

**La degradación:** el aspecto del juego se deteriora capítulo a capítulo con la salud mental de Elías:

| Cap. | Estado de la mente | Cómo se ve |
|------|--------------------|------------|
| 1 | Orden casi perfecto | Casa impecable con anomalías muy sutiles |
| 2 | Grietas en el orden | Bucles evidentes, personas duplicadas |
| 3 | Pérdida de coherencia | Geometría imposible a gran escala |
| 4 | Los límites se rompen | Interiores en el exterior (moqueta en un bosque); primera suciedad |
| 5 | Fragmentación | Pedazos de todos los capítulos, glitches, color que se desatura |
| 6 | Colapso | Todo a la vez; según el final, la mente se reconstruye o se derrumba |

---

## 4. Mecánicas básicas

### Lucidez (la "vida" de Adrián)
- Se muestra como la **esfera de su reloj** (arriba a la izquierda), con cuatro marcas que se apagan.
- **Baja** al usar la Lente, cerca de los Residentes y al recibir golpes.
- **Sube** junto a las **luces cálidas (refugios)** y con el **ritual del reloj**.
- Con poca Lucidez, la imagen se deforma (aberración de color, viñeta) y las luces parpadean; el
  revólver puede "mentir".
- **A cero**, Adrián se desploma y despierta en el último punto de control. Los enemigos que sigan en
  pie vuelven a su sitio.

### Lente de percepción
Mantener pulsado para ver lo que la mente esconde (por ejemplo, la puerta verdadera del pasillo
infinito). Gasta Lucidez y acerca la cámara.

### Ritual del reloj
Rasgo obsesivo de Adrián convertido en mecánica: **quieto**, toca el reloj **cuatro veces** para
recuperar Lucidez. Si te mueves o lo interrumpes, no cuenta. Tiene un tiempo de espera.

### Refugios
Las lámparas de luz cálida devuelven la Lucidez a quien está cerca.

### Exploración y anomalías
- **Pasillo infinito:** se repite; en cada vuelta cambia algo (luces que se apagan, cuadros torcidos,
  una puerta que no estaba). La Lente revela la salida.
- **Puertas falsas**, puertas que se cierran de golpe, una escalera que no lleva a ninguna parte.
- Objetos para examinar, que disparan frases y recuerdos.

### Combate (pesado y táctico, de survival horror)
- **Armas en la mano izquierda:** la derecha nunca suelta el reloj.
- **Manos:** un empujón débil.
- **Palo de golf** (el hierro 7 del padre): golpes con peso; pulsar otra vez durante el golpe encadena
  un revés.
- **Revólver del padre:** seis balas en el tambor, **recarga bala a bala**, pocas balas en la casa.
  Apuntar da precisión; sin apuntar, las balas se abren. En el móvil apunta solo al enemigo más cercano.
  Con poca Lucidez, a veces **falla** ("Clic. Juraría que estaba cargado").
- **Detener el tiempo** (poder del reloj): congela durante 5 segundos todo lo que hay a 10 m; lo
  congelado recibe un **50 % más de daño**. Cuesta Lucidez y el reloj tarda 14 s en volver a responder.
- **Enemigos de porcelana:** se astillan con cada golpe y se rompen al final.

### Enemigos
| Enemigo | Comportamiento | Estado |
|---------|----------------|--------|
| **Residentes / Estatuas** (salón) | Maniquíes que **solo se mueven cuando no los miras** y golpean por la espalda | ✅ En el juego |
| **Los Invitados** (jardín) | Cinco figuras en fila junto a la piscina: despacio si los miras, deprisa si no; **levantan los brazos antes de golpear**; no entran en la casa | ✅ En el juego |
| **Los Repetidos** | Copias de un hombre que repiten una acción en bucle; si interrumpes su ritual, todas te persiguen | ⏳ Diseñado |
| **La Anfitriona** (élite, cocina) | Versión pesadilla de la madre, 2,4 m, brazos el doble de largos; va a por la "suciedad" (tú) | ⏳ Diseñado |
| **El Arquitecto** (jefe del Cap. 1) | Versión pesadilla del padre, 4 m, cuerpo geométrico; **reconfigura la habitación** durante el combate | ⏳ Diseñado |

### Planeado para más adelante
- **Las Voces como sistema:** pistas en tiempo real; hay que aprender a quién creer.
- **Fragmentos de memoria:** coleccionables que cuentan el lore y desbloquean finales.
- **Herramientas de mentalista:** hipnosis, lectura en frío y sugestión sobre los habitantes de la mente.
- **Acertijos y minijuegos:** perspectiva, sonido, reconstrucción de recuerdos, hipnosis (ritmo),
  lectura en frío, cartas o tarot, juegos de mesa contra el Inquilino, cajas de música y cerraduras.
- **Mundo semiabierto:** un "barrio" de la mente por capítulo, conectado a un vestíbulo central, con
  zonas opcionales y secretos.

---

## 5. Lo que ya se puede jugar (prototipo del Capítulo 1)

0. **Prólogo, la consulta:** la consulta de Adrián de noche, con la ciudad bajo la lluvia. Elías
   duerme en el sillón de hipnosis. Puedes mirar los libros, la ventana, al paciente y la puerta.
   Cuando quieras, **detén el metrónomo** del escritorio: "Uno. Dos. Tres. Cuatro." y entras en su mente.
1. **Recibidor:** la puerta principal no se abre ("Por ahí no se sale. Por ahí se entra"). Sobre la
   consola hay una **llave** con la etiqueta «SALÓN». Junto a la puerta, el **palo de golf** del padre.
2. **Pasillo:** la puerta se cierra de golpe a tu espalda. El pasillo **se repite**; a partir de la
   segunda vuelta, la **Lente** revela la puerta real. En la tercera vuelta aparece **el Inquilino**
   enderezando un cuadro.
3. **Salón:** dobles alturas, cristalera, sofás enfrentados, una **maqueta de la casa**, la
   **escalera imposible** y las **Estatuas**. La lámpara cálida es el refugio. La **tele** enciende un
   mensaje de Elías niño: "Él ordena la casa. No le gusta que toques nada."
4. **Dormitorio de Elías** (oeste): juguetes ordenados por tamaño, dibujos del mismo hombre alto con
   traje beige y una caja de balas junto a la cama.
5. **Cocina** (este): la mesa puesta para tres, la nevera vacía con la luz encendida, un calendario de
   1999 y, **en el sitio del padre, alineado con el plato como un cubierto más: el revólver**.
6. **Jardín:** se abre con la llave del recibidor por la cristalera del salón. Seto recortado al
   milímetro, tumbonas a distancias exactas, una piscina iluminada y la misma casa vista desde fuera.
   Te esperan **cinco Invitados**: "Invitados. Para una fiesta que nunca se celebró."

Todas las frases tienen un identificador de voz (por ejemplo `C1_ADRIAN_0001`) para cuando grabes
las voces.

---

## 6. Controles

**Pantalla táctil (móvil):**
- **Mitad izquierda:** joystick (aparece donde pones el dedo); llévalo al borde para correr.
- **Mitad derecha:** arrastra para mirar. La cámara se coloca sola detrás de Adrián al caminar.
- **Botón grande:** golpear o disparar. **Arriba a la derecha:** cambiar de arma, cambiar de hombro y pausa.
- **Ojo:** Lente (mantener) · **Reloj:** ritual (mantener, quieto) · **Reloj tachado:** detener el tiempo.
- **Flechas:** saltar y agacharse · **Usar:** aparece solo cuando hay algo cerca.

**Teclado y ratón:**

| Acción | Tecla |
|--------|-------|
| Moverse / mirar | WASD / ratón |
| Correr / agacharse / saltar | Mayús / Ctrl o C / Espacio |
| Golpear o disparar / apuntar | Clic izquierdo / clic derecho |
| Recargar / cambiar de arma | R / Tab, rueda o 1-3 |
| Detener el tiempo | X |
| Lente / ritual del reloj | Q / F (mantener) |
| Usar / cambiar de hombro / pausa / ayuda | E / V / Esc / H |

**Mando:** stick izquierdo y derecho, gatillo derecho para atacar, gatillo izquierdo para apuntar,
botón superior izquierdo para la Lente, botón superior derecho para el poder, Y para el ritual, X para
usar y recargar, y la cruceta para cambiar de arma.

---

## 7. Interfaz

Minimalista y cinematográfica, inspirada en la referencia de menú que enviaste:
- Título fino y condensado (Saira Condensed), menú vertical a la izquierda, la opción activa en tono
  cálido y subrayada; textos en Inter.
- Menú: Iniciar partida, Continuar, Ajustes (sensibilidad e invertir eje), Controles, Pantalla completa.
  En el fondo, Adrián a contraluz en el salón.
- Durante el juego: la esfera de Lucidez, el arma y las balas debajo, la mira al apuntar, subtítulos
  con el nombre de quien habla, pistas arriba y rótulos de capítulo.
- Iconos de trazo fino dibujados por código.

---

## 8. Decisiones tomadas

| Tema | Decisión |
|------|----------|
| Lenguaje y motor | Rust con Bevy |
| Cámara | Tercera persona, al hombro |
| Combate | Completo: pesado y táctico, de survival horror |
| Vida | La Lucidez es la vida |
| Armas | Palo de golf, revólver del padre y poderes del reloj (el primero: detener el tiempo) |
| Escenarios | Liminales, limpios y oscuros; el desorden es mental |
| Desorden mental | Geometría imposible, repetición y bucles, cambios sutiles |
| Época | Finales de los 90 y principios de los 2000 |
| Capítulo 1 | Casa moderna minimalista de los 90 (el padre la diseñó) |
| Criaturas | Limpias e inquietantes |
| Evolución visual | El estilo se degrada con la salud mental de Elías |
| Personajes | Personas inquietantes con rasgos obsesivo-compulsivos |
| Recursos | Los aportas tú (imágenes con **Nano Banana**, referencias de internet y voces grabadas por ti) |
| Plataforma | Móvil: navegador y app de Android; también ordenador |
| Interfaz | Minimalista y cinematográfica |
| Personajes 3D | Hechos con Blender y MakeHuman en la nube, a partir de tus imágenes |
| Cámara (ajuste) | Sensibilidad más baja y recolocación automática al caminar |
| Android | APK nativo compilado en GitHub, con OpenGL ES |

---

## 9. Estado técnico

### Dónde está todo
- **Repositorio:** https://github.com/albrtoflrs/Game-dream (rama `claude/nifty-euler-tr5f8z`).
- **Versión web (cualquier móvil):** el artefacto "La casa que respira" en claude.ai:
  https://claude.ai/artifact/CkR6tbmar8Z6rn7xz6PKJi
- **App de Android (APK):** release «android-prueba» del repositorio; código QR en `docs/qr-android.png`.
  Enlace directo: https://github.com/albrtoflrs/Game-dream/releases/download/android-prueba/La-casa-que-respira.apk

### Recursos
- **Tus imágenes:** `generadas/` (estilo, Adrián, el Inquilino y entornos) y `subidas/` (referencias y
  modelos 3D que subiste).
- **Guías para crear recursos:** `docs/02` (guía), `docs/03` (encargo del Capítulo 1), `docs/05`
  (79 prompts para Nano Banana) y `docs/06` (qué buscar en internet).
- **Personajes 3D:** Adrián, el Inquilino, el Residente y Elías, generados con Blender y MakeHuman
  (`herramientas/personajes/`), con la textura proyectada desde tus imágenes y animados por código.
- **Objetos 3D:** 18 modelos (sofá, tele de tubo, maqueta de la casa, puerta de siete cerraduras,
  reloj de bolsillo, metrónomo, sillón de hipnosis…) en `assets/modelos/props/`.

### Estructura del código (`src/`)
`lib.rs` (arranque), `level.rs` (escenario), `player.rs` (movimiento), `camera.rs` (cámara y efectos),
`characters.rs` (personajes y animación), `combat.rs` (armas y poder), `residents.rs` (enemigos),
`lucidity.rs` (Lucidez), `interaction.rs` (puertas y objetos), `story.rs` (guion y subtítulos),
`prologue.rs` (la consulta), `corridor.rs` (pasillo infinito), `menu.rs`, `hud.rs`, `icons.rs`,
`touch.rs`, `input.rs`, `props.rs`, `carga.rs` (carga por partes), `escala.rs` (rendimiento en móvil)
y `capture.rs` (capturas automáticas para revisar el aspecto).

### Versión web
- Compilada a WebAssembly (`herramientas/compilar_web.sh`), unos 25 MB.
- **Carga por partes:** primero el motor y después los modelos ("Cargando la casa… X %").

### Versión Android
- `android/`: arranca el juego sin código Java (NativeActivity). GitHub Actions
  (`.github/workflows/android.yml`) compila el APK con cada cambio y lo publica en la release.
- Problemas que hemos resuelto:
  1. **Iba lenta:** dibujaba a la resolución completa del teléfono. Ahora la escena se dibuja a 480 px
     de alto y se estira (la interfaz sigue nítida), con un máximo de 60 FPS.
  2. **Se cerraba:** el controlador **Vulkan** del teléfono fallaba ("entered unreachable code" en
     `wgpu-hal/vulkan/descriptor.rs`). Ahora usa **OpenGL ES**, como la web.
- Ayudas para diagnosticar: contador de FPS, aviso en el menú si el juego se cerró por un error y
  **modo seguro** automático.
- **Pendiente de confirmar** en tu teléfono que la versión con OpenGL ES abre y va fluida.

---

## 10. Cómo fuimos construyéndolo (cronología)

1. Visión del juego, trama de 6 capítulos y cuestionario de diseño.
2. Decisiones de estilo: liminal, limpio, desorden mental, los 90, personajes obsesivos.
3. Guías y 79 prompts para que generes imágenes con Nano Banana y busques referencias.
4. Prototipo jugable del Capítulo 1: pasillo infinito, Lucidez, Lente, refugios, ritual y Residentes.
5. Versión para móvil en el navegador con controles táctiles (no tienes PC).
6. Interfaz cinematográfica según tu referencia ("INTERDIMENSIONAL").
7. Personajes 3D a partir de tus imágenes (Blender y MakeHuman), pulidos en varias rondas.
8. Los 18 modelos 3D que subiste, colocados en la casa.
9. Habitaciones nuevas: dormitorio, cocina y exterior; y la consulta de Adrián (prólogo).
10. Carga por partes para la web.
11. **Combate:** palo de golf, revólver, detener el tiempo, Estatuas e Invitados del jardín.
12. Cámara más cómoda: menos sensibilidad y recolocación automática.
13. **App de Android:** APK automático en GitHub, optimización de rendimiento y paso a OpenGL ES tras
    el error de Vulkan.

---

## 11. Siguientes pasos posibles

- Confirmar que el APK con OpenGL ES abre y va fluido (y ajustar la resolución si hace falta).
- **Sonido y voces:** efectos, música y tus grabaciones (las frases ya tienen identificador).
- **Guardado de partida** (activar "Continuar").
- Enemigos que faltan del Capítulo 1: **los Repetidos**, **la Anfitriona** y el jefe, **el Arquitecto**.
- **Acertijos y minijuegos** del Capítulo 1 (la puerta de siete cerraduras, la maqueta de la casa,
  la hipnosis…).
- Sistemas grandes: **las Voces**, los **Fragmentos de memoria** y las herramientas de mentalista.
- Animaciones de captura de movimiento (Mixamo) para sustituir las que hay hechas por código.
- Capítulos 2 a 6.

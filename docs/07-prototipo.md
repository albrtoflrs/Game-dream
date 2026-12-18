# Prototipo jugable v0.1: *La casa que respira*

Primer prototipo en Rust con **Bevy 0.20** y física **Avian 0.8**. Es una versión en "caja gris":
formas simples con **la iluminación, la cámara y las mecánicas reales**. Cuando lleguen los modelos y
texturas, se sustituyen las cajas y todo lo demás sigue funcionando.

## Jugar en el móvil

El prototipo funciona **en el navegador del teléfono** (Chrome en Android, Safari en iPhone), sin
instalar nada. Ábrelo desde el artefacto **"La casa que respira"** en claude.ai, pon el móvil en
horizontal y toca **Iniciar partida**.

**Carga por partes:** primero se descarga el motor del juego (unos 27 MB) y el menú aparece en
cuanto está listo. Los modelos 3D (personajes y objetos, unos 6 MB) llegan después, por separado;
mientras tanto la primera opción del menú dice **"Cargando la casa… X %"** y se activa sola al
terminar. Los modelos se guardan en `web/dist/datos/` como `.glb.json` (el servidor del artefacto
no sirve archivos `.glb`); ver `src/carga.rs`.

**Controles táctiles:**
- **Mitad izquierda:** joystick (aparece donde pones el dedo). Llévalo al borde para correr.
- **Mitad derecha:** arrastra para mirar.
- **Ojo:** Lente de percepción (mantener) · **Reloj:** ritual (mantener, quieto).
- **Flecha arriba / abajo:** saltar / agacharse · **Usar:** aparece solo cuando hay algo cerca.
- **II** arriba a la derecha: pausa.

Para regenerar la versión web: `herramientas/compilar_web.sh` (genera `web/dist`).

## Qué incluye

| Sistema | Estado |
|---------|--------|
| Cámara en tercera persona al hombro, con colisión contra paredes y cambio de hombro | ✅ |
| Movimiento: caminar, correr, agacharse, saltar; aceleración con peso | ✅ |
| Mando (gamepad) además de teclado y ratón | ✅ |
| Iluminación oscura y limpia: focos empotrados con sombras, luz de luna, niebla volumétrica, SSAO, bloom, TAA | ✅ |
| **Pasillo infinito** (repetición y bucles) con cambios sutiles en cada vuelta | ✅ |
| **Lucidez** con las 4 marcas del reloj, efectos visuales (aberración, viñeta, luces que parpadean) | ✅ |
| **Lente de percepción** (revela la puerta real) | ✅ |
| **Refugios**: las luces cálidas devuelven la Lucidez | ✅ |
| **Ritual del reloj** (rasgo obsesivo de Adrián): 4 toques para recuperar Lucidez | ✅ |
| **Residentes**: maniquíes que solo se mueven cuando no los miras | ✅ |
| Puertas que se abren, puerta que se cierra de golpe, puertas falsas | ✅ |
| Subtítulos con identificadores de voz (`C1_ADRIAN_0001`…) listos para tus grabaciones | ✅ |
| Colapso al llegar a 0 de Lucidez y reaparición en el punto de control | ✅ |
| Menú principal y de pausa cinematográficos (Iniciar, Ajustes, Controles, Pantalla completa) | ✅ |
| Controles táctiles y versión web para móvil | ✅ |
| Combate | ⏳ Siguiente paso |
| Modelos, animaciones, texturas, sonido | ⏳ Cuando lleguen tus recursos |

## Cómo se juega (recorrido del prototipo)

0. **Prólogo, la consulta:** Elías duerme en el sillón de hipnosis. Explora la consulta y, cuando
   quieras, **detén el metrónomo** del escritorio para entrar en su mente.
1. Despiertas en el **recibidor**. La puerta principal no se abre (hay una llave sobre la consola).
2. Entras en el **pasillo**. La puerta se cierra de golpe a tu espalda.
3. El pasillo **no termina**: se repite. Cada vuelta cambia algo (se apagan luces, se tuercen los
   cuadros, aparece una puerta que no estaba).
4. A partir de la 2.ª vuelta, usa la **Lente** (clic derecho) mirando las puertas: una de ellas es real.
5. El **salón**: los Residentes solo se mueven cuando no los miras. La lámpara cálida es tu refugio.
   Desde el salón se llega al **dormitorio de Elías** (oeste) y a la **cocina** (este); junto a la
   cristalera está la escalera que no lleva a ninguna parte.
6. Enciende la **tele**.

## Controles

| Acción | Teclado y ratón | Mando |
|--------|-----------------|-------|
| Moverse | WASD | Stick izquierdo |
| Mirar | Ratón | Stick derecho |
| Correr | Mayús | Pulsar stick izquierdo |
| Agacharse | Ctrl o C | B / Círculo |
| Saltar | Espacio | A / Cruz |
| Lente de percepción (mantener) | Clic derecho | Gatillo izquierdo |
| Ritual del reloj (mantener, quieto) | R | Y / Triángulo |
| Interactuar | E o clic izquierdo | X / Cuadrado |
| Cambiar de hombro | V | Pulsar stick derecho |
| Ayuda de controles | H o F1 | |
| Pausa · Salir | Esc · F10 | |

## Cómo ejecutarlo en tu PC

### 1. Instala Rust (una sola vez)
- **Windows:** descarga e instala `rustup-init.exe` desde **rustup.rs**. Si te lo pide, instala también
  las "Visual Studio C++ Build Tools" (el instalador te guía).
- **Linux / macOS:** en una terminal:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
  En Linux (Ubuntu) instala además:
  ```bash
  sudo apt install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
  ```

### 2. Descarga el proyecto
Con Git:
```bash
git clone -b claude/nifty-euler-tr5f8z https://github.com/albrtoflrs/Game-dream.git
```
O en GitHub: cambia a la rama `claude/nifty-euler-tr5f8z` → botón verde **Code** → **Download ZIP**.

### 3. Ejecuta
En una terminal, dentro de la carpeta del proyecto:
```bash
cargo run --release
```
La **primera vez tarda** (de 5 a 15 minutos): compila el motor. Las siguientes, segundos.

### Calidad gráfica
Si va lento, ejecuta con calidad baja (sin niebla volumétrica, SSAO ni sombras de los focos):
- **Windows (PowerShell):**
  ```powershell
  $env:GD_CALIDAD="baja"; cargo run --release
  ```
- **Linux / macOS:**
  ```bash
  GD_CALIDAD=baja cargo run --release
  ```

## Modo de capturas (para revisar el aspecto)
`GD_CAPTURA=capturas cargo run --release` coloca la cámara en 7 planos fijos, guarda una imagen de
cada uno en la carpeta `capturas/` y se cierra.

## Estructura del código

| Archivo | Qué hace |
|---------|----------|
| `src/main.rs` | Arranque, ventana, estados (inicio, jugando, pausa) |
| `src/level.rs` | Construcción del escenario y materiales |
| `src/player.rs` | Movimiento de Adrián y el ritual |
| `src/camera.rs` | Cámara al hombro y posprocesado |
| `src/corridor.rs` | Bucle del pasillo infinito y sus anomalías |
| `src/lucidity.rs` | Lucidez, Lente, refugios, parpadeo de luces, colapso |
| `src/residents.rs` | Residentes que se mueven cuando no los miras |
| `src/interaction.rs` | Puertas y objetos interactuables |
| `src/story.rs` | Subtítulos, pistas y momentos de guion |
| `src/hud.rs` | Interfaz |
| `src/input.rs` | Teclado, ratón y mando |
| `src/menu.rs` | Menú principal y de pausa |
| `src/touch.rs` | Controles táctiles |
| `src/icons.rs` | Iconos de la interfaz, dibujados por código |
| `src/capture.rs` | Modo de capturas automáticas |

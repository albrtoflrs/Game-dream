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
- **Botón grande:** golpear o disparar · **Arriba a la derecha:** cambiar de arma ·
  **Reloj tachado:** detener el tiempo.
- La cámara se coloca sola detrás de Adrián cuando caminas sin tocarla.
- **Mitad derecha:** arrastra para mirar.
- **Ojo:** Lente de percepción (mantener) · **Reloj:** ritual (mantener, quieto).
- **Flecha arriba / abajo:** saltar / agacharse · **Usar:** aparece solo cuando hay algo cerca.
- **II** arriba a la derecha: pausa.

Para regenerar la versión web: `herramientas/compilar_web.sh` (genera `web/dist`).

## Instalar en Android (APK)

Para la rama de prueba de Redmi, consulta [instalación y recuperación](08-prueba-redmi.md).

En las ramas `main` y `claude/**`, al subir cambios de código, **GitHub Actions** compila una versión nativa para Android
(`.github/workflows/android.yml`) y la deja en la release **«android-prueba»** del repositorio.

1. En el móvil, abre la página del repositorio en GitHub → **Releases** → **Android · versión de prueba**.
2. Descarga **`La-casa-que-respira.apk`** y ábrelo.
3. Si Android lo pide, permite **«instalar aplicaciones desconocidas»** para el navegador o el
   gestor de archivos. Las versiones nuevas se instalan encima de la anterior (misma firma).

Requisitos: teléfono de 64 bits (arm64) con Android 9 o superior. Se juega en horizontal y a
pantalla completa, con los mismos controles táctiles que en la web. La firma (`android/casa-prueba.keystore`,
contraseña `android`) es **de prueba y no es secreta**: para publicar en Google Play hará falta una
firma propia guardada como secreto.

Cómo se monta: `android/` es un crate que ejecuta el juego con `NativeActivity` después de la comprobación de `InicioActivity`;
`cargo ndk` compila `libcasa.so` y Gradle lo empaqueta con los modelos de `assets/`.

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
| Combate | Palo, revólver y poder del reloj |
| Recursos | 22 modelos, animación procedural y texturas. Audio pendiente |

## Cómo se juega (recorrido del prototipo)

0. **Prólogo, la consulta:** Elías duerme en el sillón de hipnosis. Explora la consulta y, cuando
   quieras, **detén el metrónomo** del escritorio para entrar en su mente.
1. Despiertas en el **recibidor**. La puerta principal no se abre (hay una llave sobre la consola).
2. Entras en el **pasillo**. La puerta se cierra de golpe a tu espalda.
3. El pasillo **no termina**: se repite. Cada vuelta cambia algo (se apagan luces, se tuercen los
   cuadros, aparece una puerta que no estaba).
4. A partir de la 2.ª vuelta, usa la **Lente** (Q, o el ojo en el móvil) mirando las puertas: una de ellas es real.
5. El **salón**: los Residentes solo se mueven cuando no los miras. La lámpara cálida es tu refugio.
   Desde el salón se llega al **dormitorio de Elías** (oeste) y a la **cocina** (este); junto a la
   cristalera está la escalera que no lleva a ninguna parte.
6. Enciende la **tele**.
7. **Combate:** el **palo de golf** está en el recibidor, junto a la puerta; el **revólver**, en la
   cocina, en el sitio del padre de la mesa; hay **cajas de balas** en la mesa del salón, junto a la
   cama de Elías y en el jardín. Con la **llave** del recibidor se abre la **cristalera del salón**:
   en el jardín esperan los cinco **Invitados**.

## Combate

- **La vida es la Lucidez.** Cada golpe que recibes la gasta; a cero te desplomas y despiertas en el
  último punto de control (los enemigos que sigan en pie vuelven a su sitio).
- **Palo de golf:** golpes con peso; pulsa otra vez durante el golpe para encadenar un revés.
- **Revólver:** seis balas en el tambor, se recarga **bala a bala**. Apuntar (clic derecho) da
  precisión; sin apuntar las balas se abren. En el móvil apunta solo al enemigo más cercano a la
  mira. Con poca Lucidez, **miente**: a veces el percutor cae en vacío.
- **Detener el tiempo** (el reloj): congela 5 s todo lo que hay a 10 m; lo congelado recibe un 50 %
  más de daño. Cuesta Lucidez y el reloj tarda 14 s en volver a responder.
- **Estatuas** (salón): solo se mueven si no las miras y golpean por la espalda.
- **Invitados** (jardín): se acercan despacio si los miras y deprisa si no; levantan los brazos antes
  de golpear (aléjate o golpéales para interrumpirlos). No entran en la casa.
- Los enemigos son de **porcelana**: se astillan con cada golpe y se rompen al final.

## Controles

| Acción | Teclado y ratón | Mando |
|--------|-----------------|-------|
| Moverse | WASD | Stick izquierdo |
| Mirar | Ratón | Stick derecho |
| Correr | Mayús | Pulsar stick izquierdo |
| Agacharse | Ctrl o C | B / Círculo |
| Saltar | Espacio | A / Cruz |
| Golpear / disparar | Clic izquierdo | Gatillo derecho |
| Apuntar (mantener) | Clic derecho | Gatillo izquierdo |
| Recargar | R | X / Cuadrado |
| Cambiar de arma | Tab, rueda o 1-3 | Cruceta izquierda/derecha |
| Detener el tiempo | X | Botón superior derecho |
| Lente de percepción (mantener) | Q | Botón superior izquierdo |
| Ritual del reloj (mantener, quieto) | F | Y / Triángulo |
| Interactuar | E | X / Cuadrado |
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

# Investigación: imágenes y modelos 3D para «La casa que respira»

Material reunido para el Capítulo 1. Todo tiene licencia libre; los detalles de cada archivo están en `CREDITOS.md`.

## Qué hay

- `imagenes/` — 31 fotos y pinturas de Wikimedia Commons, agrupadas por el prefijo del nombre:
  - `estilo-` (6): pasillos, piscina vacía, sala de espera de noche. Ambiente liminal.
  - `casa-` (7): casas modernas de los 50 a los 90 (Stahl House, Farnsworth, Getty, Barcelona, Ando) y un suburbio de casas iguales.
  - `luz-` (5): una sola luz ámbar en la oscuridad, ventanas cálidas, farolas con niebla.
  - `personajes-` (2): hombre de traje solo entre hormigón; maniquíes de traje sin cara (Residentes).
  - `criaturas-` (2): figuras del Ballet Triádico de Schlemmer (siluetas geométricas para el Arquitecto o la Anfitriona).
  - `objetos-` (6): metrónomo, reloj de bolsillo, teléfono de disco, walkie-talkie de juguete, maqueta de casa blanca, bailarina de caja de música.
  - `pintura-` (3): Edward Hopper, dominio público. Buen modelo de luz y soledad.
  - `fuentes.json`: página, autor, licencia y por qué se eligió cada imagen.
  - Ojo: `estilo-pasillo-hotel-puertas-01` tiene alfombra roja; sirve por la repetición de puertas, no por el color (el Capítulo 1 no lleva rojo).
- `modelos-3d/hechos-desde-tus-imagenes/` — 18 objetos modelados en Blender a partir de tus referencias de `generadas/tanda2`, más `vista_previa.jpg` con todos.
- `modelos-3d/khronos/` — 8 modelos libres de la colección de ejemplos de Khronos (sillón, sofá de terciopelo, puf, 2 lámparas, jarrones con flores, radio, cámara antigua), más `vista_previa.jpg`.

## Los 18 modelos propios

| Archivo | De qué referencia sale | Notas |
|---|---|---|
| sofa_salon | E04 salón | piel beige |
| mesa_centro_cristal | E04 | cristal y 3 jarrones de bronce |
| tele_crt_mueble | E04 | pantalla emisiva tenue |
| lampara_pie | E01 / E04 | pantalla con luz cálida (emisiva) |
| tumbona_piscina | E05 | blanca |
| sillon_hipnosis | E01 consulta | piel negra, reclinable |
| escritorio_cristal | E01 | lápices alineados, flexo de latón |
| metronomo | E01 | el nodo `pendulo` gira sobre su eje: se puede animar |
| puerta_siete_cerraduras | E11-03 | el nodo `hoja` gira sobre la bisagra: se puede abrir |
| casa_exterior | E02 | escala real (unos 18 × 8 m), ventanas cálidas |
| maqueta_casa | E08 | la misma casa a 1:60, toda blanca |
| isla_cocina | E06 | 3 platos, vasos y cubiertos puestos |
| cama_nino | E07 | walkie amarillo en la almohada |
| reloj_bolsillo | reloj del ritual | plata, tapa abierta |
| farola | E10 | luz de sodio |
| escalera_flotante | E09 | peldaños volados en un muro |
| retrato_familiar | E11-01 | el material `foto_retrato` se puede cambiar por una textura |
| llave_etiqueta | E11-02 | latón con etiqueta de papel |

Están en metros, con el origen en el suelo, en GLB (glTF binario), sin texturas (solo colores), y pesan entre 9 y 140 KB cada uno. Para cambiarlos o hacer más, edita y ejecuta:

```
python herramientas/props/construir_props.py <carpeta_salida> [nombres...]
python herramientas/props/vista_previa_props.py <carpeta_glb> <hoja.jpg>
```

(Necesita Blender 4.2 o más nuevo, o el módulo `bpy` de Python.)

## Cómo usarlos en Bevy

1. Copia el `.glb` que vayas a usar a `assets/modelos/` (esta carpeta es solo de investigación).
2. Cárgalo igual que los personajes en `src/characters.rs`: se incrustan con `include_bytes!` y se piden con una ruta `embedded://modelos/...`.
3. Los modelos de Khronos llevan texturas JPEG (y dos, `GlassVaseFlowers` y `LightsPunctualLamp`, también PNG). Bevy solo las lee si el `Cargo.toml` tiene las features `"jpeg"` y `"png"`. Los 18 propios no necesitan ninguna.
4. Algunos de Khronos usan extensiones de material (brillo de tela, anisotropía) que Bevy ignora: se ven bien, pero algo más planos que en la vista previa.

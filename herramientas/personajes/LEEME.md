# Personajes

Los personajes se generan con Blender (sin ventana) a partir del cuerpo base de MakeHuman (CC0):

```bash
herramientas/personajes/descargar_makehuman.sh /tmp/makehuman
blender -b --factory-startup --python herramientas/personajes/construir_personajes.py -- /tmp/makehuman assets/modelos
```

Resultado en `assets/modelos/`: `adrian.glb`, `inquilino.glb`, `residente.glb` (unos 500 KB cada uno).
Para ver un personaje: `vista_previa.py` (renderiza frente, tres cuartos y espalda).

Adrián y el Inquilino llevan una textura pintada proyectando las imágenes de `generadas/tanda1`
(hoja de expresiones para la cara, hoja de vistas para el traje). Las medidas de alineación están
en `REFS`, dentro del script.

Los modelos se incrustan en el juego (`src/characters.rs`) y se animan por código.

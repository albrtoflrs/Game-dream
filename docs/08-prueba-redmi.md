# La casa que respira · Prueba en Redmi Note 11S

## Qué instalar

En [Actions](https://github.com/albrtoflrs/Game-dream/actions/workflows/android.yml), elegir la ejecución correcta de la rama `codex/android-redmi-note-11s`. Con la sesión de GitHub iniciada, descargar **La-casa-que-respira-apk** desde **Artifacts**, extraer el ZIP y abrir el APK. La aplicación conserva la firma de prueba y el identificador `io.github.gamedream.casa`. Instalar como actualización. No hace falta borrar datos. La sección Releases seguirá mostrando la versión anterior mientras se pruebe esta rama.

1. Abrir el juego y esperar a que aparezca **Iniciar partida**. Si se cierra, volver a abrirlo desde el icono.
2. Si aparece **Recuperación**, tocar **Copiar informe**. El texto incluye modelo, versión de Android, compilación, motor y el error disponible. Se guarda localmente. Si el sistema mató el proceso puede faltar la causa concreta.
3. Probar **Vulkan** en modo seguro. Si se vuelve a cerrar, repetir con **OpenGL ES**. Guardar ambos informes. El modo elegido se conserva hasta cambiar de versión.
4. Si abre, iniciar la partida, detener el metrónomo, entrar en el pasillo, dar tres vueltas, usar la Lente y llegar a la piscina. Probar también pausa, bloqueo de pantalla y retorno a la partida. Anotar FPS en el mismo punto del pasillo y del jardín tras cinco minutos.

## Diagnóstico y compilación

La versión 0.1.5 forzaba OpenGL ES. El registro anterior de Vulkan en el historial de Git coincide con [wgpu #10263](https://github.com/gfx-rs/wgpu/issues/10263). No se dispone del registro del cierre de 0.1.5 en el teléfono. La compilación 0.1.6 prueba Vulkan con la corrección del asignador y conserva OpenGL ES para recuperación. InicioActivity puede mostrar el informe aunque falle la inicialización de Bevy. Una interrupción voluntaria durante los primeros segundos también puede activar la recuperación.

Bevy 0.20.1 usa wgpu-hal 30.0.2. El script de Android comprueba las sumas de los paquetes y sustituye únicamente `src/vulkan/descriptor.rs` en una copia temporal por el archivo de 31.0.1, que incluye [wgpu #10264](https://github.com/gfx-rs/wgpu/pull/10264). La sustitución no afecta a la web ni al escritorio. Retirarla al actualizar el motor a una versión que ya incorpore la corrección.

Desde la raíz, con Rust estable, destino aarch64-linux-android, Python 3.12, cargo-ndk, Android SDK 34, NDK, Java 17 y Gradle 8.9, ejecutar

```sh
python3 herramientas/android/preparar_vulkan.py
cargo ndk -t arm64-v8a -P 28 -o android/app/src/main/jniLibs \
  build --locked --config target/vulkan.toml --profile android -p casa-android
gradle -p android assembleRelease
```

## Revisión para Claude Code

Base de la revisión en `claude/nifty-euler-tr5f8z`, commit `3eec2a1`. La primera confirmación de cambios, `ef3257f`, aísla el arranque. Los cambios de escenario y rendimiento vienen después. Integrar desde la rama de desarrollo para no perder el prólogo, el combate ni la versión Android.

- Los 22 GLB de ejecución ocupan 4 720 764 bytes. Los JPG de Adrián y del Inquilino están incorporados a sus GLB. Rust incluye las tres fuentes. Se excluyen las copias sueltas del empaquetado de Android y se conservan las licencias.
- Los cuatro mapas de acabado ocupan 611 664 bytes de píxeles con sus niveles de detalle. Se generan una vez y se omiten en modo seguro. La moqueta se repite seis veces en cada ciclo del pasillo. Revisar que las juntas y el brillo se mantengan estables al moverse.
- Las 54 puertas ordinarias del pasillo comparten mallas de panel, dos tamaños de marco y pomo. Los focos comparten el disco. Los colisionadores y las bisagras siguen siendo independientes.
- Se evitan copias de los mapas de huesos, filtros de visibilidad por rayo y escrituras de intensidad si la luz sigue igual. No se ha medido una ganancia de FPS en hardware Redmi.
- Siguiente medición recomendada en Android: comparar tiempo de fotograma y memoria en la consulta y el jardín. Revisar después la activación de personajes y luces fuera de la zona jugable. Conservar los cambios de postura y las anomalías del pasillo al cambiar de zona.

## Capturas de control

Ejecutadas en Linux con renderizado por software y calidad baja, con la escena a 480 píxeles de alto. Los FPS de estas imágenes no son una medición del teléfono. Las cuatro pruebas de `cargo test --lib` pasaron. En una prueba con solo 10 fotogramas de espera la primera captura salió negra. Se repitió con 30 para dar tiempo a la carga.

![Tarima de roble en el recibidor](capturas/01-recibidor.png)

![Agua de la piscina y baldosas vistas desde el salón](capturas/07-piscina.png)

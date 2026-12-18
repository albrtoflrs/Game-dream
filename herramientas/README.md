# Herramientas

- `generar_prompts_nanobanana.py`: genera `docs/05-prompts-nanobanana.md` a partir de `docs/03-encargo-recursos-cap1.md`.
  ```bash
  python3 herramientas/generar_prompts_nanobanana.py docs/03-encargo-recursos-cap1.md > /tmp/cuerpo.md
  cat herramientas/cabecera_prompts_nanobanana.md /tmp/cuerpo.md > docs/05-prompts-nanobanana.md
  ```

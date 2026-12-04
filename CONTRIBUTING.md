# Contribuir a ATLAS

## Flujo de trabajo

1. Trabaja sobre `main` con commits descriptivos (`MK-XXX: descripción`).
2. Antes de cada commit, ejecuta:

   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   cargo test
   ```

3. No introduzcas dependencias sin justificar su necesidad.
4. No cambies la arquitectura sin documentarlo en `docs/decisions/`.
5. No declares un hito completo sin cumplir sus criterios de aceptación.

## Convenciones

- Código en inglés (variables, funciones, tipos).
- Comentarios y documentación en español (idioma del proyecto).
- Mensajes de commit en inglés, con prefijo `MK-XXX:`.
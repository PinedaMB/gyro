# Reglas del proyecto

## Sin comentarios
- No agregues ningún tipo de comentario (`//`, `///`, `//!`, `/* ... */`, `<!-- ... -->`, `#`, etc.) al crear o modificar código, marcado, estilos, scripts o archivos de configuración en este proyecto.
- Expresa la intención mediante nombres claros y estructura limpia en lugar de comentarios explicativos o de documentación.
- Excepción estricta: conserva o usa únicamente directivas ejecutables o de compilador que no son comentarios explicativos cuando sean técnicamente necesarias (por ejemplo, shebangs `#!/usr/bin/env bash` en la línea 1 de scripts, atributos `#![...]` / `#[...]` en Rust, o pragmas `<!-- svelte-ignore ... -->` requeridos para mantener `svelte-check` sin advertencias).

# Pestañas propias de cada grupo — 2026-11-27

La barra de cada lado consulta las vistas de su grupo, en lugar del catálogo
global de documentos. Dividir a la derecha abre en el grupo nuevo solamente
el archivo actual; los demás conservan su grupo. Ctrl+Tab, su variante inversa
y última pestaña recorren el grupo activo.

Se puede arrastrar el cuerpo de una pestaña al otro panel, sobre su barra o
su contenido. Una línea de acento marca el destino. El movimiento comienza
después de cinco píxeles escalados por DPI; soltar fuera de un destino válido,
Escape, perder la captura, cambiar de documento, revisión o geometría cancela
el gesto. La × conserva su comportamiento independiente.

El traslado conserva el ViewId, cursor, selección y desplazamiento. El
documento, sus bytes y Deshacer siguen teniendo un solo propietario. Si el
destino ya contiene ese documento, conserva la vista trasladada sin añadir
otra pestaña. Un grupo vacío se reúne con el restante. Reunir grupos conserva
también los archivos exclusivos del derecho; cerrar una vista compartida no
descarta el documento usado en el otro grupo.

La recuperación usa el formato existente CIDEPAN1. Conserva la distribución
y remapea las identidades como antes. Los documentos de sesiones antiguas que
carezcan de una vista obtienen una pestaña en el grupo izquierdo sin cambiar
la selección existente. Las comparaciones de Código conservan su pestaña del
documento comparado y la × para cerrar la comparación.

## Validación Windows

Toolchain Rust 1.88.0 y dependencias existentes, sin descargas, con los entornos
de `scripts/check-local.py`, caché `target/embedded-git-next` y dos jobs.
Comprobaciones dirigidas: `jc-app` pruebas `panes`, `recovery`, `workbench`,
`selection_undo`, `open_diff` y pruebas unitarias de `panes`; `jc-gui` pruebas
`tab_bar::tests` y `git_code`; Clippy de jc-app/jc-gui/jc-tui con all-targets.

La primera regresión de selección detectó que una prueba esperaba un panel
derecho vacío después de cerrar la vista izquierda. Se actualizó para comprobar
que la vista superviviente mantiene su identidad al reunir los grupos y que
Deshacer no hereda la selección de la vista eliminada; volvió a pasar.

`python scripts/smoke-native-gui.py --exe
target/embedded-git-next/debug/cide-gui.exe --section shell` aprobó 18 checks,
incluido el arrastre nativo de ida y vuelta, captura/liberación del ratón y
cierre de vistas compartidas. Fixture y metadata Git sin cambios, cero errores
de pintura. Evidencia: `work/native-gui-smoke/20261127T210551Z-34d5a7c6a9e8`.

Computer Use revisó directamente una GUI con `origen.rs`, `calculos.p` y
`destino.ts`, fixtures propios en `work/split-tabs-desktop`. Con recuperación
personal deshabilitada, se comprobó dividir (tres pestañas a la izquierda y
solo la actual a la derecha), arrastrar en ambos sentidos, cerrar solo una
vista compartida y mover la última pestaña reuniendo los tres archivos en un
solo grupo. Cierre normal con Alt+F4, salida 0. No se editaron los fixtures.

Entrega optimizada GUI/TUI: `target/split-tabs-next/release`, construida offline
por `scripts/build-cide-local.py` reutilizando `target/build-cache`. Sin MSI,
publicación, GitHub Actions ni comprobación Linux en este bloque.

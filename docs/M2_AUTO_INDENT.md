# Autoindentar — 2026-11-27

Editar → Autoindentar, Ctrl+Mayús+I y la paleta ejecutan el mismo comando
EditAutoIndent en GUI y TUI. Con selección se modifican solo las líneas
seleccionadas (el límite en el comienzo de la siguiente línea la excluye).
Sin selección se procesa todo el documento. La estructura se calcula desde
el comienzo incluso cuando solo se aplica a una selección.

El motor independiente jc-languages::indentation prepara exclusivamente cambios
de espacios/tabuladores iniciales. jc-app publica el plan mediante una sola
transacción por revisión y el historial de selección existente. Conserva
codificación, BOM, EOL, texto, documento compartido y un solo Deshacer/Rehacer.
Un documento ya indentado no crea otra revisión. No guarda automáticamente,
ejecuta programas, instala formateadores ni necesita servidores LSP.

## Perfiles

| Perfiles | Política |
| --- | --- |
| ABL | Bloques con dos puntos, END, declaraciones continuadas, IF/THEN; las inclusiones no son bloques de llaves. |
| C#, Java, Rust, JavaScript/JSX, TypeScript/TSX, PHP | Delimitadores de bloques y continuaciones; control sencillo sin llaves. Usa el léxico existente para cadenas, comentarios, regex y literales multilínea. |
| JSON, JSONC, CSS, PowerShell, TOML | Delimitadores con protección de comentarios y cadenas. |
| HTML, XML | Etiquetas, autocierre y elementos vacíos HTML; protege comentarios, CDATA y contenido literal de pre/textarea/script/style. |
| SQL | BEGIN/END, CASE y continuación de cláusulas; protege cadenas, comentarios y cuerpos entre dólares. |
| Shell | if/then/else/fi, bucles do/done, case/esac y delimitadores; conserva heredocs. |
| Python | Normaliza la jerarquía existente a cuatro espacios por nivel; conserva las cadenas multilínea. No infiere bloques que carezcan de sangría. |
| YAML | Conserva los niveles que determinan la estructura y el contenido de escalares literales. Normaliza tabuladores de sangría fuera de esos valores. |
| Markdown | Conserva sangrías de bloques y código literal. |
| Texto | Normaliza tabuladores iniciales a sus columnas, con ancho cuatro. |

La sangría estructural es de cuatro espacios, como el Tab actual de CIDE.
Es autoindentación, no reformateo completo de sintaxis: no divide líneas,
reordena tokens, corrige sintaxis ni resuelve toda construcción ambigua de
lenguajes embebidos. Los 20 perfiles tienen una política explícita y se prueban.

Límites de admisión: documento residente hasta 8 MiB, 100 000 líneas y
128 niveles. El rechazo ocurre antes de publicar cambios y se informa en
español. Los documentos paginados requieren su propia transacción de formato.
Los menús y atajos respetan foco, campos superpuestos y selección rectangular.

## Validación local Windows

Rust 1.88.0, entorno de scripts/check-local.py, dos jobs, caché existente
target/embedded-git-next, offline. Ocho pruebas nuevas: cuatro del motor
recorriendo los 20 perfiles, literales, selección y presupuestos; tres de
Workbench con UTF-8/BOM, Windows-1252, Latin-1, IBM850, CRLF, selección orientada,
documento compartido, idempotencia y Deshacer; una de eventos TUI para atajo,
comando y campos superpuestos. Además pasaron 29 regresiones dirigidas de
interaction, line_commands y selection_undo.

Clippy all-targets de jc-languages/jc-app/jc-gui/jc-tui y formato aprobados.
Compilación GUI/TUI debug offline. El recorrido nativo propio de la GUI aprobó
14 checks, incluido el nuevo de Ctrl+Mayús+I, menú nativo y Deshacer exacto.
Fixture y metadata Git intactos, sin errores de pintura. Evidencia inicial:
work/native-gui-smoke/20261127T212803Z-336fd55f5b43.

La prueba inicial detectó que el lexer entrega fragmentos de literales:
se agrupan antes de proteger los renglones interiores. Se corrigió y el corpus
de raw strings, templates, heredocs y otros literales pasó. La primera revisión
Clippy pidió mover el módulo de pruebas al final; quedó en su propio archivo.
No se declara una suite completa, validación Linux, MSI ni publicación.

Revisión final del binario recompilado: 14 checks nativos aprobados en
work/native-gui-smoke/20261127T212955Z-452b8ff76f41. Computer Use comprobó en el
escritorio Ctrl+Mayús+I con Rust, la entrada Autoindentar del menú Editar con ABL
y un solo Ctrl+Z para recuperar cada archivo. Se usaron fixtures propios de
work/auto-indent-desktop con recuperación personal deshabilitada. Alt+F4 normal,
salida 0; archivos en disco conservados.

Entrega local debug: target/auto-indent-next/debug, con GUI, TUI y el runtime
OmniCore existente (391 archivos verificados). Manifiesto por SHA-256. La GUI
revisada en el escritorio fue ese mismo ejecutable exportado.

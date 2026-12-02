# CIDE 0.1.15 — autoindentado y pestañas independientes

[Descargar el MSI para Windows x64](https://github.com/juancgomezm-s/CIDE/releases/download/v0.1.15/CIDE-0.1.15-windows-x64.msi).
Incluye GUI, TUI, CLI y el runtime autónomo existente de OmniCore.

Fuente de compilación: `c87a4b42b459c42e6213f3bfa4a9ee0b440c3d0c`.
La GUI y la TUI reciben la versión 0.1.15 mediante CIDE_RELEASE_VERSION.

## Cambios incluidos

- **Editar → Autoindentar**, Ctrl+Mayús+I y paleta en GUI/TUI. Actúa sobre la
  selección o todo el documento con una transacción y un solo Deshacer.
  Los 20 perfiles tienen una política explícita. Conserva codificación, BOM,
  finales de línea, cadenas y otros literales. Python y YAML conservan su
  jerarquía existente. Admite documentos residentes hasta 8 MiB, 100 000 líneas
  y 128 niveles; no es un formateador completo de sintaxis.
- **Pestañas independientes por grupo**. Dividir abre en el grupo nuevo solo
  el archivo actual. Arrastra una pestaña al otro panel para moverla; conserva
  cursor, selección, desplazamiento, cambios y Deshacer. Un grupo vacío se
  reúne con el restante y cerrar una vista compartida conserva la del otro
  lado. La recuperación conserva la distribución de los grupos.
- Se mantienen los cambios de [0.1.14](RELEASE_014.md): minimapa, temas,
  fuentes, Esquema, relaciones e integración de OmniCore.

Detalles: [Autoindentar](M2_AUTO_INDENT.md) y
[pestañas por grupo](M2_GROUP_LOCAL_TABS.md).

## Verificación local del MSI

Windows x64, Rust 1.88 fijado, dependencias offline y caché existente.
Compilación optimizada del workspace aprobada. WiX/ICE aprobados con la
advertencia ICE60 de idioma ya presente en 0.1.14; no se omitieron reglas.
ProductVersion 0.1.15, fabricante Juan Carlos Gómez Montiel, UpgradeCode
conservado y ProductCode nuevo. No se habilita actualización entre versiones
MSI idénticas.

Los **1,057 archivos** de la extracción administrativa coincidieron por
bytes y SHA-256 con el paquete verificado. Los seis ejecutables conservaron
sus iconos de siete tamaños. En los ejecutables extraídos pasaron:

- 13 comprobaciones de sintaxis GUI.
- 18 comprobaciones del shell GUI, incluido arrastrar pestañas en ambos sentidos.
- 14 comprobaciones de edición GUI, incluido Autoindentar desde teclado y menú con Deshacer.
- 16 comprobaciones de selectores y preferencias GUI.
- 7 comprobaciones del explorador TUI mediante ConPTY propio.
- Tres comprobaciones adicionales del menú real de la TUI: dos niveles ABL,
  un solo Deshacer y ausencia de guardado implícito.

Los fixtures y metadatos Git permanecieron intactos. Estas pruebas nativas
ocultas se distinguen de las revisiones de escritorio anteriores de los mismos
cambios, registradas en los documentos de cada función. No se repitieron Linux,
la suite Rust global ni consultas reales a OmniCore. No se ejecutaron GitHub
Actions. Se preservaron los dos avisos GNU ausentes del inventario previo;
no hay dependencias nuevas en esta entrega.

La prueba de instalación real con administrador sigue pendiente del aviso de
Windows; no se contabiliza como aprobada en esta revisión del documento.

## Archivo

- MSI: `work/packages/cide-015/CIDE-0.1.15-windows-x64.msi`.
- Tamaño: **66,898,888 bytes**.
- SHA-256: `24d322bb75ee5536124cc46da9d2b6c1a1a292af7bab9a49dcb1ff75e8bda2d6`.
- Requiere administrador. Se distribuye **sin firma Authenticode**.
- Evidencias locales: `work/packages/cide-015/resultado.json`, registros de
  construcción y validación, y `extracted-tui-autoindent-final/report.json`.

Se conservó el primer fallo de acceso al servicio Windows Installer en el
entorno restringido; la repetición con acceso al servicio pasó. El verificador
TUI se corrigió para observar también el texto desplazado del menú, puesto
que el resaltado mantiene su fila durante el desplazamiento. La prueba final
comprobó la sangría visible del código y su restauración, sin cambios al producto
para hacer pasar el verificador.

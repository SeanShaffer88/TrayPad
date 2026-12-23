<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

![Ventana de TrayPad 1.5.0 con editor negro, franjas rojas y botones de pestaña](../traypad-1.5.0-screenshot.png)

**Un bloc de notas en el área de notificación de Windows 11 x64.**

Editor negro AMOLED, franjas de acento personalizables y pestañas sin etiquetas. TrayPad funciona localmente, sin telemetría ni necesidad de conexión a Internet.

> Guía rápida traducida automáticamente, pendiente de revisión. Las traducciones de documentación no implican una interfaz localizada. El manual detallado en inglés sigue siendo la referencia.

## Descargar e instalar

Usa la última versión estable. Esta guía describe TrayPad 1.5.0.

[Última estable](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Setup de Windows](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [ZIP independiente](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [Sumas SHA-256](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

Descarga solo desde la publicación oficial de GitHub y verifica el SHA-256 en el archivo publicado. Setup tiene una carga firmada por AppWrap, no por Windows Authenticode. No omitas automáticamente avisos de Windows; si no puedes comprobar el origen o el archivo, detente. Un hash coincidente comprueba la integridad, no autentica al editor.

Setup instala para tu usuario. El inicio de sesión es opcional y está desactivado por defecto; al activarlo, TrayPad comienza en la bandeja con el editor oculto. También puedes extraer el ZIP y ejecutar `TrayPad.exe` sin instalar. Ambos guardan los datos en `%APPDATA%\TrayPad\`; el ZIP no mantiene un perfil independiente junto al ejecutable.

## Uso rápido

- Pulsa el icono de notificación para mostrar u ocultar; clic derecho para Always On Top o Exit TrayPad.
- La ventana se ancla abajo a la derecha del área útil. Arrastra la franja superior para ajustar altura, y la izquierda para anchura. Doble clic en la superior para enrollar/restaurar; clic derecho para elegir color. Apply guarda, Cancel restaura.
- Pulsa + para una pestaña nueva; doble clic para texto/Markdown editable. El punto blanco distingue Markdown. No es un renderizador Markdown completo. Cierra con clic central; la flecha junto a + recupera las últimas tres pestañas, incluso tras reiniciar.
- X o Esc guardan y ocultan; si no está disponible el icono, la ventana se minimiza. Exit TrayPad cierra normalmente. El texto se guarda al escribir.

**Atajos**

- Seleccionar todo / tamaño / restablecer: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- Añadir / cambiar pestañas / recuperar: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- Enrollar / color / tamaño (Alt izquierdo): `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## Actualización y notas seguras

Una actualización compatible verificada muestra solo el progreso, recuerda las opciones de acceso directo/inicio y guarda antes de cerrar normalmente la aplicación. La reinicia en el estado visible u oculto anterior si estaba en ejecución; si estaba cerrada, no la inicia. Las instalaciones incompatibles requieren revisión. Si hay un error previo a la escritura, Setup puede reabrir la versión anterior verificada; no fuerces el cierre ni supongas que se actualizó.

Desinstalar desde Aplicaciones instaladas conserva las notas y preferencias, incluso pestañas cerradas. Haz copia de `%APPDATA%\TrayPad\` antes de volver a una versión anterior: los ejecutables viejos no leen el inventario v3. Si una nota está bloqueada o no se puede leer, TrayPad no la reemplaza. Si falla el guardado, copia tus cambios o desbloquea el archivo y pulsa Esc para reintentar.

Las pruebas nativas de 1.5.0 verificaron escenarios visibles/ocultos/cerrados, retención de notas sintéticas y accesos directos. No se observaron ventanas de terminal en los casos cualificados; esto no garantiza todas las configuraciones de Windows. Los monitores físicos con distinto DPI requieren pruebas separadas.

[Manual completo (inglés)](../../README.md) · [Instalación y actualización](../../README.md#install-or-run-without-setup) · [Datos locales](../../README.md#local-data) · [Registro de cambios](../../CHANGELOG.md) · [Licencia MIT](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->

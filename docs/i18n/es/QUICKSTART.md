<!-- Translation of docs/QUICKSTART.md, version a413ebbe21b1. The English page prevails. -->
# Inicio rápido

En unos diez minutos puedes pasar de la descarga a tu primer grupo. No necesitas saber programar.

## Requisitos

- **Windows 11 de 64 bits** con un procesador Intel o AMD. No se ha probado en Windows 10 ni en ARM.
- No necesitas permisos de administrador, paquetes de Visual C++ ni una cuenta.

TabSpace es una **versión alfa probada en un solo equipo**. Guarda tu trabajo antes de probarla por primera vez y lee los [problemas conocidos](KNOWN-ISSUES.md).

## 1. Descargar

<!-- before the release -->
> **Todavía no se ha publicado.** La primera versión estará en la página indicada a continuación. Hasta entonces solo puedes [compilar TabSpace desde el código fuente](README.md#cómo-obtenerlo).
<!-- end -->

1. Abre la [página de versiones](https://github.com/V1rg1lee/TabSpace/releases). Es el único sitio donde el proyecto publica sus archivos. Descarga `SHA256SUMS.txt` y uno de estos dos archivos. Ambos contienen los mismos programas.
   - `TabSpace-<version>-win-x64-setup.exe` es el **instalador**, recomendado para la mayoría de los usuarios.
   - `TabSpace-<version>-win-x64-portable.zip` es la edición **portátil**, que no instala nada. [¿Cuál elijo?](INSTALL.md)
2. **Comprueba el archivo.** Haz clic con el botón derecho en un espacio vacío de la carpeta de descarga, elige **Abrir en Terminal** y ejecuta el siguiente comando.

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   El resultado debe coincidir con el valor que figura en `SHA256SUMS.txt`, sin distinguir entre mayúsculas y minúsculas. Si no coincide, elimina el archivo.
3. Solo para la edición portátil, haz clic con el botón derecho en el archivo comprimido y elige **Extraer todo…**. Usa una carpeta propia como `Documents\TabSpace`. Evita `Program Files` porque TabSpace guarda la configuración junto al programa.

## 2. Iniciar

- **Instalador.** Haz doble clic en él y sigue las instrucciones. Si tienes dudas, deja la opción **Estándar**. Puedes cambiarlo todo más adelante.
- **Edición portátil.** Haz doble clic en `tabspace.exe` en la carpeta que has extraído.

Aparecerá un icono junto al reloj. Si está oculto detrás de la flecha `^`, arrástralo fuera para que quede a la vista.

**Windows puede avisarte de que el editor es desconocido** porque el programa no está firmado. Si la comprobación anterior fue correcta, elige **Más información** y después **Ejecutar de todas formas**. Si el Control inteligente de aplicaciones o una directiva de tu empresa bloquea el inicio sin darte esa opción, no podrás ejecutar TabSpace en ese equipo. No desactives ninguna protección de Windows.

## 3. Aprende a salir

| Objetivo | Cómo hacerlo |
|---|---|
| Restaurar todas las ventanas y salir | **`Ctrl+Alt+Shift+Q`** o icono > **Restaurar todo y salir** |
| Hacer lo mismo si nada responde | Menú Inicio > **Restaurar mis ventanas (TabSpace)** o `restore-windows.cmd` junto a `tabspace.exe` |

En ambos casos, tus aplicaciones siguen abiertas. Consulta [Recuperación](RECOVERY.md).

## 4. Crear un grupo

1. Abre dos o tres ventanas, por ejemplo, un navegador, una carpeta y un documento de texto.
2. Pulsa **`Ctrl+Alt+G`**. Selecciona las ventanas con las flechas y Space. Luego pulsa Enter.
3. Aparecerá una barra encima de las ventanas con una pestaña para cada una. Haz clic en una pestaña o cambia de una a otra con `Ctrl+Alt+→` y `Ctrl+Alt+←`.

Arrastra la barra de pestañas del grupo. Verás que todas sus ventanas se mueven juntas. Prueba lo siguiente.

| Objetivo | Cómo hacerlo |
|---|---|
| Añadir una ventana | Arrástrala por la barra de título y suéltala en la barra de pestañas. |
| Separar una ventana | Arrastra su pestaña fuera de la barra. |
| Ver dos ventanas a la vez | Arrastra una pestaña sobre su ventana, cerca de un borde. Cuando la zona se ponga azul, suéltala para abrir la [vista dividida](../../LAYOUTS.md). |
| Ver más opciones | Haz clic con el botón derecho en una pestaña. |

![Al soltar un terminal en la barra de un grupo, una tarjeta muestra dónde se colocará.](../../images/real-tabs.png)

## 5. Verlo todo

Pulsa **`Ctrl+Alt+M`** para abrir Mission Control. Arriba verás tus Espacios y debajo sus grupos y ventanas. Haz clic en una ventana para ir a ella, arrástrala a otro Espacio o escribe para buscar. Pulsa `Escape` para cerrar.

| Teclas | Función |
|---|---|
| `Ctrl+Alt+P` | Paleta de comandos. Escribe lo que quieres hacer. |
| `Ctrl+Alt+S` | Selector de ventanas. Muestra primero los grupos y ventanas que usaste más recientemente. |

Puedes cambiar cualquier atajo en el menú del icono > **Atajos de teclado…** y el idioma en el menú del icono > **Idioma…**.

## Funciones desactivadas de forma predeterminada

En el menú del icono puedes activar `Alt+Tab` por grupos, un botón por grupo en la barra de tareas, esquinas, bordes y gestos, reglas automáticas, Espacios propios en cada pantalla, un Espacio propio para pantalla completa y el inicio con Windows. [Funciones y limitaciones](KNOWN-ISSUES.md#funciones-desactivadas-de-forma-predeterminada)

## Desinstalar

- **Edición instalada.** En Windows, ve a **Configuración > Aplicaciones > Aplicaciones instaladas > TabSpace > Desinstalar**. Se te preguntará si quieres eliminar también la configuración.
- **Edición portátil.** Si activaste **Iniciar con Windows**, desactívalo en el menú. Sal con `Ctrl+Alt+Shift+Q` y elimina la carpeta. La configuración y los perfiles de trabajo están dentro, en `state`. Guarda una copia si crees que volverás a usar TabSpace.

[Más información](INSTALL.md#desinstalar)

## Si algo sale mal

Si no ves alguna ventana, consulta [Recuperación](RECOVERY.md). Después, [comunica el problema](https://github.com/V1rg1lee/TabSpace/issues/new/choose) indicando lo último que hiciste, la versión que figura en el nombre del archivo y lo que observaste. No incluyas capturas personales ni títulos de documentos.

Continúa con la [guía del usuario](USER_GUIDE.md).

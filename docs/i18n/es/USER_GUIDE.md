<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Guía del usuario

Todo lo que puedes hacer con el ratón, el teclado y la configuración. Para empezar, consulta [Inicio rápido](QUICKSTART.md). Si algo sale mal, ve a [Recuperación](RECOVERY.md).

**¿Es tu primera vez?** TabSpace ofrece un recorrido en su primer inicio. Para repetirlo: icono junto al reloj > **Configuración** > **General** > **Hacer el recorrido**.

## Pestañas y grupos

| Acción | Efecto |
|---|---|
| **`Ctrl+Alt+P`** | Abre la [paleta de comandos](#comandos-y-atajos-de-teclado). Escribe lo que quieres hacer o adónde quieres ir. |
| `Ctrl+Alt+G` | Elegir las ventanas que quieres agrupar (flechas, Space, Enter, Escape)  |
| `Ctrl+A` | Selecciona todas las ventanas de la lista que se puedan agrupar, incluidas las que no están a la vista. Haz clic o pulsa Space para desmarcar una. |
| Haz doble clic en una zona vacía de la barra de pestañas | Maximiza el grupo o restaura su tamaño anterior |
| Dejar el puntero sobre el botón de maximizar de la barra | Elegir un lugar para todo el grupo entre los diseños de Windows 11 o los de TabSpace. Si antes mantienes pulsada `Shift`, aparecen los otros |
| Clic en una pestaña, `Ctrl+Alt+→` / `Ctrl+Alt+←` | Cambiar de pestaña |
| Arrastrar una pestaña, `Ctrl+Alt+Shift+→` / `←` | Moverla dentro de la barra |
| Soltar una pestaña en **otra barra** | Moverla a ese grupo |
| Soltar una pestaña en la **barra de título de una ventana independiente** | Crear un grupo con esa ventana |
| Mantener una pestaña sobre su ventana, cerca de un borde | Ver varias pestañas a la vez en la [vista dividida](../../LAYOUTS.md) |
| Soltar una pestaña **en cualquier otro lugar** | Volver a tener una ventana independiente con su tamaño original |
| Arrastrar la barra de título de la ventana o la parte vacía de la barra de pestañas | Mover todo el grupo |
| Soltar un grupo en otra barra de pestañas | Combinar ambos grupos |
| Soltar una ventana en una barra o usar `+` | Añadirla al grupo en la posición indicada por la marca |
| `Escape` o clic con el botón derecho al arrastrar | Cancelar sin cambiar nada |
| Doble clic en el nombre del grupo | Cambiar el nombre. La primera vez, haz clic con el botón derecho en una pestaña. |
| Dejar el puntero sobre una pestaña inactiva | Obtener una vista previa de la ventana |
| Flecha al final de una barra llena, `Ctrl+Alt+↓` | Mostrar la lista de pestañas. Usa la rueda para desplazarte por la barra. |
| `×` o clic con el botón central | Pedir a la aplicación que cierre la ventana |
| Arrastrar la parte vacía de la barra al borde superior, izquierdo o derecho de la pantalla | Maximizar el grupo o acoplarlo a la mitad correspondiente |
| `Ctrl`+clic, `Shift`+clic | Seleccionar varias pestañas para moverlas, anclarlas o cerrarlas juntas |
| Doble clic en una pestaña | Asignarle un nombre |
| Clic con el botón derecho en `+` | Abrir una aplicación en el grupo |
| Haz clic en `…` | las acciones principales del grupo: separar una ventana, nombrar, ordenar, maximizar, disolver |
| Clic derecho en las pestañas seleccionadas > *Pila de pestañas* | Reunirlas bajo un solo nombre: una [pila](../../TABS.md#stacks-tabs-folded-into-one). Haz clic en el nombre para contraerla o expandirla |
| Mantener un archivo sobre una pestaña al arrastrarlo | Mostrar la ventana para soltar el archivo en ella. En la pestaña de una ventana del Explorador, el archivo se puede [soltar enseguida](../../TABS.md#carry-a-file-to-a-tab) |
| Clic con el botón derecho en una pestaña | Anclar, cambiar de color, ordenar, cerrar varias, ajustar la posición y el tamaño de la barra, mantener en primer plano, gestionar Espacios y más |
| **`Ctrl+Alt+M`** o menú del icono | Abrir [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | Abrir el [selector de ventanas](../../INTEGRATION.md) con los grupos y ventanas más recientes al principio |
| `Ctrl+Alt+↑` o menú del icono | Mostrar la lista de Espacios |
| Clic con el botón derecho en el icono | Acceder a [perfiles de trabajo y reglas](../../WORKSPACES.md), cambiar la configuración o restaurar el último grupo disuelto |
| **`Ctrl+Alt+Shift+Q`** | **Restaurar todo y salir** |

**[Guía completa de pestañas](../../TABS.md)** · [Vista dividida](../../LAYOUTS.md)

| Vista previa al pasar el puntero | Soltar una pestaña en otra barra |
|---|---|
| ![Vista previa de una pestaña en segundo plano](../../images/preview-dark.png) | ![Una pestaña que se arrastra de un grupo a otro con una tarjeta que indica el destino](../../images/move-dark.png) |

Al arrastrar, una pequeña tarjeta sigue al puntero e indica qué pasará al soltar. Hasta entonces no cambia nada.

Al mover un grupo o cambiar su tamaño, solo se ve la ventana activa. Las demás esperan fuera de las pantallas. Con una sola sombra alrededor del grupo, como al principio, esperan allí todo el tiempo.

## Conceptos

|  |  |
|---|---|
| **Pestaña** | Una ventana representada en la barra de pestañas |
| **Grupo** | Ventanas que comparten una barra de pestañas y se mueven juntas |
| **Pila** | Algunas pestañas de un grupo reunidas bajo un solo nombre |
| **Espacio** | Lugar donde están los grupos y las ventanas. Puede ser un escritorio virtual de Windows o, con [esta opción](../../SCREEN-SPACES.md), uno de los Espacios que TabSpace crea para cada pantalla. |
| **Perfil de trabajo** | Archivo en el que guardas una distribución con un nombre para [restaurarla más adelante](../../WORKSPACES.md). |

## Mission Control

Con `Ctrl+Alt+M` ves todo en una pantalla. Arriba aparecen los Espacios. Debajo se muestran los grupos del Espacio seleccionado, sus pestañas y las ventanas que no pertenecen a ningún grupo. Las vistas previas se actualizan en tiempo real.

![Mission Control muestra los Espacios arriba y, debajo, un grupo con dos pestañas visibles y una ventana.](../../images/real-mission.png)

| Acción | Efecto |
|---|---|
| Escribir | Buscar en todos los Espacios por aplicación, título, grupo o Espacio. `Enter` lleva al primer resultado. |
| Flechas, `Tab`, `Enter` | Elegir un Espacio, una tarjeta o una pestaña e ir allí |
| Clic en un Espacio | Ver su contenido sin cambiar de Espacio. Un segundo clic te lleva allí. |
| Clic en una tarjeta o pestaña | Ir a esa ventana en su Espacio |
| Arrastrar un grupo a un Espacio o a `+` | Moverlo allí o a un Espacio nuevo |
| Arrastrar una pestaña o ventana a un grupo, una ventana, un Espacio o una zona vacía | Añadirla al grupo, crear un grupo, moverla o sacarla del grupo, según el destino |
| Detenerse sobre un Espacio al arrastrar | Mostrar sus tarjetas para poder soltar el elemento en una de ellas |
| Arrastrar una pestaña dentro de su tarjeta, `Ctrl+←` / `Ctrl+→` | Cambiar el orden de las pestañas |
| Arrastrar un grupo a otro grupo o a una ventana | Combinar ambos |
| `Ctrl+S`, `Ctrl+O` | Guardar el Espacio seleccionado como [perfil de trabajo](../../WORKSPACES.md) o abrir los perfiles de trabajo |
| `Ctrl`+clic, `Shift`+clic, `Space` | Seleccionar varias ventanas y arrastrarlas juntas |
| Clic con el botón derecho en una pestaña, `Shift+F2` | Abrir el menú de la pestaña o darle un nombre |
| `F2`, dos pulsaciones de `Delete` | Cambiar el nombre de un Espacio o grupo, o eliminar un Espacio si está vacío y no está en pantalla |
| `Escape` | Cancelar el arrastre, después borrar la búsqueda y por último cerrar sin cambios |

| Mover una ventana a otro Espacio | Combinar dos grupos |
|---|---|
| ![Una ventana de camino a otro Espacio con una tarjeta que indica su destino](../../images/real-mission-drag.png) | ![Un grupo que se arrastra sobre otro](../../images/mission-control-join-light.png) |

Mission Control se abre en la pantalla donde está el puntero. Al cerrarlo, deja de ejecutarse por completo. Las aplicaciones que impiden las capturas de pantalla muestran su icono en lugar de la vista previa y se abren como las demás. Para abrir Mission Control con tres dedos, consulta [Gestos](../../GESTURES.md).

## Comandos y atajos de teclado

- La paleta de comandos busca comandos, pestañas abiertas, grupos, Espacios y perfiles de trabajo guardados. [Todos los comandos](../../COMMANDS.md).
- En **Configuración** > **Atajos de teclado**, en el menú del icono, puedes cambiar cualquier atajo o asignar uno a un perfil de trabajo, un Espacio o un grupo. Verás los conflictos antes de guardar.
- En **Configuración** > **Esquinas, bordes y gestos** eliges las acciones del ratón y las aplicaciones que quedan al margen. Todo está desactivado al principio. [Guía](../../INPUTS.md).
- Mientras TabSpace esté en ejecución, puedes usar `.\tabspace-cli.exe tabs next` desde un terminal o un script. [Línea de comandos](../../CLI.md).

## Espacios

Los gestos con cuatro dedos, `Win+Ctrl+arrows` y la Vista de tareas funcionan como siempre. Los grupos y las barras de pestañas cambian de escritorio contigo. En la lista, usa las flechas y Enter, un número o un clic para ir a un Espacio. Con `F2` puedes cambiarle el nombre y en la última fila puedes crear uno nuevo.

Al mover un grupo se conservan sus ventanas, su nombre, su posición y la pestaña activa. Tú sigues en el mismo Espacio (puedes cambiar este comportamiento con `follow-moved-group`). Si mueves una ventana a otro escritorio desde la Vista de tareas, sale de su grupo. Una ventana visible en todos los escritorios tampoco puede seguir al grupo y sale de él.

TabSpace solo crea escritorios, les cambia el nombre o cambia de escritorio si se lo pides. Solo elimina escritorios vacíos desde Mission Control. Estas funciones dependen de interfaces no documentadas de Windows. Si dejan de funcionar tras una actualización, no podrás mover grupos ni crear escritorios, pero las pestañas seguirán funcionando.

Para que cada pantalla tenga sus propios Espacios, consulta [Espacios por pantalla](../../SCREEN-SPACES.md). La función está desactivada de forma predeterminada.

## Configuración

Haz clic con el botón derecho en el icono o edita `state\settings.txt`. TabSpace lee el archivo al iniciarse.

| Clave | Valores | Predeterminado |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (pasa el puntero por la línea fina para mostrar la barra) | `never` |
| `bar-width` | Ancho de las barras a la izquierda o derecha, de 120 a 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Botón Cerrar* (**Configuración** > **Grupos**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Diseños de acoplamiento al apuntar a Maximizar* | `windows` |
| `folder-drops` | `yes`, `no`: [Soltar archivos en la pestaña de una carpeta](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: cada pestaña conserva su propio tamaño y el grupo toma el de la que se muestra; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (volver a la primera pestaña después de la última), `no` | `yes` |
| `follow-moved-group` | `yes` (cambiar al Espacio de destino al mover un grupo), `no` | `no` |
| `restore-spaces` | `yes` (al iniciar, devolver a su Espacio los grupos que estén en otro), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (pantalla en la que se abre Mission Control) | `pointer` |
| `animations` | `yes`, `no`. También se desactiva si Windows no muestra animaciones. | `yes` |
| `language` | `en`, `system` o el código de un archivo de la carpeta `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | Un atajo como `Ctrl+Alt+Right` o `Win+F6`, o el valor `none` | Ver [arriba](#pestañas-y-grupos) |
| `palette` | Igual que el anterior | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | Igual que el anterior | `none` |
| `tab-keys` | Por ejemplo, `Ctrl+Win` junto con un número del 1 al 9 lleva a la pestaña correspondiente. También admite `none`. | `none` |
| `color` | `program.exe blue`, una línea por programa | Ninguno |
| `exclude` | Nombre del programa que nunca se agrupará, uno por línea | Ninguno |
| `bar-theme`, `saved-theme`, `snap-layout` | **Configuración** > **Temas de la barra de pestañas**; **Configuración** > **Aspecto** > **Distribuciones personalizadas** | Ninguno |
| `switcher`, `alt-tab`, `taskbar-groups`… | Ver [Integración](../../INTEGRATION.md#in-the-settings-file) | Todo desactivado salvo el selector de ventanas |
| `screen-spaces`… | Ver [Espacios por pantalla](../../SCREEN-SPACES.md#in-the-settings-file) | Desactivado |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | Ver [Entrada](../../INPUTS.md#in-the-settings-file) | Desactivado |

Windows genera las vistas previas directamente a partir de las ventanas en tiempo real. TabSpace nunca recibe la imagen, por lo que no graba ni guarda nada. No se muestra una vista previa si la ventana impide las capturas de pantalla.

Con `regroup = applications` se vuelve a formar un grupo con otra ventana del mismo programa si la original ya no existe, por ejemplo, tras reiniciar el equipo. Con `same-windows` solo se admiten las ventanas que siguen abiertas.

**Si vienes de la versión 0.1.0**, TabSpace lee una sola vez la configuración y los grupos de `etat\` y los copia con nombres en inglés en `state\`. La carpeta anterior se conserva para que puedas seguir usando la versión 0.1.0. Consulta [Arquitectura](../../../ARCHITECTURE.md#data-of-version-010).

## Cambiar de pestaña con tres dedos

TabSpace no modifica la configuración de Windows. Ve a **Configuración > Bluetooth y dispositivos > Panel táctil > Gestos avanzados** y graba `Ctrl+Alt+→` para deslizar hacia la izquierda y `Ctrl+Alt+←` para deslizar hacia la derecha. Deja los gestos de cuatro dedos como están. Windows los usa para cambiar de escritorio. Consulta los pasos y las limitaciones en [Gestos](../../GESTURES.md).

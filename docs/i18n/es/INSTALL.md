<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Instalación, actualización y desinstalación

Las dos ediciones contienen los mismos dos programas. Ambas funcionan en Windows 11 de 64 bits sin permisos de administrador.

|  | Instalador | Edición portátil |
|---|---|---|
| Archivo | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Uso recomendado | Para la mayoría de los usuarios | Una memoria USB, una prueba o un equipo en el que no se permite instalar nada |
| Ubicación | `%LocalAppData%\Programs\TabSpace` o una carpeta que elijas | La carpeta donde extraigas el archivo |
| Accesos directos e inicio con Windows | Se eligen durante la instalación | El inicio con Windows se configura en **Configuración** > **General** de TabSpace |
| Configuración | En la carpeta `state` junto al programa | Igual que con el instalador |
| Actualizar | Ejecutar el instalador nuevo | Sustituir los archivos y conservar `state` |
| Desinstalar | **Configuración > Aplicaciones > Aplicaciones instaladas** | Eliminar la carpeta |

Ninguna de las dos ediciones está firmada. Windows puede avisarte de que el editor es desconocido. [Qué hacer en ese caso](QUICKSTART.md#2-iniciar). Nunca desactives una protección de Windows para ejecutar TabSpace.

## El instalador

El instalador pregunta primero en qué idioma debe mostrarse. El idioma de TabSpace se elige en una página posterior.

Primero elige una carpeta y después una configuración inicial.

- **Estándar.** Pestañas, vista dividida, Mission Control y atajos de teclado. `Alt+Tab` y la barra de tareas siguen igual.
- **Ampliada.** Además de lo anterior, `Alt+Tab` muestra tus grupos y cada grupo tiene un botón en la barra de tareas.

![Página del instalador para elegir la configuración inicial](../../images/installer.png)

En la página siguiente puedes configurar por separado los accesos directos, el inicio con Windows, `Alt+Tab`, la barra de tareas y la función experimental [Espacios por pantalla](../../SCREEN-SPACES.md), desactivada en ambas configuraciones. Puedes cambiar todas las opciones más adelante en la **Configuración** de TabSpace. El [Espacio propio para pantalla completa](../../SCREEN-SPACES.md) se configura directamente en TabSpace porque requiere elegir las aplicaciones a las que se aplica.

No se añaden servicios ni controladores, no se instala nada para los demás usuarios del equipo y no hace falta reiniciar.

## Actualizar

Ejecuta el instalador de la nueva versión. Conserva la carpeta, la configuración, los grupos, los perfiles de trabajo, el idioma y las opciones sin volver a preguntarte. Solo pregunta cada vez el idioma del propio instalador.

Si TabSpace está en ejecución, primero restaura todas las ventanas y se cierra, igual que con `Ctrl+Alt+Shift+Q`. El instalador comprueba que se hayan completado ambas acciones. Si no es así, **no cambia nada**. Nunca fuerza el cierre de TabSpace. Los grupos se vuelven a formar al iniciar el programa.

## Desinstalar

Ve a **Configuración > Aplicaciones > Aplicaciones instaladas > TabSpace > Desinstalar**. TabSpace restaura todas las ventanas y se cierra. Si alguna ventana pudiera seguir fuera de la pantalla, la desinstalación se detiene y conserva los archivos necesarios para recuperarla. Consulta [Recuperación](RECOVERY.md).

La configuración, los grupos y los perfiles de trabajo se conservan salvo que pidas eliminarlos. Si vuelves a instalar TabSpace en la misma carpeta, los volverá a encontrar. Nunca se eliminan archivos que TabSpace no haya creado.

## Las dos ediciones en un equipo

Solo puede ejecutarse una copia de TabSpace a la vez, sea cual sea la edición. Al iniciar la segunda, la primera abre la lista de ventanas que se pueden agrupar.

El instalador deja la copia portátil y su configuración donde están y no permite sobrescribirlas. Para conservar esa configuración, sal de TabSpace y copia la **carpeta `state`** de la edición portátil en la carpeta de la instalada. Activa **Iniciar con Windows** en la copia que vayas a usar. Windows solo guarda una entrada de inicio para ambas.

## Instalación desatendida

| Opción del instalador | Efecto |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Instala sin mostrar ventanas. El código 0 indica que ha terminado. Cualquier otro indica que no se ha cambiado nada. |
| `/DIR="C:\My folder"` | Indica la carpeta de destino. |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Activa solo las opciones indicadas en la primera instalación. |
| `/LANG=en` | Selecciona el idioma. |
| `/LOG="file"` | Registra las operaciones realizadas. El registro contiene rutas de tu equipo. |

El desinstalador `unins000.exe`, en la carpeta de TabSpace, también acepta la primera y la última opción, además de `/REMOVESETTINGS=yes`.

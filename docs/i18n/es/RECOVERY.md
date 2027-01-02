<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Recuperación

Para mostrar una pestaña, TabSpace mueve las demás ventanas del grupo justo fuera del área visible de las pantallas. Siguen siendo ventanas normales de sus aplicaciones, que continúan funcionando si TabSpace se detiene. Una ventana que se quede fuera no se verá hasta que vuelva a su sitio. TabSpace se encarga de ello al salir. Si se cierra de forma inesperada, interviene un segundo proceso, el de protección. Si no basta, sigue estos pasos.

## Prueba en este orden

|  | Acción | Resultado |
|---|---|---|
| 1 | Pulsa **`Ctrl+Alt+Shift+Q`**. | Todas las ventanas vuelven a su sitio y TabSpace se cierra. |
| 2 | Icono junto al reloj > **Restaurar todo y salir** | El mismo resultado. |
| 3 | Si instalaste TabSpace, ve al menú Inicio > **Restaurar mis ventanas (TabSpace)**. También puedes hacer doble clic en **`restore-windows.cmd`** en la carpeta del programa o ejecutar `.\tabspace.exe restore`. | El mismo resultado desde fuera del programa. Si TabSpace ya no se ejecuta o no responde en tres segundos, las ventanas se restauran a partir del registro de recuperación. |
| 4 | Finaliza `tabspace.exe` en el Administrador de tareas (`Ctrl+Shift+Esc`). | El proceso de protección restaura las ventanas en unos segundos. |
| 5 | Vuelve a iniciar `tabspace.exe` y ciérralo. | Al iniciar, recupera las ventanas que quedaron fuera tras un cierre inesperado. |

Si solo faltan las ventanas de otros Espacios de una pantalla, ve al icono > **Mostrar las ventanas de todos los Espacios**. TabSpace sigue en ejecución.

## Si aún no ves una ventana

Prueba con las funciones de Windows, sin TabSpace.

1. Cambia a la ventana con `Alt+Tab` o haz clic en su botón en la barra de tareas.
2. Con `Win+Shift+←` o `Win+Shift+→` puedes mover la ventana activa a otra pantalla. Con `Win+↑` puedes maximizarla.
3. Usa `Win+Tab` para ver si está en otro escritorio.

Si el proceso de la aplicación ha terminado y ya no aparece en la barra de tareas, la aplicación se ha cerrado por su cuenta. TabSpace solo cierra una ventana si se lo pides.

## Después de reiniciar el equipo

Como de costumbre, las ventanas anteriores ya no están abiertas. Los grupos volverán a formarse cuando abras las mismas aplicaciones. Para evitarlo, escribe `regroup = no` en `state\settings.txt`.

## Si se detiene la instalación o la desinstalación

No se cambia nada hasta que TabSpace se haya cerrado y todas las ventanas hayan vuelto a su sitio. El mensaje indica qué falta.

1. **TabSpace sigue en ejecución.** Prueba los pasos 1, 2 y 4 y vuelve a intentarlo.
2. **Es posible que algunas ventanas aún no hayan vuelto a su sitio.** Prueba el paso 3 o el 5 y vuelve a intentarlo. Si reaparece el mensaje, comprueba las ventanas como se explica más arriba. Si están todas, cambia el nombre de `state\journal.txt` y vuelve a intentarlo.

No elimines la carpeta de TabSpace mientras falte alguna ventana. Contiene los archivos necesarios para recuperarla.

## Si la configuración impide el inicio

1. Sal de TabSpace.
2. Cambia el nombre de la carpeta `state` que está junto a `tabspace.exe`. Al volver a iniciar el programa, se creará otra con la configuración predeterminada.
3. La carpeta anterior conserva tus grupos, reglas y perfiles de trabajo (`state\profiles`). Vuelve a copiar lo que necesites.

Las líneas dañadas de la configuración o de un archivo de idioma se ignoran y no impiden el inicio.

## Restaurar las funciones de Windows

| Opción desactivada inicialmente | Dónde desactivarla |
|---|---|
| Alt+Tab abre el selector de ventanas y la barra de tareas muestra grupos | Icono > **Configuración** > **Selector de ventanas y Windows** > **Restaurar las funciones de Windows** |
| Espacios propios en cada pantalla | Icono > **Configuración** > **Espacios** |
| Esquinas, bordes y gestos | Icono > **Configuración** > **Esquinas, bordes y gestos** |
| Iniciar con Windows | Icono > **Configuración** > **General** > **Iniciar con Windows** |

## Comunicar el problema

[Abre una incidencia](https://github.com/V1rg1lee/TabSpace/issues/new/choose) e indica lo último que hiciste y la versión. El archivo `state\diagnostic.log` puede ayudar. Contiene nombres de programas, posiciones y horas, sin títulos. **Léelo antes de enviarlo** y no envíes el resto de la carpeta `state`.

## Qué se ha probado

Se forzó el cierre durante un arrastre, un cambio de escritorio, el uso de la pantalla completa y la restauración de un perfil de trabajo. También se detuvieron los dos procesos uno tras otro, se simuló la desconexión de una pantalla y se probaron registros dañados. Todo se comprobó en un solo equipo con ventanas de prueba. Si TabSpace **y** su proceso de protección se detienen a la vez, las ventanas no vuelven hasta que sigas el paso 3 o el 5.

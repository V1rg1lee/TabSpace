<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/es-dark.svg">
  <img src="../../images/readme/es-light.svg" width="100%" alt="TabSpace — Pestañas para tus apps de Windows.">
</picture></p>

<p align="center"><strong>Agrupa distintas aplicaciones en una barra de pestañas, divide la vista y mueve las ventanas juntas.</strong><br>
Gratis y de código abierto · Windows 11 x64 · Sin permisos de administrador, sin cuenta y sin telemetría.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/es-exe.svg" alt="Descargar instalador (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/es-zip.svg" alt="Versión portátil (.zip)"></a>
</p>

<p align="center"><strong>Estado: alfa · Archivos sin firma digital</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Notas de la versión (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#requisitos"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Escrito en Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
¿Te gusta TabSpace? Apoya su desarrollo con una estrella en GitHub.</p>

---

<p align="center"><a href="#qué-puedes-hacer">Funciones</a> · <a href="#cómo-obtenerlo">Cómo obtenerlo</a> · <a href="QUICKSTART.md">Inicio rápido</a> · <a href="USER_GUIDE.md">Guía del usuario</a> · <a href="KNOWN-ISSUES.md">Problemas conocidos</a> · <a href="#más-información">Todas las guías</a></p>

<details>
<summary>🌐 Leer en 21 idiomas</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · Español · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Ver la demo completa — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Ver la demo completa</strong></a> · <em>Presentación animada, con sonido.</em></p>

Diez ventanas abiertas y siempre tienes delante la que no necesitas. TabSpace reúne las ventanas relacionadas en una sola barra de pestañas, **aunque sean de aplicaciones distintas**. Puedes mover el editor, el terminal y la documentación en bloque, cambiar su tamaño o llevarlos juntos a otro Espacio. Encuentra cualquier ventana por su nombre o échales un vistazo a todas en una sola pantalla.

- **Tus ventanas siguen siendo ventanas normales.** TabSpace no inyecta código en ellas, no las integra en otro programa ni se ejecuta como administrador. Al salir, vuelven a su sitio.
- **Es ligero.** Un programa de 2 MB escrito en Rust, unos 7 MB de memoria privada con un grupo y sin actividad medible en reposo. [Cifras](#consumo-y-tiempos-de-respuesta).
- **Todo se queda en tu equipo.** Sin permisos de administrador, cuentas, código de red ni telemetría. La edición portátil no requiere instalación.

> **Versión alfa.** Solo se ha probado en un equipo. Aprende primero a salir con **`Ctrl+Alt+Shift+Q`**. Este atajo restaura todas las ventanas y cierra TabSpace. Después, consulta los [problemas conocidos](KNOWN-ISSUES.md).

## Cómo obtenerlo

Necesitas Windows 11 de 64 bits. No hacen falta permisos de administrador ni componentes adicionales.

En la [página de versiones](https://github.com/V1rg1lee/TabSpace/releases) puedes elegir entre dos archivos que contienen los mismos programas.

- El **instalador** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` instala TabSpace solo para tu usuario. Permite elegir accesos directos y opciones, actualizar sin perder la configuración y desinstalar el programa.
- Para la **edición portátil**, extrae `TabSpace-0.6.1-alpha.5-win-x64-portable.zip` en una carpeta propia y ejecuta `tabspace.exe`.

Ninguno de los dos archivos está firmado todavía, así que Windows puede advertirte de que el editor es desconocido. La [guía de inicio rápido](QUICKSTART.md) explica todos los pasos, incluida la comprobación del archivo. [Qué edición elegir, cómo actualizar y cómo desinstalar](INSTALL.md)

**Compilar desde el código fuente.** Necesitas Git, Rust 1.88 o posterior y las herramientas de C++ de Visual Studio.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Aparecerá un icono junto al reloj.

## Qué puedes hacer

### Pestañas de distintas aplicaciones

Con `Ctrl+Alt+G` reúnes varias ventanas en una barra de pestañas. Suelta una ventana en la barra para añadirla o arrastra una pestaña fuera para separarla. Puedes anclar las pestañas, darles nombre y color, ordenarlas, dejar el puntero sobre una para obtener una vista previa o seleccionar varias para moverlas juntas. Se excluyen las aplicaciones que se ejecutan como administrador. [Pestañas](../../TABS.md)

![Al soltar un terminal en la barra de un grupo con un editor y un historial, una tarjeta indica dónde se colocará.](../../images/real-tabs.png)

### Vista dividida

Muestra de dos a ocho pestañas de un grupo a la vez, una al lado de otra, una encima de otra o en paneles dentro de paneles. Arrastra los separadores para ajustar el tamaño. El grupo se sigue moviendo en bloque. [Vista dividida](../../LAYOUTS.md)

![Un editor y un terminal en paralelo bajo la misma barra de pestañas](../../images/real-split.png)

### Mission Control

Con `Ctrl+Alt+M` ves todos los Espacios, grupos y ventanas en una sola pantalla, con vistas previas en tiempo real. Escribe para buscar o arrastra un grupo a otro Espacio. [Cómo usarlo](USER_GUIDE.md#mission-control)

| Todo en una pantalla | De un Espacio a otro |
|---|---|
| ![Mission Control muestra los Espacios arriba y un grupo y una ventana debajo.](../../images/real-mission.png) | ![Una ventana de camino a otro Espacio y una tarjeta que indica su destino](../../images/real-mission-drag.png) |

### Espacios propios en cada pantalla

Windows cambia de escritorio en todas las pantallas a la vez. Con esta opción, **puedes cambiar de Espacio en una pantalla sin que cambie la otra**. Es una función experimental, desactivada de forma predeterminada. [Guía y limitaciones](../../SCREEN-SPACES.md)

![Dos pantallas. La principal ha cambiado al Espacio «Research» y la otra sigue igual.](../../images/real-screens.png)

|  | Escritorios de Windows | Espacios por pantalla |
|---|---|---|
| Quién los crea | Windows. TabSpace mueve grupos de un escritorio a otro. | TabSpace, además de los escritorios de Windows |
| Cómo cambian | Todas las pantallas a la vez | Cada pantalla por separado o todas a la vez si las vinculas |
| Cómo acceder | Cuatro dedos, `Win+Ctrl+arrows` o Vista de tareas | Mission Control, paleta de comandos, atajos o gestos que elijas |
| Barra de tareas y Alt+Tab de Windows | Muestran las ventanas del escritorio actual | Muestran todas las ventanas. Al elegir una, pasas a su Espacio. |

### Perfiles de trabajo

Guarda con un nombre los grupos, las posiciones y la distribución de un proyecto para recuperarlos otro día. TabSpace te muestra primero qué se va a mover. Solo inicia las aplicaciones que faltan si se lo pides, no cierra nada y permite deshacer la restauración. [Perfiles de trabajo](../../WORKSPACES.md)

![Vista previa de la restauración antes de mover ninguna ventana](../../images/real-workspace.png)

### Todo desde el teclado

Con `Ctrl+Alt+P` buscas comandos, pestañas, grupos, Espacios y perfiles de trabajo por nombre. Con `Ctrl+Alt+S` cambias de grupo o de ventana. Puedes modificar todos los atajos y usar la [línea de comandos](../../CLI.md) en scripts. [Comandos](../../COMMANDS.md)

| Paleta de comandos | Atajos de teclado |
|---|---|
| ![Paleta de comandos con un perfil de trabajo guardado que se ha encontrado por su nombre](../../images/real-palette.png) | ![Pantalla en la que se pueden cambiar todos los atajos](../../images/shortcuts-light.png) |

### Funciones opcionales

Solo se activan si tú lo decides. Cada una tiene un botón para volver atrás.

- **`Alt+Tab` por grupos** y **un botón por grupo en la barra de tareas**. [Guía](../../INTEGRATION.md)
- **Esquinas activas, bordes de la pantalla y gestos del ratón**. [Entrada](../../INPUTS.md), [panel táctil](../../GESTURES.md)
- **Reglas** para ventanas nuevas, por ejemplo, «Añadir los terminales al grupo *Development*». [Reglas](../../WORKSPACES.md)
- **Un Espacio propio para pantalla completa**, pensado también para máquinas virtuales. Solo se ha probado mediante simulación, **sin máquinas virtuales reales**. [Detalles](../../VIRTUAL-MACHINES.md)

## Cuatro conceptos

|  |  |
|---|---|
| **Pestaña** | Una ventana representada en la barra de pestañas |
| **Grupo** | Ventanas que comparten una barra de pestañas y se mueven juntas |
| **Espacio** | Lugar donde están los grupos y las ventanas. Puede ser un escritorio de Windows o un [Espacio de una pantalla](../../SCREEN-SPACES.md). |
| **Perfil de trabajo** | Archivo en el que guardas una distribución con un nombre para restaurarla más adelante. |

## Si algo sale mal

Para mostrar una pestaña, TabSpace coloca las demás ventanas del grupo **justo fuera del área visible de las pantallas**. No las cierra, minimiza ni oculta. Conviene saber cómo recuperarlas.

|  |  |
|---|---|
| Sales de TabSpace o pulsas `Ctrl+Alt+Shift+Q` | Todas las ventanas vuelven a su sitio. |
| TabSpace se cierra de forma inesperada | Un proceso de protección independiente restaura las ventanas en unos segundos. |
| Los dos procesos se detienen a la vez | Las ventanas pueden quedar fuera de la vista **hasta que** hagas doble clic en `restore-windows.cmd` o vuelvas a iniciar TabSpace. |

Estos casos se han probado en un solo equipo con ventanas creadas para las pruebas. No hay garantías más allá de esas pruebas. Guarda tu trabajo como de costumbre. [Recuperación paso a paso](RECOVERY.md)

## Consumo y tiempos de respuesta

Un grupo de tres ventanas en un equipo, el 28 de diciembre de 2026. Dos ejecuciones de cada programa, por turnos.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Memoria privada | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Mediana desde el clic en una pestaña hasta que se activa la ventana | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Mediana desde el clic hasta que el cambio se ve en pantalla | 45,7 / 45,7 ms | 177 / 175 ms |
| Distancia entre paneles al mover la vista dividida desde la barra de título de un panel, percentil 95 | 22 / 22 px | **14 / 14 px** |

Interpreta las cifras con cautela. Corresponden a una versión anterior. La 0.6.1-alpha.5 [solo se comparó con la versión anterior](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), con otras pantallas (6,9 MB de memoria y 62,1 ms hasta ver el cambio en pantalla). [WindowTabs](https://github.com/leafOfTree/WindowTabs) ofrece funciones adicionales y su consumo de memoria incluye el entorno de ejecución de .NET. Los resultados varían de un equipo a otro. [Método y resultados completos](../../BENCHMARKS.md)

## Más información

| Uso |  |
|---|---|
| Primeros pasos | [Inicio rápido](QUICKSTART.md) · [Instalación, actualización y desinstalación](INSTALL.md) · [Guía del usuario](USER_GUIDE.md) · [Recuperación](RECOVERY.md) · [Problemas conocidos](KNOWN-ISSUES.md) |
| Organización | [Pestañas](../../TABS.md) · [Vista dividida](../../LAYOUTS.md) · [Perfiles de trabajo y reglas](../../WORKSPACES.md) · [Espacios por pantalla](../../SCREEN-SPACES.md) · [Máquinas virtuales](../../VIRTUAL-MACHINES.md) |
| Control | [Comandos](../../COMMANDS.md) · [Atajos, esquinas y bordes](../../INPUTS.md) · [Panel táctil](../../GESTURES.md) · [Selector de ventanas, Alt+Tab y barra de tareas](../../INTEGRATION.md) · [Línea de comandos](../../CLI.md) |

| Sobre el proyecto |  |
|---|---|
| Situación actual | [Estado](../../STATUS.md) · [Compatibilidad](../../COMPATIBILITY.md) · [Mediciones](../../BENCHMARKS.md) · [¿Está listo para la versión alfa?](../../READINESS.md) |
| Funcionamiento interno | [Arquitectura](../../../ARCHITECTURE.md) · [Formato de los perfiles de trabajo](../../PROFILES.md) |
| Evolución | [Hoja de ruta](../../../ROADMAP.md) · [Historial de cambios](../../../CHANGELOG.md) |

## Participa

[Una estrella en GitHub también ayuda a que más personas descubran TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Comunicar un problema o una idea](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Colaborar, compilar y probar](../../../CONTRIBUTING.md) · [Notificar un problema de seguridad](../../../SECURITY.md)

**Traducción.** La interfaz de referencia está en inglés. Cada idioma se añade con un archivo de texto, sin necesidad de compilar. [Cómo traducir](../../../TRANSLATING.md)

## Licencia

La licencia [MIT](../../../LICENSE) permite usar, modificar y distribuir el programa libremente siempre que conserves el aviso de derechos de autor. No se ofrece ninguna garantía. Consulta los [avisos](../../../THIRD-PARTY-NOTICES.txt) sobre componentes de terceros incluidos en los ejecutables.

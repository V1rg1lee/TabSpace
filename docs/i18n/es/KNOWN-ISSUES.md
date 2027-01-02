<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Problemas conocidos de la versión 0.6.1-alpha.5

Esta versión alfa tiene pocos usuarios y se ha probado en **un solo equipo** (Windows 11, compilación 26300, dos pantallas de 120 y 96 ppp). Recuerda [cómo recuperar las ventanas](RECOVERY.md) y guarda tu trabajo como de costumbre.

## Qué puede salir mal

|  |  |
|---|---|
| Programa sin firmar | Ni el instalador ni TabSpace tienen certificado. SmartScreen puede mostrar un aviso al iniciarlos por primera vez y el Control inteligente de aplicaciones puede bloquearlos. |
| Instalador | Verificado con ventanas de prueba en equipos de GitHub (Windows Server 2025, una pantalla). Una sola persona lo ha probado manualmente en Windows 11. |
| Windows 10, ARM y otras compilaciones de Windows 11 | Sin probar. |
| Varias pantallas | Solo a 120 y 96 ppp. Las novedades de 0.6.1-alpha.4 y alpha.5 se probaron en una sola pantalla. |
| Restauración de grupos tras un reinicio real de Windows | Funcionó una vez: tras el reinicio se abrieron las aplicaciones y su grupo volvió a formarse. No se ha repetido. No se ha probado el inicio de TabSpace con Windows. |
| Minimizar un grupo | Funciona en el uso diario de un equipo. La última corrección es probable, no segura. |
| Actualización de Windows | Mover un grupo a otro Espacio depende de funciones no documentadas de Windows. Si cambian, podría dejar de funcionar. Las pestañas seguirían funcionando. |
| TabSpace y su proceso de protección se detienen a la vez | Las ventanas pueden quedar fuera de la pantalla hasta que ejecutes `restore-windows.cmd` o vuelvas a iniciar TabSpace. |
| Justo después de abrir el menú Inicio | Si haces clic en una pestaña en la primera décima de segundo, el menú puede recibir el clic. |
| Una sola sombra (activada al principio), pestañas con su propio tamaño | Probado con ventanas de prueba, en una sola pantalla. Las pestañas que no se muestran esperan fuera de las pantallas: si la barra de tareas o la propia aplicación cierra una allí, la aplicación puede abrirse fuera de la vista la próxima vez. Ciérrela desde la barra de pestañas |
| Fallo de TabSpace con los Espacios por pantalla activados | La prueba solo salió bien 2 de 5 veces, causa desconocida, y no se ha repetido desde entonces: necesita dos pantallas. Si una ventana no vuelve a verse, siga la [guía de recuperación](RECOVERY.md) |
| Abrir una aplicación en un grupo desde `+` | En una prueba, la ventana se abrió fuera del grupo. Se desconoce la causa. |
| Retraso de 0,2 s en la barra de pestañas | Se observó una vez y no ha vuelto a ocurrir. Se desconoce la causa. |
| Cambio rápido de tamaño en la vista dividida con cuatro paneles o más | El fondo se ve un instante junto a los separadores (en el 13 % de las imágenes con cuatro paneles, en el 32 % con ocho). Las aplicaciones que tardan en dibujar su contenido muestran zonas vacías. |
| Archivos soltados en la pestaña de una carpeta | Probado solo con el Explorador de archivos de un ordenador. Si no se encuentra ninguna carpeta, no ocurre nada y los archivos se quedan donde están. |
| Paneles dentro de paneles, pilas, condiciones de las reglas, gestos de varios movimientos | Probado solo con ventanas de prueba, en una única pantalla. |
| Juegos a pantalla completa | Quedan al margen. No se han probado juegos con sistemas antitrampas. |
| Navegador a pantalla completa con un Espacio propio | No se ha probado con Chrome, Edge ni Firefox. Sí con un vídeo en VS Code. |
| Narrador y otros lectores de pantalla | La barra de pestañas se lee como un único texto. En Mission Control solo se lee el elemento seleccionado. |

## Funciones desactivadas de forma predeterminada

Estas funciones cambian el comportamiento de Windows o se han probado menos. Permanecen desactivadas hasta que las actives y [puedes desactivarlas por separado](RECOVERY.md#restaurar-las-funciones-de-windows).

- Los **Espacios por pantalla** y los **Espacios propios para pantalla completa** son experimentales. Windows no ofrece estas funciones. TabSpace las simula moviendo las ventanas fuera de la pantalla. La barra de tareas y Alt+Tab de Windows siguen mostrando todas las ventanas. La desconexión de una pantalla solo se ha simulado, sin desenchufarla.
- TabSpace reconoce las **máquinas virtuales** por el nombre del programa. **No se ha probado con sesiones reales de VirtualBox, VMware, Hyper-V ni con sesiones remotas reales.**
- **Alt+Tab** gestionado por TabSpace y **un botón por grupo** en la barra de tareas.
- Esquinas, bordes, gestos, reglas automáticas e inicio con Windows.
- **Cada pestaña conserva su propio tamaño**.

## Activado al principio, aunque poco probado

- **Diseños de acoplamiento al apuntar a Maximizar**: los diseños de Windows 11 son experimentales. Los de TabSpace se eligen en **Configuración** > **Aspecto**.
- **Mantener una sola sombra alrededor del grupo**, **Soltar archivos en la pestaña de una carpeta**: **Configuración** > **Grupos**.

## Límites asumidos

- **Aplicaciones que se ejecutan como administrador**: Windows no permite a TabSpace mover sus ventanas, por lo que quedan excluidas.
- Snap Assist de Windows ofrece también las demás pestañas del grupo.
- Un perfil de trabajo no puede distinguir dos ventanas del mismo navegador. Lo avisa antes de actuar.

## Idiomas

La interfaz está en inglés y tiene veinte traducciones. Se han comprobado con programas y se ha revisado su aspecto en un ordenador, pero **todavía no las ha leído ningún hablante nativo**. [Las correcciones son bienvenidas](../../../TRANSLATING.md). Los nombres de las teclas siguen en inglés. En árabe, la interfaz se dispone de derecha a izquierda; solo se ha probado con ventanas de prueba, sin un teclado árabe.

## Más información

[Compatibilidad por aplicación](../../COMPATIBILITY.md) · [Estado y prioridades](../../STATUS.md) · [Mediciones](../../BENCHMARKS.md)

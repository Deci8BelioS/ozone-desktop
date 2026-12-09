# Lectura de la configuración del Ozone Battle Royale

[English](READBACK_RESEARCH.md) · Español

## Resultados

El configurador original lee información de identificación del teclado con `04 05`. En las capturas disponibles, `04 02` devuelve una comprobación de los datos transferidos inmediatamente antes, incluida una transferencia de lectura. Ninguna captura etiquetada muestra al configurador recuperando el efecto activo, brillo, velocidad, dirección, colores por tecla, reasignaciones o macros.

| Objetivo | Clasificación | Evidencia y alcance |
|---|---|---|
| Información del dispositivo | Confirmado | `04 05` devuelve dos páginas de 64 bytes al arrancar. La primera contiene VID, PID y revisión USB. |
| Efecto activo, brillo, velocidad y dirección | Probable origen local de los valores mostrados por el configurador | El SQLite del fabricante guarda estos campos y las capturas de arranque solo muestran identificación, checksum y acuses. La lectura desde el dispositivo sigue siendo una hipótesis. |
| Colores por tecla | Hipótesis de lectura | `04 F5` es una pista de otro modelo SONiX. El SQLite de Ozone también guarda la personalización por tecla. |
| Reasignaciones y macros | Probable origen local | Hay tablas específicas en la base de datos. No hay respuestas Ozone con estas tablas en las capturas clasificadas. |
| Cambios mediante Fn | Hipótesis de notificación o consulta | El descriptor anuncia un Input de fabricante. Falta evidenciar que alguna combinación Fn produzca datos en esa colección y qué representen. |
| `04 10`, `04 12`, `04 14`, `04 16` | Hipótesis por numeración | Sin intercambio observado en las capturas. No se asigna significado a ninguno. La paridad por sí sola queda descartada como criterio de identificación. |
| Identificar el perfil persistente comparando `04 02` | Descartado como interpretación de las respuestas observadas | Los datos cuadran con la transferencia anterior y existen colisiones entre ajustes visualmente distintos. El comportamiento fuera de esas transacciones sigue indeterminado. |

## Interfaz y análisis del software

La enumeración pasiva con `pnputil` confirmó `0C45:8006`, revisión `0102`, `MI_00` con usage page `0x01` y usage `0x06`, y `MI_01/Col05` con usage page `0xFFFF` y usage `0x01`. El comando de configuración viaja por `MI_00` como HID Feature, ID implícito 0, longitud USB de 64 bytes (`wValue=0x0300`, `wIndex=0`). En Windows el buffer de la API HID incluye un cero inicial, total 65 bytes. Véase `ozone-descriptores.pcapng`, tramas 2, 6 y 23–24.

Una lectura PE independiente y Ghidra 12.2 identifican un PE32 x86. Las copias `Bin/GK/SonixHidDll.dll` y `Bin/GM/SonixHidDll.dll` son idénticas, SHA-256 `c7e129af90ef793e362650384088945bcdbff08d6fdf434e0f73990b3922ef87`. Estas direcciones son virtuales, con base `0x10000000`. Los parámetros se describen por su uso en el binario.

| Exportación | Parámetros observados | Comportamiento |
|---|---|---|
| `FindDeviceWithID` · ord. 1 · `0x10001030` | VID de 16 bits, PID de 16 bits, selector de 16 bits | Enumera con `SetupDiGetClassDevsA`, `SetupDiEnumDeviceInterfaces` y `SetupDiGetDeviceInterfaceDetailA`. Comprueba VID/PID con `HidD_GetAttributes`, consulta capacidades con `HidD_GetPreparsedData`, `HidP_GetCaps` y `HidP_GetSpecificValueCaps`. Selector 0 guarda ruta y capacidades Feature con ID 0 y longitud mayor que cero. Selector 1 guarda ruta y capacidades Input con ID 5. |
| `HIDReportOut` · ord. 2 · `0x100015F0` | Primer argumento recibido pero ignorado en esta implementación, buffer de origen, longitud | Abre la primera ruta Feature guardada, limita la carga a la longitud Feature menos el ID, antepone cero y llama a `HidD_SetFeature` en `0x100016E2`. |
| `HIDReportIn` · ord. 3 · `0x10001720` | Índice de ruta Feature, buffer de destino, longitud solicitada | Abre la ruta indexada, lee el Feature de ID 0 con `HidD_GetFeature` en `0x100017B2` y copia desde el byte posterior al ID cuando la API indica éxito. Usa la longitud de capacidades en la llamada HID. |
| `HIDReportIn2` · ord. 4 · `0x10001820` | Índice de ruta Input, buffer de destino, longitud de destino que aparece en la rama de error y tiempo de espera en milisegundos | Abre la ruta Input con E/S solapada, inicializa el primer byte a 5 y usa `ReadFile`, `WaitForSingleObject` y `GetOverlappedResult`. Copia a partir del byte posterior al ID. La longitud solicitada no gobierna la llamada a `ReadFile`. |

`HIDReportIn` y `HIDReportIn2` leen por canales distintos. El segundo es compatible con el descriptor de `MI_01`, endpoint interrupt IN `0x82`, ID `0x05`, con tres bytes de carga (`ozone-descriptores.pcapng`, tramas 6 y 29–30). La existencia de ese canal queda confirmada. Su relación con Fn sigue abierta.

`Ozone_BattleRoyale.exe` carece de importación PE directa o diferida de Sonix y de referencias por nombre a esas cuatro exportaciones. `Ozone_BattleRoyale.ini` apunta a `Bin/Plugin.dll` y `Bin/Entry.xml`. Este último incluye `GK/Entry.xml`, que registra `GamingKeyboardWriter.dll` como plugin. En el escritor, `0x100033F0` construye la ruta desde el ejecutable, carga `Bin/GK/SonixHidDll.dll` con `LoadLibraryW` y resuelve las cuatro funciones con `GetProcAddress`. Las referencias a sus nombres están en `0x1000348E`, `0x100034A9`, `0x100034C4` y `0x100034DF`, respectivamente. Sus punteros se guardan en los desplazamientos `0x60`, `0x64`, `0x68` y `0x6C` del objeto escritor. La copia `GamingKeyboardWriter_original.dll` tiene un hash diferente y el XML selecciona `GamingKeyboardWriter.dll`. Esta evidencia PE y de código carece de número de trama.

| Rutina del escritor | Lo que confirma el código |
|---|---|
| `0x10003680` · consulta de identificación | Toma la cabecera `04 05` de `0x1016C18C`, solicita dos páginas, espera acuse y recibe dos informes con `HIDReportIn`. Guarda los 128 bytes en el objeto, suma sus bytes y llama a la rutina de comprobación. Coincide con las tramas 1–12 en las capturas de inicio. |
| `0x10003530` · consulta de comprobación | Envía `04 02`, lee vía `HIDReportIn`, espera estado `01` y copia un entero de cuatro bytes desde el desplazamiento 4. El campo completo es de 32 bits en el software del fabricante. |
| `0x10002D30` · sesión | Toma la cabecera `04 AB` de `0x1016C194`, calcula la transformación de 32 bits del bloque de sesión y compara el resultado con el devuelto por `0x10003530`. |
| `0x100063E0` · escritura por bloques | Las cabeceras en `0x1016C16C`, `0x1016C174`, `0x1016C17C` y `0x1016C184` son `04 11`, `04 13`, `04 15` y `04 17`. Tras el acuse, envía páginas de 64 bytes, acumula su suma y consulta `04 02`. El selector de esta rutina elige entre esas cuatro escrituras. |
| `0x100030E0` · recepción Input | Invoca `HIDReportIn2` con índice 0, longitud de destino 4 y espera de 2.000 ms. Devuelve los dos primeros bytes de datos en dos parámetros de salida. El significado de esos bytes y su relación con Fn siguen pendientes. |

La base `software-original/BattleRoyale/GamingKeyboard.gkdb` se abrió con SQLite en modo inmutable y de solo lectura. `ProfileSummary` incluye `IsActive` y `KeyLightMode`. `KeyLightGeneral` conserva `Direction`, `Frequency`, `Brightness`, `Color1` y `Color2` por modo y perfil. `KeyLightCustomization` asocia `KeyIndex` a `Color`, `KeyCustomization` asocia `KeyIndex` a `Definition`, y `MacroStep` almacena `Name`, `StepIndex` y `Step`. `Bin/GK/Entry.xml`, líneas 9–10 y 269–272, identifica esa base y el plugin `GamingKeyboardPersister.dll`. Está confirmada la capacidad de conservar los datos localmente. Su uso como fuente exclusiva de cada pantalla y durante la reconexión con el configurador abierto requiere observación de ejecución.

## Capturas USB

Se revisaron con TShark las 19 capturas de `captures/` y las 17 temporales de Wireshark. Para el análisis del protocolo se filtraron solicitudes Feature de control con `usb.setup.wValue == 0x0300 && usb.setup.wIndex == 0 && usb.setup.wLength == 64`. Las respuestas GET de 64 bytes se emparejaron por `usb.request_in`. Las temporales carecen de etiquetas de sesión y sus intercambios Feature repiten los patrones de las capturas etiquetadas. Se usaron para buscar intercambios adicionales, sin atribuirles acciones físicas. Se excluyó el contenido de informes de tecleo.

| Acción | Captura y tramas | Hallazgo |
|---|---|---|
| Arranque del configurador | `ozone-inicio.pcapng` y `captura al iniciar el programa.pcapng`, 1–24 de cada una | Tramas 1–4, `04 05` pide dos páginas y recibe acuse. Tramas 5–8, dos GET de datos. Tramas 9–12, consulta de comprobación `04 02`. Tramas 13–24, tres `04 18` con respuesta `04 18 00 01` y resto a cero. Según la observación previa del usuario, el arranque no cambió la iluminación. |
| Arranque tras la prueba Fn | `ozone-fn-inicio.pcapng`, 1–28, 1,30 s | Tres intentos de `04 05` en tramas 1, 5 y 9. Las respuestas 4 y 8 contienen la página de identificación y un eco sin estado de éxito, respectivamente. El tercer intento recibe acuse en 12 y páginas idénticas a las del arranque anterior en 14 y 16. `04 02` devuelve `0x0348` en 20. Dos `04 18` reciben los acuses habituales en 24 y 28. No hay transferencia de configuración RGB en la ventana capturada. El usuario confirmó que el programa no detecta el efecto del teclado al iniciar. La imagen `{8C5B652C-9B29-4B77-B0CF-0F72BE18185F}.png` documenta la vista inicial **Personalizar** con `Profile0`. La imagen muestra la interfaz, sin una observación del efecto físico ni del selector en la pestaña **Iluminación**. |
| Conexión y reconexión USB | `ozone-descriptores.pcapng`, 2, 6, 23–24 y 29–36 | Enumeración, descriptores HID y dos envíos Output de indicadores (`wValue=0x0200`). Cero intercambios Feature de configuración del tamaño e interfaz estudiados. Falta una captura etiquetada de reconexión con el configurador original abierto. |
| Cambio de foco | `captura al tener el programa en primer plano y pasar a otro programa.pcapng`, 1–4 y 5–8 | Dos intercambios `04 18` con el mismo acuse, sin datos de ajustes. |
| Cambio de brillo o efecto en el configurador | `ozone-efecto-espectro-cambio-de-brillo.pcapng`, 19–53 y sucesivos bloques; `ozone-cambios-de-efectos.pcapng`, 19–53 y sucesivos bloques | El host envía tablas de iluminación y obtiene acuses y comprobaciones. Los registros del efecto aparecen en sentido host → teclado. |
| Cambio de brillo o efecto mediante Fn | Sin captura con marcador de acción Fn y confirmación visual | Los barridos archivados corresponden a cambios desde la interfaz, según las anotaciones. Para bus 4, dirección 2, en las 36 capturas hubo cero tramas de cuatro bytes de datos en endpoint `0x82`, la longitud USB del Input de fabricante con ID. Sin una acción Fn controlada, ese resultado no permite evaluar Fn. |
| Abrir la pestaña Iluminación | `captura-iluminacion.pcapng`, tramas 1–12, 5,27 s | Solo tres intercambios Feature en interfaz 0. SET `04 18` en la trama 1 con acuse en la 4, SET `04 19` en la 5 con acuse en la 8 y SET `04 18` en la 9 con acuse en la 12. Las respuestas repiten el opcode, ponen `01` en el byte 3 y dejan a cero el resto. No se observan páginas de datos ni una lectura del efecto activo. La captura no marca el instante exacto del clic. |
| Sesión de colores por tecla | `teclas individuales.pcapng`, tramas 1–236, 42,19 s | Cuatro escrituras `04 13` en tramas 15, 75, 131 y 187, con 18 páginas cada una y `04 F0` en 59, 119, 175 y 231. Las 19 respuestas Feature son acuses o comprobaciones de datos enviados. No aparece `04 F5` ni ninguna página de colores del teclado hacia el host. La captura incluye escrituras y carece de marcadores de las acciones de interfaz. |
| Abrir reasignaciones o macros | Sin captura etiquetada que aísle la apertura de cada pantalla | Pendiente medir el tráfico al entrar en esas pantallas sin aplicar cambios. |

La primera página de `04 05` (trama 6) empieza por `40 30 00 00 45 0C 06 80 02 01 FF FF`. Los offsets 4–9 son VID, PID y revisión en orden little-endian. La segunda página (trama 8) es cero. Los restantes campos de la primera página quedan sin asignar.

## Qué comprueba `04 02`

En las dos capturas de inicio, la respuesta `04 02 00 01 48 03 00 00` (trama 12) coincide con la suma de **las dos páginas recibidas** en las tramas 6 y 8, `840 = 0x0348`. La suma coincide sin escritura de una tabla de configuración en esa secuencia. Es evidencia de que `04 02` puede verificar una transferencia de lectura.

En **50 bloques de iluminación** de las capturas etiquetadas, los bytes 4–7 de la respuesta contienen en little-endian la suma de los 1.152 bytes que el host acaba de enviar. En todos los casos los dos bytes altos son cero. El máximo teórico de un bloque de ese tamaño supera 65.535, pero el corpus de iluminación no permite verificar cómo se trataría una suma mayor. En la tabla se indican también dos colores diferentes con el mismo resultado. Ambos informes contienen el mismo total de canales de color.

| Archivo | Solicitud de bloque | Páginas de datos | SET / GET / respuesta de `04 02` | Resultado |
|---|---|---|---|---|
| `ozone-azul-efecto-movimiento-hacia-la-derecha.pcapng` | 15 | 19–53 impares | 55 / 57 / 58 | `0x7879` |
| `ozone-rodando-verde.pcapng` | 19 | 23–57 impares | 59 / 61 / 62 | `0x7879` |
| `ozone-rodando-rojo.pcapng` | 19 | 23–57 impares | 59 / 61 / 62 | `0x7879` |
| `ozone-efecto-espectro.pcapng` | 15 | 19–53 impares | 55 / 57 / 58 | `0xCE93` |
| `ozone-respiracion-color-rojo.pcapng` | 19 | 23–57 impares | 59 / 61 / 62 | `0xCD48` |

En **50 intercambios después de `04 AB`**, los cuatro bytes de respuesta coinciden con la transformación del bloque de sesión de 64 bytes publicada para Svive. Para reproducir la comprobación offline, se forma un entero de 32 bits con los bytes `(d[12]+d[3]) mod 256`, `(8*d[63]) mod 256`, `(d[6]-d[13]) mod 256` y `d[36] & 0xA5`, en ese orden de mayor a menor peso, y se aplica XOR con `0x54711688`. Ozone transmite el resultado en **little-endian**. Por ejemplo, en `ozone-azul-efecto-movimiento-hacia-la-derecha.pcapng`, el SET de datos de la trama 9 produce `0x1CD9B488`, igual a `88 B4 D9 1C` en la respuesta de trama 14. [Algoritmo publicado en Svive Triton Control](https://github.com/jpn/svive_triton_control#checksums)

La captura posterior `teclas individuales.pcapng` confirma la suma de **32 bits** en iluminación. Los tres primeros bloques tienen 1.152 bytes idénticos y suman `0x77E4` (respuestas 58, 118 y 174). El cuarto cambia 87 entradas LED de `80 00 00 00` a `80 FF FF 00` en las tramas 207–223 impares. Sus 18 páginas (191–225 impares) suman `0x00012536`, y la respuesta 230 lleva `36 25 01 00` en los bytes 4–7. Esto resuelve el desbordamiento de 16 bits que el corpus anterior no cubría. El backend Rust actual compara los 16 bits bajos de esa suma y se mantuvo intacto.

Las respuestas observadas distinguen una comprobación de datos leídos, una de datos escritos y el caso de sesión. El significado de `04 02` fuera de esas secuencias y la persistencia física de perfiles quedan pendientes.

## Comparación de implementaciones

| Proyecto | Evidencia publicada y pertinencia |
|---|---|
| [revenant-rgb](https://github.com/lachyn/revenant-rgb#protocol) | CZC.Gaming Revenant, mismo `0C45:8006`, Feature de 64 bytes en interfaz 0. Documenta escrituras `04 11/13/15/17`, lectura de acuses y suma de datos. Sus perfiles son locales y la secuencia publicada no documenta recuperar la configuración activa. |
| [aukey-km-g15-rgb](https://github.com/ffexis/aukey-km-g15-rgb/blob/master/docs/PROTOCOL.md) | AUKEY KM-G15 `0C45:7666`. Documenta lectura de perfil y de parámetros RGB. Usa HID Output ID 4 en interfaz 1, con tipo de comando en el byte 3 y suma de ocho bits. La primera aparición de `04` representa el ID del informe en ese modelo. |
| [f108-pro](https://github.com/parsiya/f108-pro/blob/main/ai-docs/hid-protocol.md) | AULA/Epomaker F108 Pro `0C45:800A`, Feature de 64 bytes en interfaz 3. Distingue lectura de acuse de consulta de configuración. Su tabla enumera `04 F5` como lectura RGB sin verificar, por lo que queda como pista. |
| [keyboard-driver](https://github.com/srineshr1/keyboard-driver#protocol-notes) | Attack Shark X68HE `3151:502D`, interfaz de configuración `FFFF:0002`. Documenta GET de RGB y perfil activo con su propio encuadre y checksum. Su patrón de comandos no fundamenta una regla par/impar para Ozone. |
| [keyboard-research](https://github.com/Weeabo-Inc/keyboard-research#the-interface-map) | AULA S98Pro cableado `0C45:800A`. Mapea capacidades HID y analiza recursos PE. Su canal Feature está en `MI_03` (`FF13`) y no corrobora comandos Ozone. |
| [svive_triton_control](https://github.com/jpn/svive_triton_control#operations) | Mismo VID/PID, páginas de 64 bytes, lectura de identificación `04 05`, y mismas cabeceras de escritura. Su algoritmo de comprobación de sesión reproduce los resultados Ozone offline. |
| [x85ctl](https://github.com/dlxarl/x85ctl/blob/main/docs/PROTOCOL.md#3-commands) | Attack Shark X85 `0C45:8006`. Su análisis estático del configurador documenta `04 F5` para leer colores por tecla y un caso `04 20` en modelos monocolor. Su tabla RGB se escribe por separado con `04 23`, a diferencia de los 18 informes de `04 13` del Ozone. El VID/PID compartido y esta pista son insuficientes para atribuir esos opcodes al Ozone. |

## Comprobaciones pendientes

### Lectura de la memoria del teclado

`SN32F260.hex` (aportado como firmware del OZSTRIKEBACKSP) se validó offline como Intel HEX. SHA-256 `7c10645220799300cc4a0434c638b65b8c64d6204c3368e53961aedf13757c71`, 27.004 bytes de datos en el intervalo `0x0000–0x77FF`. El descriptor de dispositivo en `0x3E0C` identifica `0C45:6513`, `bcdDevice=0x0103`. El descriptor de interfaz 0 incluye un Feature de 64 bytes sin ID explícito (descriptor en `0x3E1E`, elemento `B1 02` en `0x3E6A`). La interfaz 1 tiene además un canal de fabricante `FF1C:0092` con ID 4 y un endpoint interrupt OUT `0x03` (descriptor de configuración en `0x3EDD`). Es un ejemplo válido de un diseño SONiX con un transporte Feature parecido al del Battle Royale y otras diferencias de interfaz. No se halló en la imagen la constante literal `0x54711688` en little-endian. Esa búsqueda no determina si existe una transformación equivalente ni confirma que comparta comandos de aplicación con el Ozone estudiado. No aplica número de trama a la evidencia de este archivo.

El canal adicional del Strike Back anuncia Input y Output ID 4 con 63 bytes de datos más el ID en su descriptor en `0x3EBC–0x3EDC`. Coincide con la página de uso, usage e ID de la interfaz de configuración documentada para el [AUKEY KM-G15](https://github.com/ffexis/aukey-km-g15-rgb/blob/master/docs/PROTOCOL.md). Es una pista para localizar el manejador HID y sus ramas de lectura en el Strike Back. Las coincidencias aisladas de dos bytes como `04 10` o `04 12` en código y datos de la imagen no identifican opcodes sin una referencia desde ese manejador. La lectura de ajustes en el Strike Back sigue sin confirmación y sus resultados no se pueden trasladar directamente al Battle Royale.

No se localizó un volcado público atribuido al Ozone Battle Royale ni una identificación fiable del microcontrolador de su PCB. `0C45:8006` y `bcdDevice=0x0102` son identificadores USB observados y no identifican por sí solos el encapsulado ni la revisión física. El corpus HID tampoco contiene una operación de descarga de firmware. El [archivo de firmware original de SonixQMK](https://github.com/SonixQMK/Mechanical-Keyboard-Database/tree/main/stockFWs) no mostró una entrada Ozone en el índice consultado.

La lectura física por SWD está documentada para otros teclados SONiX. La lectura directa requiere identificar el chip, confirmar puntos de depuración y comprobar que la protección permite leer la memoria sin modificarla. No se ha comprobado ninguna de estas condiciones en el Ozone. Para la serie SN32F240B, SONiX advierte que desactivar la protección de lectura provoca el borrado masivo de la ROM de usuario. Los métodos comunitarios que recurren al modo de arranque quedan fuera de las restricciones de la investigación. [Proyecto de volcado SonixQMK](https://github.com/SonixQMK/sonix_dumper), [documentación de lectura de OpenOCD](https://openocd.org/doc/html/General-Commands.html#Image-Loading-Commands), [datasheet SONiX SN32F240B](https://www.sonix.com.tw/webapi/fl219873/SN32F248B_V2.4_EN.pdf#page=154)

### Inventario de `Bin/GK`

| DLL | Evidencia estática |
|---|---|
| `GamingKeyboardMain.dll` | `Entry.xml`, líneas 289–300, enlaza el controlador de pantallas con el escritor, la persistencia, las macros y los perfiles. `LightingUI.xml`, línea 2390, registra esta DLL en la pestaña de iluminación. Es el componente relevante para rastrear de dónde obtiene la pantalla sus valores. |
| `GamingKeyboardWriter.dll`, `GamingKeyboardWriter_original.dll` | La versión sin sufijo se carga según `Entry.xml`, línea 190. Una comparación binaria encontró 531 bytes distintos, 526 en `.rsrc` y 5 en las cabeceras PE. Las secciones `.text`, `.rdata`, `.data` y `.reloc` coinciden byte a byte. La copia con sufijo contiene el mismo código de protocolo. |
| `SonixHidDll.dll` | Única de las diez DLL con importaciones PE directas de `HID.DLL` y `SETUPAPI.dll`. Los dos escritores contienen los nombres de sus cuatro funciones de transporte. |
| `GamingKeyboardProfile.dll`, `GamingKeyboardMacro.dll`, `GamingKeyboardPersister.dll` | `Entry.xml`, líneas 134–145 y 268–272, registra las tres capas y enlaza perfiles y macros a la base SQLite del configurador. |
| `GamingKeyboardSkin.dll` | `Skin.xml`, líneas 5–15, registra el plugin de apariencia. |
| `LEDSimulatorMain.dll`, `XLSPack.dll` | Los nombres de tipos y rutas PDB sitúan ambas DLL en el simulador LED. `LightingAdvUI.xml`, línea 2745, registra `XLSPack.dll` en la interfaz avanzada. La configuración de este producto establece `SupportLEDSimulator=0` en `Bin/Entry.xml`, línea 36. |

El inventario identifica componentes PE32 de Windows. La inspección de importaciones y registros no identifica una copia del firmware ni una nueva consulta de ajustes. No aplica número de trama a esta evidencia estática.

El usuario confirmó que `software-original` contiene los archivos que deja el instalador original y que la página oficial no ofrece firmware. En el árbol instalado no apareció un archivo separado de firmware. Se inspeccionaron los tipos de recursos PE de las 25 DLL y los tres ejecutables. No había recursos `RT_RCDATA` ni tipos personalizados. El único contenido posterior a las secciones PE eran 16.139 bytes de `uninst.exe` con cabecera `NullsoftInst`. `Bin/GK/LightingEffect.db` contiene nombres de efectos como `Breath`, `Spectrum` y `Wave_RtoL`. `LightingAdvUI.xml`, línea 2613, lo referencia como `EffectDBFile`. Esta revisión no identificó una imagen de firmware en los archivos disponibles. No cubre exhaustivamente datos compilados dentro de las secciones ordinarias de los binarios. No aplica número de trama.

### Origen del efecto mostrado en Iluminación

Ghidra y las tablas virtuales PE de `GamingKeyboardMain.dll` (`0159e8df7d49b2cc3ff9b1b61f3c1a0f8812dd94432bbcc5f43a13aee223687e`, SHA-256) y `GamingKeyboardProfile.dll` permiten seguir la inicialización de la vista. `LightingUI.xml`, líneas 2389–2402, registra el evento de la pestaña con las interfaces de perfiles y del escritor.

| Ruta | Evidencia |
|---|---|
| Inicialización del panel | La tabla virtual de `C_EventListenerLightingUI` en `0x1018D81C` incluye `0x10015680`. Esa rutina llama a `0x10016D10`, que obtiene la lista de perfiles a través de la interfaz del objeto, selecciona el perfil activo y pasa el índice de modo a las rutinas de la vista. |
| Resolución del perfil activo | En `GamingKeyboardProfile.dll`, la llamada `C_PbUserProfileFacade+0x24` (`0x1000A140`) devuelve la lista residente en el objeto. `C_UserProfileList+0x10` (`0x10011A50`) recorre sus elementos y selecciona el que tiene el indicador activo. `C_UserProfile+0x1C` (`0x1000B0B0`) devuelve la cabecera del perfil en memoria. |
| Efecto y ajustes de la vista | `0x10019520` vuelve a obtener el perfil activo y lee su índice de efecto. `0x10018A50` consulta el registro de parámetros correspondiente en el objeto de perfil y actualiza controles del panel. Esta ruta es coherente con `ProfileSummary.KeyLightMode` y los registros de iluminación en la base local. |

La ruta analizada obtiene el efecto mostrado del perfil residente en el configurador. La observación de ejecución coincide con `ozone-fn-inicio.pcapng`, tramas 1–28, y `captura-iluminacion.pcapng`, tramas 1–12. La inspección de estas rutas de la GUI no determina si el firmware admite una consulta que el configurador no utiliza.

`Bin/GamingForceLEDSyncer.dll` es un plugin PE32 del configurador. `Bin/Entry.xml`, líneas 143–150, lo conecta a `GK::I_PbUserProfileFacade`, `GK::I_PbGamingKeyboardWriter` y a sus equivalentes de ratón. En las líneas 24 y 30–35 se configura la sincronización de Respiración, Espectro y Estático, con la categoría de teclado para este producto. La tabla PE carece de importaciones directas de Sonix, HID y SetupAPI. Ghidra confirma que la rutina `0x100018E0` identifica por nombre las interfaces del plugin `GamingKeyboard` y guarda los punteros a perfiles y escritor en `this+0x5C` y `this+0x64`. Esto confirma el enlace con el configurador. La inspección de esa rutina no identifica una consulta de ajustes al teclado y deja abierta la semántica de llamadas virtuales desde otras rutinas.

`software-original/BattleRoyale/RecoverSetting/GK/GamingKeyboard.gkdb` es la base SQLite de ajustes de fábrica del configurador. Su cabecera es `SQLite format 3`, contiene tres perfiles y supera `PRAGMA integrity_check` en modo inmutable. La tabla `FWMacroSummary` contiene 100 filas con columnas `Index` y `Name`. `Bin/GK/Entry.xml`, líneas 9–10, la referencia como `DefaultDBFile` y señala el `GamingKeyboard.gkdb` de la raíz como `DBFile`. Esta evidencia corresponde a archivos locales y carece de número de trama.

El usuario informó de que al subir el brillo o cambiar el efecto mediante Fn no se capturó tráfico. La observación respalda que ambos cambios se procesan dentro del teclado sin una notificación USB visible en esa prueba. No se aportó archivo ni número de trama. Sigue abierta la posibilidad de consultar el estado después del cambio.

Frida no estaba disponible como ejecutable ni como módulo Python, y el índice accesible a `pip download` no ofreció una distribución. La inspección dinámica queda pendiente. Requiere una sesión controlada del configurador original y registrar solo llamadas de configuración y metadatos de informes del dispositivo objetivo. Para resolver Fn hacen falta ventanas separadas de brillo y efecto, con la hora de cada acción y confirmación visual del antes y el después. Una notificación Input de tres bytes solo acredita detección de cambio si se correlaciona repetidamente con Fn. Para afirmar lectura de un valor, los datos deben distinguir al menos dos estados físicos sin reenviar la configuración.

El criterio para una herramienta Rust de diagnóstico independiente es identificar una consulta de ajustes en el binario o en tráfico Ozone, junto con interfaz, tipo de informe, longitud y respuesta prevista. `04 05` ya estaba capturado como parte del arranque y permite confirmar la identidad del dispositivo. No se encontró una consulta de ajustes Ozone con evidencia suficiente para implementar o probar. Esta fase se limitó a enumeración PnP, fuentes públicas, binarios, SQLite y capturas existentes.

# Ozone Battle Royale

[English](README.md) · Español

Configurador de escritorio no oficial para el teclado Ozone Battle Royale, escrito en Rust. Permite editar la iluminación global o por tecla, previsualizar efectos y guardar perfiles locales. El modo simulado permite explorar la interfaz sin conectar el teclado.

## Capturas

![Vista previa de iluminación con una onda horizontal multicolor](screenshots/lighting-es.png)

![Editor de iluminación por tecla con las cuatro flechas seleccionadas](screenshots/per-key-lighting-es.png)

[Pantalla de ajustes](screenshots/settings-es.png)

## Compilar y ejecutar en Windows 11

Instala Rust con la cadena de herramientas MSVC y las herramientas de compilación de C++ con el SDK de Windows. Ejecuta los comandos desde la raíz del repositorio. La primera compilación puede descargar dependencias.

```cmd
cargo build --locked -p ozone-desktop
cargo run --offline --locked -p ozone-desktop -- --simulate
```

Para usar el teclado conectado por USB, ejecuta `cargo run --locked -p ozone-desktop`. El botón **Aplicar** envía la configuración al dispositivo.

Para generar `target\release\ozone-desktop.exe`, ejecuta `cargo build --release --locked -p ozone-desktop`.

## Código y documentación

- `ozone-desktop` contiene la interfaz GPUI, el simulador y la gestión de perfiles.
- `ozone-keyboard` gestiona las transacciones y el transporte HID en Windows.
- `ozone-protocol` codifica los informes de iluminación y los controles.
- [Investigación sobre la lectura de la configuración](READBACK_RESEARCH.es.md)

## Créditos

La lógica que determina qué comandos e informes HID se envían al teclado se basa en el protocolo que lachyn obtuvo mediante ingeniería inversa del CZC.Gaming Revenant. [Protocolo de revenant-rgb](https://github.com/lachyn/revenant-rgb#protocol)

Este proyecto se desarrolló con la ayuda de ChatGPT 6.2 Sun.

El proyecto se distribuye bajo la [licencia MIT](LICENSE). La licencia original de revenant-rgb figura en los [avisos de terceros](THIRD_PARTY_NOTICES).

## Pruebas sin teclado

Con las dependencias en caché, ejecuta las pruebas del espacio de trabajo sin conexión.

```cmd
cargo test --offline --locked --workspace
```

## Publicar una versión

Cuando el workflow esté en la rama predeterminada, abre **Actions → Windows release → Run workflow**. Elige la rama, escribe una versión como `v0.1.0` en **release_tag** e inicia la ejecución. El workflow prueba y compila el commit seleccionado, crea la etiqueta si hace falta y publica `ozone-desktop-windows-x64.zip` en GitHub Releases.

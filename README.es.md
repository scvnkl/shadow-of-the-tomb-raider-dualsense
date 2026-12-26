# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Descargar para Windows · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

TombPad ofrece controles DualSense, iconos de PlayStation, vibración y gatillos adaptativos en Windows. Lee el DualSense directamente y presenta un DualShock 4 virtual al juego. El inicio automático usa **Epic Games**. La carpeta del juego permanece intacta.

## Primeros pasos

1. Descarga **TombPad-Windows.zip**, haz clic derecho y elige **Extraer todo**. Mantén la DLL incluida junto a TombPad.exe.
2. Conecta el DualSense por Bluetooth o USB. Cierra otros programas de asignación de botones, como DS4Windows o DSX.
3. Haz doble clic en **TombPad.exe**. Se conecta al juego abierto o lo inicia desde Epic. Deja la ventana abierta. Si usas otra tienda, abre primero el juego o usa `--wait` y luego inícialo manualmente.

**Solo la primera vez.** El control completo requiere el controlador [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). Si ya está instalado, omite este paso. Si falla la conexión, TombPad ofrece abrir la página oficial. El controlador ya no recibe mantenimiento y su instalación requiere permisos de administrador. Si decides instalarlo, descarga el instalador de **Assets**, reinicia el equipo si se solicita y vuelve a abrir TombPad. El controlador no se incluye ni se instala automáticamente.

## Gatillos adaptativos

Mantén pulsado **L2** para apuntar. Suelta **L1** y usa la cruceta para elegir el perfil de R2.

| ↑ Arco | ↓ Pistola | ← Escopeta | → Fusil |
| --- | --- | --- | --- |
| Tensión creciente | Recorrido corto | Mayor resistencia | Pulsaciones |

Navegar por los menús también puede cambiar el perfil. Al volver al juego, pulsa de nuevo la dirección deseada. Los efectos dependen de tus pulsaciones. TombPad desconoce la munición, los impactos y el arma equipada.

## Ayuda y desinstalación

- Si se duplican las pulsaciones, cierra otros programas de mando y desactiva Steam Input para este juego si corresponde. Si el juego ya reconoce el mando por USB, prueba **solo efectos** sin ViGEmBus.
- Abre la terminal en la carpeta extraída y ejecuta `.\TombPad.exe --menu`. Elige **2** para esperar al juego, **3** para probar los gatillos, **4** para jugar sin resistencia, **5** para usar solo los efectos o **6** para restablecer los gatillos.
- Para desinstalar, sal con **Ctrl+C** y elimina la carpeta de TombPad. Desinstala ViGEmBus desde Configuración de Windows solo si ninguna otra aplicación lo usa.

Utilidad no oficial para Windows, sin firma digital. Probada por Bluetooth con un DualSense estándar, ViGEmBus 1.17.333.0 y Epic Definitive Edition 492.0_64. No se han probado otras tiendas ni la conexión USB. No incluye archivos del juego.

[Compilar desde el código fuente (en inglés)](README.md#build-from-source)

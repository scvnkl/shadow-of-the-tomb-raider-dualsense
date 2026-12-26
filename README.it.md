# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Scarica per Windows · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

TombPad offre comandi DualSense, icone PlayStation, vibrazione e grilletti adattivi su Windows. Legge direttamente il DualSense e presenta al gioco un DualShock 4 virtuale. L’avvio automatico avviene tramite **Epic Games**. La cartella del gioco rimane intatta.

## Primo avvio

1. Scarica **TombPad-Windows.zip**, fai clic destro e scegli **Estrai tutto**. Lascia la DLL inclusa accanto a TombPad.exe.
2. Collega il DualSense tramite Bluetooth o USB. Chiudi gli altri programmi di configurazione del controller come DS4Windows o DSX.
3. Fai doppio clic su **TombPad.exe**. Si collega al gioco già aperto o lo avvia tramite Epic. Lascia aperta la finestra. Per altri negozi, avvia prima il gioco oppure usa `--wait` e poi avvialo manualmente.

**Solo al primo avvio.** Per tutti i comandi serve il driver [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). Se è già installato, salta questo passaggio. Se la connessione fallisce, TombPad propone di aprire la pagina ufficiale. Il driver non è più mantenuto e l’installazione richiede i privilegi di amministratore. Se decidi di usarlo, scarica il programma di installazione da **Assets**, eseguilo, riavvia il PC se richiesto e riapri TombPad. Il driver non viene incluso né installato automaticamente.

## Grilletti adattivi

Tieni premuto **L2** per mirare. Rilascia **L1** e scegli il profilo di R2 con la croce direzionale.

| ↑ Arco | ↓ Pistola | ← Fucile a pompa | → Fucile d’assalto |
| --- | --- | --- | --- |
| Tensione crescente | Corsa breve | Resistenza elevata | Impulsi |

Anche la navigazione nei menu può cambiare il profilo. Tornando in gioco, premi di nuovo la direzione desiderata. Gli effetti dipendono dai comandi. TombPad non rileva le munizioni, i colpi a segno o l’arma equipaggiata.

## Assistenza e disinstallazione

- Se i comandi si duplicano, chiudi gli altri programmi per controller e disattiva Steam Input per questo gioco, se applicabile. Se il gioco riconosce già il controller via USB, prova **solo effetti** senza ViGEmBus.
- Apri il terminale nella cartella estratta ed esegui `.\TombPad.exe --menu`. Scegli **2** per attendere il gioco, **3** per provare i grilletti, **4** per giocare senza resistenza, **5** per i soli effetti o **6** per ripristinare i grilletti.
- Per disinstallare, esci con **Ctrl+C** ed elimina la cartella di TombPad. Disinstalla ViGEmBus dalle impostazioni di Windows solo se nessun’altra app lo usa.

Utilità non ufficiale per Windows, priva di firma digitale. Testata via Bluetooth con DualSense standard, ViGEmBus 1.17.333.0 ed Epic Definitive Edition 492.0_64. Altri negozi e collegamento USB non testati. Non include file del gioco.

[Compilazione dai sorgenti (in inglese)](README.md#build-from-source)

# TombPad · Shadow of the Tomb Raider

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · **Polski** · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Pobierz dla systemu Windows · TombPad-Windows.zip](https://github.com/scvnkl/shadow-of-the-tomb-raider-dualsense/releases/latest/download/TombPad-Windows.zip)**

TombPad zapewnia obsługę kontrolera DualSense w systemie Windows, ikony PlayStation, wibracje i adaptacyjne spusty. Odczytuje dane bezpośrednio z DualSense, a gra widzi wirtualny kontroler DualShock 4. Automatyczny start odbywa się przez **Epic Games**. Folder gry pozostaje bez zmian.

## Pierwsze uruchomienie

1. Pobierz **TombPad-Windows.zip**, kliknij archiwum prawym przyciskiem myszy i wybierz **Wyodrębnij wszystkie**. Zostaw dołączony plik DLL obok TombPad.exe.
2. Podłącz DualSense przez Bluetooth lub USB. Zamknij inne narzędzia do mapowania przycisków, np. DS4Windows lub DSX.
3. Kliknij dwukrotnie **TombPad.exe**. Program połączy się z działającą grą lub uruchomi ją przez Epic. Zostaw okno otwarte. W przypadku innego sklepu najpierw uruchom grę lub użyj `--wait`, a następnie uruchom grę ręcznie.

**Tylko za pierwszym razem.** Pełna obsługa wymaga sterownika [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0). Jeśli jest już zainstalowany, pomiń ten krok. Gdy połączenie się nie uda, TombPad zaproponuje otwarcie oficjalnej strony. Wsparcie sterownika zakończono, a instalacja wymaga uprawnień administratora. Jeśli chcesz go używać, pobierz instalator z sekcji **Assets**, uruchom go, w razie potrzeby uruchom ponownie komputer i otwórz TombPad. Program nie zawiera sterownika ani nie instaluje go automatycznie.

## Adaptacyjne spusty

Przytrzymaj **L2**, aby celować. Puść **L1** i wybierz profil R2 za pomocą przycisków kierunkowych.

| ↑ Łuk | ↓ Pistolet | ← Strzelba | → Karabin |
| --- | --- | --- | --- |
| Rosnące napięcie | Krótki skok | Duży opór | Pulsowanie |

Poruszanie się po menu też może zmienić profil. Po powrocie do gry ponownie naciśnij wybrany kierunek. Efekty zależą od naciśnięć. TombPad nie wykrywa zapasu amunicji, trafień ani wybranej broni.

## Pomoc i odinstalowanie

- Jeśli gra rejestruje każde naciśnięcie dwa razy, zamknij inne programy do obsługi kontrolera i wyłącz Steam Input dla tej gry, jeśli go używasz. Gdy gra sama rozpoznaje kontroler przez USB, wypróbuj tryb **tylko efekty** bez ViGEmBus.
- Otwórz terminal w rozpakowanym folderze i uruchom `.\TombPad.exe --menu`. Wybierz **2**, aby poczekać na grę, **3**, aby przetestować spusty, **4**, aby grać bez oporu, **5**, aby włączyć tylko efekty, lub **6**, aby zresetować spusty.
- Aby usunąć TombPad, zakończ program skrótem **Ctrl+C** i usuń jego folder. Odinstaluj ViGEmBus w ustawieniach systemu Windows tylko wtedy, gdy żadna inna aplikacja z niego nie korzysta.

Nieoficjalny program dla systemu Windows bez podpisu cyfrowego. Sprawdzono przez Bluetooth ze standardowym DualSense, ViGEmBus 1.17.333.0 i Epic Definitive Edition 492.0_64. Nie testowano innych sklepów ani połączenia USB. Pakiet nie zawiera plików gry.

[Kompilacja ze źródeł (po angielsku)](README.md#build-from-source)

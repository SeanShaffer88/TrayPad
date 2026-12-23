<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · **Polski** · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

![Okno TrayPad 1.5.0 z czarnym edytorem, czerwonymi paskami i przyciskami kart](../traypad-1.5.0-screenshot.png)

**Notatnik w obszarze powiadomień Windows 11 x64.**

Czarny edytor AMOLED, konfigurowalne paski akcentu i karty bez etykiet. TrayPad działa lokalnie, bez telemetrii i bez konieczności połączenia z Internetem.

> Skrócony przewodnik przetłumaczony maszynowo, oczekuje na weryfikację. Tłumaczenia dokumentacji nie oznaczają zlokalizowanego interfejsu aplikacji. Pełna instrukcja pozostaje po angielsku.

## Pobieranie i instalacja

Wybierz najnowsze wydanie stabilne. Ten przewodnik opisuje TrayPad 1.5.0.

[Najnowsze stabilne](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Windows Setup](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [Samodzielny ZIP](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [Sumy SHA-256](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

Pobieraj tylko z oficjalnej publikacji GitHub i porównaj SHA-256 z opublikowaną sumą. Setup zawiera pakiet podpisany przez AppWrap, nie podpisany Windows Authenticode. Nie omijaj automatycznie ostrzeżeń; przerwij, jeśli nie można zweryfikować źródła lub pliku. Zgodna suma potwierdza integralność, nie niezależnie wydawcę.

Setup instaluje program dla bieżącego konta. Start przy logowaniu jest opcjonalny, domyślnie wyłączony; po włączeniu TrayPad startuje ukryty w zasobniku. Możesz też rozpakować ZIP i uruchomić `TrayPad.exe` bez instalacji. Oba warianty zapisują dane w `%APPDATA%\TrayPad\`; ZIP nie przechowuje odrębnego profilu obok programu.

## Szybkie użycie

- Kliknij ikonę powiadomień, aby pokazać/ukryć; prawy klik dla Always On Top lub Exit TrayPad.
- Okno zakotwiczone w prawym dolnym rogu obszaru roboczego. Przeciągnij górny pasek dla wysokości, lewy dla szerokości. Dwuklik u góry zwija/przywraca, prawy klik wybiera kolor. Apply zapisuje, Cancel przywraca.
- + dodaje kartę; dwuklik przełącza tekst/edytowalny Markdown. Biała kropka wskazuje Markdown, bez pełnego renderera. Środkowy klik zamyka; strzałka obok + przywraca trzy ostatnie, także po restarcie.
- X lub Esc zapisuje i ukrywa; przy braku ikony minimalizuje. Exit TrayPad zamyka normalnie. Tekst jest zapisywany podczas wpisywania.

**Skróty**

- Zaznacz wszystko / rozmiar / przywróć: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- Dodaj / przełącz kartę / przywróć: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- Zwiń / kolor / rozmiar (lewy Alt): `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## Aktualizacja i bezpieczeństwo notatek

Zweryfikowana zgodna aktualizacja pokazuje tylko postęp, zachowuje ustawienia skrótów/startu i normalnie zamyka program w celu zapisania notatek. Uruchamia ponownie tylko wcześniej uruchomiony program w poprzednim stanie widocznym lub ukrytym; zamknięty pozostaje zamknięty. Niezgodne instalacje wymagają sprawdzenia. W razie błędu przed zapisem Setup może ponownie otworzyć poprzednią zweryfikowaną aplikację; nie wymuszaj zamknięcia ani nie zakładaj sukcesu aktualizacji.

Odinstalowanie w Zainstalowane aplikacje zachowuje notatki i preferencje, także zamknięte karty. Zrób kopię `%APPDATA%\TrayPad\` przed powrotem do wcześniejszej wersji; stare pliki wykonywalne nie obsługują spisu v3. Zablokowana lub nieczytelna notatka nie zostanie nadpisana. W razie błędu zapisu skopiuj zmiany lub zwolnij blokadę i spróbuj ponownie klawiszem Esc.

Natywne testy 1.5.0 sprawdziły stany widoczny/ukryty/zamknięty, przykładowe notatki i skróty. W kwalifikowanych przypadkach nie zaobserwowano okien terminala, ale nie gwarantuje to wszystkich ustawień Windows. Fizyczne monitory o różnym DPI wymagają osobnego sprawdzenia.

[Pełna instrukcja (angielski)](../../README.md) · [Instalacja i aktualizacja](../../README.md#install-or-run-without-setup) · [Dane lokalne](../../README.md#local-data) · [Historia zmian](../../CHANGELOG.md) · [Licencja MIT](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->

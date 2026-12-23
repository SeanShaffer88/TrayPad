<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

![Finestra TrayPad 1.5.0 con editor nero, bordi rossi e pulsanti delle schede](../traypad-1.5.0-screenshot.png)

**Un blocco note nell'area di notifica di Windows 11 x64.**

Editor nero AMOLED, bordi di accento personalizzabili e schede senza etichette. TrayPad funziona in locale, senza telemetria né connessione Internet necessaria.

> Guida rapida tradotta automaticamente e in attesa di revisione. Le traduzioni dei documenti non implicano un'interfaccia localizzata. Il manuale dettagliato in inglese resta il riferimento.

## Scaricare e installare

Usa l'ultima versione stabile. Questa guida descrive TrayPad 1.5.0.

[Ultima stabile](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Setup Windows](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [ZIP autonomo](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [Hash SHA-256](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

Scarica solo dalla pubblicazione ufficiale GitHub e confronta lo SHA-256 con quello pubblicato. Setup contiene un payload firmato AppWrap, non firmato con Windows Authenticode. Non ignorare automaticamente gli avvisi; se non puoi verificare la fonte o il file, fermati. Un hash corrispondente verifica l'integrità, non il produttore in modo indipendente.

Setup installa per l'utente corrente. L'avvio all'accesso è facoltativo, disattivato per impostazione predefinita; se attivato, TrayPad parte nell'area di notifica con l'editor nascosto. In alternativa estrai lo ZIP e avvia `TrayPad.exe` senza installazione. Entrambi salvano in `%APPDATA%\TrayPad\`; lo ZIP non ha un profilo separato accanto all'eseguibile.

## Uso rapido

- Clic sull'icona di notifica per mostrare/nascondere; clic destro per Always On Top o Exit TrayPad.
- La finestra è ancorata in basso a destra nell'area utile. Trascina la striscia superiore per l'altezza, sinistra per la larghezza. Doppio clic in alto per arrotolare/ripristinare; clic destro per colori. Apply salva, Cancel ripristina.
- + crea una scheda; doppio clic alterna testo/Markdown modificabile. Un punto bianco distingue Markdown, che non è un renderer completo. Clic centrale chiude; freccia accanto a + ripristina le ultime tre schede anche al riavvio.
- X o Esc salva e nasconde; se l'icona non è disponibile, minimizza. Exit TrayPad chiude normalmente. Il testo viene salvato durante la digitazione.

**Scorciatoie**

- Seleziona tutto / dimensione / ripristina: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- Aggiungi / cambia scheda / ripristina: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- Arrotola / colore / dimensione (Alt sinistro): `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## Aggiornamento e sicurezza delle note

Un aggiornamento compatibile verificato mostra solo l'avanzamento, ricorda le scelte di collegamenti/avvio e chiude normalmente l'app per consentire il salvataggio. Riavvia l'app solo se prima era in esecuzione, nello stato visibile o nascosto precedente; se era chiusa, resta chiusa. Le installazioni incompatibili richiedono una revisione. In caso di errore prima della scrittura Setup può riaprire l'app precedente verificata; non forzare la chiusura e non presumere che sia aggiornato.

La rimozione da App installate conserva note e preferenze, anche schede chiuse. Fai il backup di `%APPDATA%\TrayPad\` prima di un downgrade: i vecchi eseguibili non leggono l'inventario v3. Una nota bloccata o illeggibile non viene sostituita. Se il salvataggio fallisce, copia le modifiche o sblocca il file e premi Esc per riprovare.

I test nativi 1.5.0 hanno verificato stati visibile/nascosto/chiuso, note sintetiche e collegamenti. Nessuna finestra terminale osservata nei casi qualificati; non è una garanzia per ogni configurazione. Monitor fisici con DPI diversi richiedono test separati.

[Manuale completo (inglese)](../../README.md) · [Installazione e aggiornamento](../../README.md#install-or-run-without-setup) · [Dati locali](../../README.md#local-data) · [Cronologia](../../CHANGELOG.md) · [Licenza MIT](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->

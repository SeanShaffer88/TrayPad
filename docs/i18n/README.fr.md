<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

![Fenêtre TrayPad 1.5.0 avec éditeur noir, bordures rouges et boutons d'onglet](../traypad-1.5.0-screenshot.png)

**Un bloc-notes dans la zone de notification de Windows 11 x64.**

Éditeur noir AMOLED, bordures personnalisables et onglets sans libellé. TrayPad fonctionne localement, sans télémétrie ni connexion Internet nécessaire.

> Guide rapide traduit automatiquement, en attente de révision. Les traductions de cette documentation n'impliquent pas une interface localisée. Le manuel détaillé en anglais reste la référence.

## Télécharger et installer

Utilisez la dernière version stable. Ce guide décrit TrayPad 1.5.0.

[Dernière stable](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Setup Windows](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [ZIP autonome](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [Sommes SHA-256](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

Téléchargez uniquement depuis la publication officielle GitHub et vérifiez le SHA-256 publié. Setup contient une charge signée AppWrap, non signée Authenticode Windows. Ne contournez pas automatiquement les avertissements ; si vous ne pouvez vérifier la source ou le fichier, arrêtez-vous. Un hash identique vérifie l'intégrité, pas indépendamment l'éditeur.

Setup installe pour le compte courant. Le lancement à la connexion est facultatif, décoché par défaut ; une fois activé, TrayPad démarre dans la zone de notification avec l'éditeur masqué. Vous pouvez aussi extraire le ZIP et lancer `TrayPad.exe` sans installation. Les deux utilisent `%APPDATA%\TrayPad\` ; le ZIP ne conserve pas un profil indépendant à côté de l'exécutable.

## Utilisation rapide

- Cliquez sur l'icône de notification pour afficher/masquer ; clic droit pour Always On Top ou Exit TrayPad.
- Fenêtre ancrée en bas à droite de la zone utile. Faites glisser la bordure haute pour la hauteur, la gauche pour la largeur. Double-clic sur le haut pour replier/restaurer, clic droit pour choisir la couleur. Apply enregistre, Cancel restaure.
- Cliquez sur + pour un onglet, double-cliquez pour texte/Markdown éditable. Le point blanc distingue Markdown, qui n'est pas un moteur Markdown complet. Clic milieu pour fermer ; la flèche près de + restaure les trois derniers onglets, même après redémarrage.
- X ou Esc enregistre et masque ; si l'icône est indisponible, la fenêtre se minimise. Exit TrayPad ferme normalement. Le texte est enregistré pendant la saisie.

**Raccourcis**

- Sélection / zoom / rétablir: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- Ajouter / changer d'onglets / restaurer: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- Replier / couleur / taille (Alt gauche): `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## Mise à jour et protection des notes

Une mise à jour compatible vérifiée affiche uniquement la progression et mémorise les choix de raccourcis/démarrage. TrayPad peut enregistrer avant une fermeture normale, puis se rouvre dans son état visible ou masqué précédent s'il était en cours d'exécution ; s'il était fermé, il reste fermé. Les installations incompatibles nécessitent un examen. En cas d'échec avant écriture, Setup peut rouvrir l'ancienne application vérifiée ; ne forcez pas l'arrêt et ne supposez pas la mise à jour réussie.

La désinstallation depuis Applications installées conserve notes et préférences, y compris onglets fermés. Sauvegardez `%APPDATA%\TrayPad\` avant un retour à une version ancienne : les anciens exécutables ne lisent pas l'inventaire v3. Si une note est verrouillée ou illisible, TrayPad ne la remplace pas. Si l'enregistrement échoue, copiez vos modifications ou libérez le verrou et appuyez sur Esc.

Les tests natifs 1.5.0 ont vérifié les états visible/masqué/fermé, la conservation de notes synthétiques et raccourcis. Aucun terminal n'a été observé dans les cas qualifiés, sans garantie pour toutes les configurations. Les écrans physiques à DPI différents nécessitent une vérification séparée.

[Manuel complet (anglais)](../../README.md) · [Installation et mise à jour](../../README.md#install-or-run-without-setup) · [Données locales](../../README.md#local-data) · [Historique](../../CHANGELOG.md) · [Licence MIT](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->

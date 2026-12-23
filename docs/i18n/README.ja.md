<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · **日本語** · [简体中文](README.zh-Hans.md)

</div>

![黒いエディター、赤い帯、タブボタンを備えた TrayPad 1.5.0 の画面](../traypad-1.5.0-screenshot.png)

**Windows 11 x64 の通知領域に常駐するメモ帳。**

AMOLED 向けの黒いエディター、変更可能なアクセント帯、ラベルのないタブを備えています。TrayPad はローカル動作で、テレメトリーやインターネット接続は不要です。

> 機械翻訳によるクイックガイドで、レビュー待ちです。文書の翻訳はアプリの UI が翻訳済みであることを意味しません。詳細な英語マニュアルが正式な参照先です。

## ダウンロードとインストール

最新の安定版をご使用ください。このガイドは TrayPad 1.5.0 を対象とします。

[最新安定版](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Windows Setup](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [スタンドアロン ZIP](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [SHA-256 一覧](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

公式 GitHub リリースからのみダウンロードし、公開された SHA-256 と比較してください。Setup は AppWrap 署名付きペイロードを含みますが、Windows Authenticode 署名はありません。警告を自動的に回避せず、配布元やファイルを確認できない場合は中止します。ハッシュの一致はファイルの整合性を確認するもので、発行者の身元を独立して認証するものではありません。

Setup は現在のアカウント向けにインストールします。ログイン時の起動は任意で初期状態はオフです。有効にするとエディターを隠した状態で通知領域に起動します。ZIP を展開して `TrayPad.exe` をインストールせずに実行することもできます。どちらも `%APPDATA%\TrayPad\` に保存するため、ZIP は実行ファイルの横に独立したプロファイルを保持しません。

## クイックスタート

- 通知領域アイコンをクリックして表示/非表示。右クリックで Always On Top または Exit TrayPad。
- 画面の使用可能領域の右下に固定されます。上の帯で高さ、左の帯で幅を調整。上部をダブルクリックで折りたたみ/復元、右クリックで色を変更。Apply で保存、Cancel で復元。
- + でタブ追加、ダブルクリックでプレーンテキストと編集可能な Markdown を切り替え。白い点が Markdown を示しますが、完全なレンダラーではありません。中クリックで閉じ、+ の横の矢印で最後の 3 タブを再起動後も復元できます。
- X または Esc で保存・非表示。通知アイコンが利用できなければ最小化。Exit TrayPad は通常終了。入力中に保存されます。

**ショートカット**

- 全選択 / 文字サイズ / リセット: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- タブ追加 / 切替 / 復元: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- 折りたたみ / 色 / サイズ（左 Alt）: `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## 更新とデータ保護

検証済み互換アップグレードは進行状況のみ表示し、ショートカット/ログイン設定を保持し、通常終了で保存します。実行中だった場合のみ以前の表示/非表示状態で再起動します。終了していた場合は起動しません。非互換インストールは確認が必要です。書き込み前の失敗時には検証済み旧版を再度開くことがあります。強制終了せず、更新成功と決めつけないでください。

「インストールされているアプリ」からアンインストールしても閉じたタブを含むメモや設定は保持されます。ダウングレード前に `%APPDATA%\TrayPad\` をバックアップしてください。古い実行ファイルは v3 のタブ一覧を読み取れません。ロックされた、または読めないメモを置換しません。保存エラー時は変更をコピーするかロックを解除して Esc で再試行します。

1.5.0 のネイティブ試験で表示/非表示/終了、合成テスト用メモ、ショートカットの保持を確認しました。検証済み条件では端末ウィンドウを観測しませんでしたが、すべての Windows 構成を保証するものではありません。物理モニターの異なる DPI は別途検証が必要です。

[完全マニュアル（英語）](../../README.md) · [インストールと更新](../../README.md#install-or-run-without-setup) · [ローカルデータ](../../README.md#local-data) · [変更履歴](../../CHANGELOG.md) · [MIT ライセンス](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->

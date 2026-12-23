<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Português (Brasil)** · [Polski](README.pl.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

![Janela TrayPad 1.5.0 com editor preto, faixas vermelhas e botões de aba](../traypad-1.5.0-screenshot.png)

**Um bloco de notas na área de notificação do Windows 11 x64.**

Editor preto AMOLED, faixas de destaque personalizáveis e abas sem rótulo. TrayPad funciona localmente, sem telemetria ou necessidade de conexão com a Internet.

> Guia rápido traduzido automaticamente, aguardando revisão. Traduções da documentação não implicam uma interface localizada. O manual detalhado em inglês é a referência.

## Baixar e instalar

Use a versão estável mais recente. Este guia descreve TrayPad 1.5.0.

[Última estável](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Setup Windows](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [ZIP independente](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [Hashes SHA-256](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

Baixe somente da publicação oficial do GitHub e compare o SHA-256 com o publicado. Setup tem uma carga assinada pelo AppWrap, não por Windows Authenticode. Não ignore alertas automaticamente; se não conseguir verificar a fonte ou o arquivo, pare. A correspondência do hash indica integridade, não autentica de forma independente o editor.

Setup instala para a conta atual. Iniciar ao entrar é opcional, desmarcado por padrão; se ativado, inicia na bandeja com o editor oculto. Também é possível extrair o ZIP e executar `TrayPad.exe` sem instalação. Ambos salvam em `%APPDATA%\TrayPad\`; o ZIP não mantém um perfil próprio ao lado do executável.

## Uso rápido

- Clique no ícone da área de notificação para exibir/ocultar; clique direito para Always On Top ou Exit TrayPad.
- Janela ancorada no canto inferior direito da área útil. Arraste a faixa superior para altura, a esquerda para largura. Duplo clique no topo para recolher/restaurar, clique direito para escolher a cor. Apply salva, Cancel restaura.
- + cria uma aba; duplo clique alterna texto e Markdown editável. Ponto branco indica Markdown, não um renderizador completo. Clique do meio fecha; seta ao lado de + restaura as últimas três abas, mesmo após reiniciar.
- X ou Esc salva e oculta; se o ícone estiver indisponível, minimiza. Exit TrayPad fecha normalmente. O texto é salvo enquanto você digita.

**Atalhos**

- Selecionar tudo / tamanho / redefinir: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- Adicionar / trocar abas / restaurar: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- Recolher / cor / tamanho (Alt esquerdo): `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## Atualização e proteção de notas

Uma atualização compatível verificada mostra somente o andamento, lembra escolhas de atalhos/inicialização e fecha normalmente para salvar. Se o programa estava em execução, reabre no estado visível ou oculto anterior; se fechado, permanece fechado. Instalações incompatíveis exigem análise. Em falha antes da gravação, Setup pode reabrir o aplicativo anterior verificado; não force o fechamento nem presuma atualização concluída.

Desinstalar em Aplicativos instalados preserva notas e preferências, inclusive abas fechadas. Faça backup de `%APPDATA%\TrayPad\` antes de voltar a uma versão anterior; executáveis antigos não leem o inventário v3. Uma nota bloqueada ou ilegível não é substituída. Se falhar ao salvar, copie suas alterações ou libere o bloqueio e pressione Esc para tentar novamente.

Testes nativos 1.5.0 verificaram estados visível/oculto/fechado, notas sintéticas e atalhos. Não foram observadas janelas de terminal nos casos qualificados, sem garantia para todas as configurações. Monitores físicos com DPI variados exigem verificação separada.

[Manual completo (inglês)](../../README.md) · [Instalação e atualização](../../README.md#install-or-run-without-setup) · [Dados locais](../../README.md#local-data) · [Histórico](../../CHANGELOG.md) · [Licença MIT](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->

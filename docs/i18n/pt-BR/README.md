<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Ícone do YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Um aplicativo nativo e rápido do YouTube para Windows.</strong></p>
<p align="center">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
</p>
<p align="center">
  <a href="user-guide.md">Guia do usuário</a> ·
  <a href="../../../FEATURES.md">Recursos</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plano</a> ·
  <a href="../../../CHANGELOG.md">Changelog</a>
</p>
<p align="center">
  <a href="../../../README.md">English</a> ·
  <strong>Português (Brasil)</strong> ·
  <a href="../es/README.md">Español</a> ·
  <a href="../fr/README.md">Français</a> ·
  <a href="../de/README.md">Deutsch</a> ·
  <a href="../it/README.md">Italiano</a>
</p>

*Esta é uma tradução do [documento original em inglês](../../../README.md); se houver diferenças entre os dois, vale a versão em inglês.*

A pesquisa mostra vídeos e Shorts juntos, como no YouTube. Clique em um e ele é
reproduzido em uma janela nativa com decodificação de vídeo por hardware: sem
motor de navegador, sem telemetria e sem precisar de conta. Feito com **Rust,
egui e libmpv**.

## Velocidade

Da abertura até a imagem em movimento, em um PC com Windows 10, antes e depois
das mudanças do YTNative:

| O quê | Antes | Agora |
|---|---:|---:|
| Um vídeo aberto por link | 7–12 s | **3–4 s** |
| Um Short clicado em uma lista | 8 s | **1 s** |
| O próximo Short | 12 s | **1 s** |
| Um vídeo já consultado | 7–12 s | **1 s** |

A maior parte da espera é encontrar os streams do vídeo. O YTNative usa uma
consulta mais rápida e consulta os vídeos que você provavelmente vai abrir
antes do clique. [Como funciona e como desativar](user-guide.md#execução).

## Instalação

Instale o Rust, as ferramentas de compilação C++ do Visual Studio e o Deno e
execute estes comandos na pasta do projeto:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

O [guia de instalação](install.md) tem todos os passos.

## O que você pode fazer

| Recurso | No YTNative |
|---|---|
| Assistir | Vídeo dentro da janela, tela cheia, modo cinema, modo apenas áudio e um miniplayer compacto |
| Descobrir | Filtros de pesquisa, abas de canal, playlists, Shorts e feeds paginados |
| Manter o controle | Legendas, capítulos, edição da fila, buffer de vídeo configurável, atalhos do teclado e controles de mídia do desktop |
| Manter uma biblioteca | Inscrições no dispositivo, Assistir mais tarde, histórico/retomada, Sincronização do histórico e importação do Google Takeout |
| Ler e explorar | Descrições, comentários e anexos; transcrições e prévias na linha do tempo opcionais |
| Deixar do seu jeito | Seis idiomas de interface (EN, PT-BR, ES, FR, DE, IT), temas claro/escuro e paletas |

Contas são opcionais. A sessão do navegador fica no Gerenciador de Credenciais
do Windows, nunca em um arquivo. [Leia sobre contas e dados
armazenados](user-guide.md#sua-biblioteca-com-ou-sem-conta).

## Licença

O YTNative é software livre sob a GPL-3.0-only. Os créditos e avisos estão em
[NOTICE.md](../../../NOTICE.md) e
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

O YTNative não tem vínculo com o YouTube nem com o Google.

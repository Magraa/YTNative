<p align="center">
  <img src="../../../packaging/icons/ytnative.svg" width="96" height="96" alt="Ícone do YTNative">
</p>
<h1 align="center">YTNative</h1>
<p align="center"><strong>Um aplicativo nativo e rápido do YouTube para Windows.</strong></p>
<p align="center">
  <a href="https://github.com/Magraa/YTNative/releases"><img src="https://img.shields.io/github/v/tag/Magraa/YTNative?label=release&color=6d28d9" alt="Release"></a>
  <a href="https://github.com/Magraa/YTNative/actions/workflows/ci.yml"><img src="https://github.com/Magraa/YTNative/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20x86__64-0078D4?logo=windows" alt="Platform: Windows x86_64">
  <img src="https://img.shields.io/badge/rust-1.98%2B-orange?logo=rust" alt="Rust 1.98+">
  <a href="../../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only"></a>
</p>
<p align="center">
  <a href="user-guide.md">Guia do usuário</a> ·
  <a href="install.md">Instalar</a> ·
  <a href="../../../FEATURES.md">Recursos</a> ·
  <a href="../../../IMPLEMENTATION_PLAN.md">Plano</a> ·
  <a href="../../../CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/Magraa/YTNative/releases">Lançamentos</a>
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

A pesquisa mostra vídeos e Shorts juntos, como no YouTube. Clique em um vídeo ou
Short e ele é reproduzido em uma janela nativa com decodificação de vídeo por
hardware: sem motor de navegador, sem telemetria e sem precisar de conta. Feito
com **Rust, egui e libmpv**.

<p align="center">
  <img src="../../../assets/screenshots/watch.png" width="880" alt="Tela de reprodução do YTNative com abas, controles do player, fila e A seguir">
</p>

## Prévia

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/home-shorts.png" alt="Feed inicial com prateleira de Shorts e inscrições"><br>
      <sub>Feed inicial, prateleira de Shorts e inscrições locais</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/shorts.png" alt="Player vertical de Shorts"><br>
      <sub>Player vertical contínuo de Shorts</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/profiles.png" alt="Perfis locais e entrada opcional com conta"><br>
      <sub>Perfis locais separados sem precisar de conta</sub>
    </td>
    <td width="50%" align="center">
      <img src="../../../assets/screenshots/miniplayer.png" alt="Miniplayer compacto sobre o feed inicial"><br>
      <sub>Miniplayer compacto e ranking Para você neste dispositivo</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="../../../assets/screenshots/channel-light.png" width="76%" alt="Página de canal no tema claro e em português"><br>
      <sub>Abas de canal, tema claro e seis idiomas de interface</sub>
    </td>
  </tr>
</table>

*Capturas feitas com o modo de demonstração offline integrado (`--demo`).*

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

## O que você pode fazer

| Área | No YTNative |
|---|---|
| Assistir | Vídeo dentro da janela, tela cheia, modo cinema, modo apenas áudio (para um vídeo ou sempre), janela picture-in-picture destacada, Shorts verticais contínuos e um miniplayer compacto |
| Descobrir | Pesquisa combinada de vídeos e Shorts com filtros, abas de canal, playlists e feeds paginados |
| Manter o controle | Legendas (com opção global de ativar/desativar, tamanho e fundo), capítulos, edição da fila, velocidade por canal, buffer de vídeo configurável, atalhos do teclado, paleta de comandos (`Ctrl+K`) e controles de mídia do desktop |
| Manter uma biblioteca | Perfis locais separados sem conta, cada um com suas próprias recomendações, inscrições no dispositivo, Assistir mais tarde, playlists locais, histórico/retomada, Sincronização do histórico, importação do Google Takeout e downloads opcionais desconectados |
| Ler e explorar | Descrições, comentários e anexos animados; transcrições, prévias na linha do tempo, SponsorBlock e DeArrow opcionais |
| Deixar do seu jeito | Seis idiomas de interface (`EN`, `PT-BR`, `ES`, `FR`, `DE`, `IT`), temas claro/escuro, paletas personalizadas e fontes do sistema ou incluídas |

Contas são opcionais. A sessão do navegador fica no Gerenciador de Credenciais
do Windows, nunca em um arquivo. [Leia sobre contas e dados
armazenados](user-guide.md#sua-biblioteca-com-ou-sem-conta).

## Instalação

Requer **Windows 10 ou 11 de 64 bits**, **OpenGL 2.0+**, **Rust 1.98+**,
**ferramentas de compilação C++ do Visual Studio**, **Deno** e **libmpv 0.42+**
(com Lua). Confira a página de
[Lançamentos](https://github.com/Magraa/YTNative/releases) para versões com tag,
ou compile diretamente do código-fonte no PowerShell:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

O [guia de instalação](install.md) detalha todos os pré-requisitos, ferramentas
opcionais (`ffmpeg`), atualizações e solução de problemas. O código para Linux
e macOS é mantido no repositório, mas o YTNative é compilado e testado no
Windows x86_64.

## Arquitetura e contribuição

O YTNative é estruturado como um workspace Cargo em camadas (`crates/ytnative-*`)
com FFI da libmpv isolada em `ytnative-mpv`, `#![deny(unsafe_code)]` em todos os
outros crates e logs locais com ocultação de dados privados:

- [Visão geral da arquitetura](../../../docs/ARCHITECTURE.md) — camadas dos crates, ciclo de quadro e pipeline de reprodução
- [Plano de implementação](../../../IMPLEMENTATION_PLAN.md) e [Roadmap](../../../ROADMAP.md) — notas de projeto e próximos passos
- [Como contribuir](../../../CONTRIBUTING.md), [Código de conduta](../../../CODE_OF_CONDUCT.md) e [Política de segurança](../../../SECURITY.md)

## Licença

O YTNative é software livre sob a **GPL-3.0-only**. A atribuição de origem
([YouTFast](https://github.com/bcosta19/youtfast) 0.15.0) e os avisos de
terceiros estão em [NOTICE.md](../../../NOTICE.md) e
[THIRD_PARTY_NOTICES.md](../../../THIRD_PARTY_NOTICES.md).

O YTNative não tem vínculo com o YouTube nem com o Google.

# Instalar o YTNative

[Voltar à visão geral](README.md) · [Guia do usuário](user-guide.md)

[English](../../install.md) · **Português (Brasil)** · [Español](../es/install.md) ·
[Français](../fr/install.md) · [Deutsch](../de/install.md) · [Italiano](../it/install.md)

*Esta é uma tradução do [documento original em inglês](../../install.md); se houver diferenças entre os dois, vale a versão em inglês.*

O YTNative é compilado a partir do código-fonte no seu próprio PC (confira a
página de [Lançamentos no GitHub](https://github.com/Magraa/YTNative/releases)
para versões com tag). Ele precisa do Windows 10 ou 11 de 64 bits e de um
driver de vídeo com OpenGL 2.0 ou mais novo.

## 1. Instale as ferramentas

No PowerShell, uma linha por vez (pule o que você já tem):

| Ferramenta | Para quê |
|---|---|
| `winget install Git.Git` | Clona o repositório de código-fonte |
| `winget install Rustlang.Rustup` | Compila o programa |
| `winget install Microsoft.VisualStudio.2022.BuildTools` | As ferramentas de compilação C++ do Visual Studio, de que o Rust precisa |
| `winget install DenoLand.Deno` | Executa as verificações do YouTube que o yt-dlp precisa responder |
| `winget install Gyan.FFmpeg` | Opcional: downloads acima de 360p |

Você também precisa da **libmpv 0.42 ou mais nova**, que reproduz o vídeo. O
script a encontra sozinho se o YTNative já estiver em `dist`, ou se o MSYS2
estiver instalado com o pacote `mingw-w64-ucrt-x86_64-mpv`. Caso contrário,
adicione `-MpvFolder` e a pasta que contém `libmpv-2.dll`.

## 2. Compile

Clone o repositório, abra o PowerShell na pasta do projeto e execute os scripts
de instalação e do yt-dlp:

```powershell
git clone https://github.com/Magraa/YTNative.git
cd YTNative
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

`setup-windows.ps1` compila o aplicativo, o que leva vários minutos na
primeira vez. Ele fica em `dist\YTNative`, e `-Shortcut` o adiciona ao menu
Iniciar. `update-yt-dlp.ps1` baixa o yt-dlp (24 MB), que encontra os streams
dos vídeos, da página dele no GitHub e o coloca ao lado do aplicativo. Nada é
alterado fora da pasta do projeto além desse atalho.

Um yt-dlp no `PATH`, como o do winget, também funciona, mas encontrar um vídeo
leva cerca de um segundo a mais.

## Atualizar

Baixe as alterações mais recentes (`git pull`) e execute o script de instalação
de novo. As configurações e a biblioteca são mantidas. Mantenha também o yt-dlp
atualizado, porque o YouTube muda com frequência:

```powershell
git pull
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
```

## Remover

Exclua `dist\YTNative` e o atalho do YTNative no menu Iniciar. Para excluir
também a biblioteca, as configurações e o cache, exclua `%APPDATA%\ytnative` e
`%LOCALAPPDATA%\ytnative`. As contas conectadas são removidas no aplicativo, na
página da conta.

## Se algo der errado

| O que você vê | O que fazer |
|---|---|
| Os vídeos não são reproduzidos, ou param de funcionar um dia | Atualize o yt-dlp (acima) e confira se `deno --version` funciona em uma nova janela do PowerShell. Depois, reinicie o YTNative. |
| O script não encontra `libmpv-2.dll` | Informe a pasta dela com `-MpvFolder`. |
| O script não encontra as ferramentas de compilação C++ | Instale-as (passo 1), escolhendo "Desenvolvimento para desktop com C++". |
| Nenhuma janela aparece, ou o aviso diz que falta o OpenGL | Atualize o driver de vídeo. Em uma máquina virtual, ative a aceleração 3D. |
| O YouTube pede uma verificação | Espere a contagem no aplicativo. Veja o [guia do usuário](user-guide.md#ajuda). |

# Guia do usuário do YTNative

[Voltar à visão geral](README.md) · [Instalar o YTNative](install.md)

[English](../../user-guide.md) · **Português (Brasil)** · [Español](../es/user-guide.md) ·
[Français](../fr/user-guide.md) · [Deutsch](../de/user-guide.md) · [Italiano](../it/user-guide.md)

*Esta é uma tradução do [documento original em inglês](../../user-guide.md); se houver diferenças entre os dois, vale a versão em inglês.*

## Requisitos

O YTNative funciona no Windows 10 e 11. O script de instalação coloca a libmpv
ao lado do programa. O **yt-dlp** pode ficar ali também ou no `PATH`. O **Deno**
precisa estar no `PATH`, assim como o **ffmpeg** para downloads acima de 360p. Os passos estão em [Instalar o
YTNative](install.md). Linux e macOS não foram testados. Entrar com o login do
navegador também requer `python3` com o módulo `yt_dlp`.

## Execução

```powershell
ytnative.exe                                   # abre a janela
ytnative.exe "https://youtu.be/dQw4w9WgXcQ"    # abre um link
ytnative.exe "rust egui"                       # ou pesquisa
```

| Tecla | Ação |
|---|---|
| Espaço, K | Reproduzir ou pausar |
| ←, → | Voltar ou avançar 5 s |
| J, L | Voltar ou avançar 10 s |
| Ctrl+← / → (Option no macOS) | Capítulo anterior / próximo |
| Home, End; 0–9 | Início / fim; posição em dezenas de por cento |
| ↑, ↓; M | Rolar a página na vertical fora do player; volume ±5% dentro do player; silenciar (nos Shorts, ↑/↓ trocam de vídeo) |
| C; <, >; vírgula, ponto | Legendas; velocidade; quadro anterior / próximo com o vídeo pausado |
| Shift+N, Shift+P | Próximo / anterior na fonte de reprodução |
| I; P; T; Shift+A | Miniplayer; janela picture-in-picture; modo cinema; modo apenas áudio |
| F, clique duplo | Tela cheia |
| Ctrl/Cmd+K | Paleta de comandos (telas, ações do player e da página, grupos de Configurações, pesquisas recentes e histórico recente) |
| /; ? | Focar a pesquisa; abrir a ajuda dos atalhos |
| Alt+← / →; botões voltar / avançar do mouse | Navegar para trás / para frente (teclas Alt no Linux/Windows) |
| Ctrl/Cmd+R | Atualizar a página atual |
| Esc | Fechar um menu/ajuda/contagem regressiva, sair da tela cheia, sair da página do vídeo ou voltar |
| Ctrl/Cmd+L, Ctrl/Cmd+F, Tab, F1 | Selecionar a pesquisa, focar um filtro visível, preencher a sugestão destacada, mostrar atalhos |
| Cmd+[ / Cmd+] | Voltar / avançar no macOS |
| PageUp / PageDown, Home / End | Rolar por página, ir aos extremos em páginas sem lista nem player |
| Ctrl/Cmd+T, Ctrl/Cmd+Shift+T, Ctrl/Cmd+1–9, Ctrl/Cmd+W | Nova aba, reabrir último vídeo, selecionar por número, fechar |
| J / K, ← / → | Linhas e colunas da grade. H/L alternam abas do canal ou movem na horizontal nas outras grades |
| Ctrl/Cmd+Enter, Q, W, X | No vídeo em foco, abrir aba, enfileirar, alternar Assistir mais tarde, selecionar |
| S, =, Enter, Shift+Esc | Pular segmento disponível, restaurar velocidade, reproduzir na contagem regressiva, fechar miniplayer |

A paleta também encontra canais, abas e playlists locais. Sem resultados, use
Ctrl/Cmd+Enter para pesquisar explicitamente no YouTube. Arraste as abas para
reordená-las ou clique com o botão direito para ver opções. Reabrir recupera
apenas o vídeo na mesma sessão da conta, com a retomada normal. As abas de
vídeo abertas (até 50) são salvas neste dispositivo e reabertas em segundo
plano ao iniciar, sem reprodução automática; elas ficam fora dos backups.

Segure Espaço na reprodução para 2× temporário. Use a roda sobre o volume ou em
tela cheia. No PiP, use M, setas, J/L, P para voltar ou Esc para fechar. Limpar
histórico, fila, vídeos ocultos ou velocidades por canal exige confirmação.

Campos de texto e menus mantêm suas próprias teclas. Botões em foco ficam com o
Espaço, e um controle de volume em foco mantém as setas. Fora do player, ↑/↓
rolam a página ativa na vertical e J/K movem a seleção de itens (`g`/`G` pulam
para o topo ou para o fim). Segure o vídeo para reproduzir temporariamente em 2×;
ao soltar, a velocidade anterior volta sem alterar a velocidade salva. A
velocidade escolhida com `<`/`>` ou no menu **Velocidade de reprodução** do
player é lembrada entre vídeos e reinicializações; ative **Lembrar para este
canal** nesse menu para salvar uma velocidade para o canal atual (a velocidade
do canal tem precedência sobre a global, até 500 canais, e pode ser limpa em
**Configurações → Reprodução → Velocidades de reprodução por canal**).
Transmissões ao vivo permanecem em 1× no tempo real; se uma transmissão estiver
atrasada em relação ao tempo real, os controles de velocidade e o toque longo de
2× ficam disponíveis para alcançar o ao vivo e voltam a 1× ao chegar lá, sem
sobrescrever as velocidades salvas. O menu do player também oferece repetição,
tamanho/fundo das legendas, cópia de um link com o instante atual e abertura do
vídeo no navegador.

A pesquisa usa diretamente a interface InnerTube do YouTube. **Todos** mostra
vídeos e Shorts juntos, como no YouTube; **Vídeos** e **Shorts** mostram só um
tipo, e **Canais** e **Playlists** têm resultados próprios. Os filtros de vídeo
incluem data, duração, transmissão ao vivo e ordenação. Voltar/avançar restaura
a página, a consulta, os filtros, a seleção e a posição de rolagem. Cada vídeo
aberto a partir da página do vídeo (um vídeo relacionado, o próximo ou o
anterior, ou a reprodução automática) é uma página própria: Voltar retorna ao
vídeo anterior, na mesma aba. Esc e o miniplayer saem da página do vídeo para a
página de onde ele foi aberto. Os cards têm links para o canal, um menu e ações
rápidas de Assistir mais tarde/fila. A fila pode ser reordenada ou enxugada; o
miniplayer é uma caixa de vídeo compacta 16:9, sem moldura, no canto inferior
direito (clique para voltar à página do vídeo, ou passe o mouse para ver os
controles de reproduzir/pausar e fechar), e a janela flutuante
picture-in-picture (`P` ou o botão no player) abre uma janela separada com
controles de reproduzir/pausar, fechar e **Voltar com o vídeo para a janela
principal**. Essa ação transfere a reprodução sem pausar; se a janela principal
continuar minimizada, restaure-a manualmente. No Wayland, o aplicativo não
consegue manter a janela picture-in-picture acima das outras nem trazer a
janela principal à frente ou restaurá-la. Se o compositor aceitar regras de
janelas, use o ID `ytnative-pip` para mantê-la acima das demais. A reprodução
de playlists continua além da primeira página carregada. O histórico do
dispositivo permite filtrar e remover entradas individuais.

Em uma janela larga, Configurações lista seus grupos em um índice ao lado deles:
clique em um grupo para rolar até ele. Uma linha com um interruptor pode ser
clicada em qualquer lugar, não só no interruptor.

Configurações → Menu lateral escolhe quais botões do menu lateral aparecem e em
que ordem (interruptor para ocultar, setas para mover, Restaurar padrão para
desfazer). Conta e Configurações não podem ser ocultados. Marcados com gostei
continua aparecendo só com uma conta conectada; Playlists fica disponível tanto
desconectado (mostrando playlists do dispositivo) quanto conectado.
As teclas numéricas de 1 a 9 abrem os botões na ordem em que o menu lateral os
mostra.

Configurações → Reprodução → Miniplayer ao rolar mantém o vídeo visível no
miniplayer do canto quando você rola a página para além dele para ler os
comentários. Vem desativado por padrão.
Rolar de volta mostra de novo o player na página; clicar no miniplayer volta ao
vídeo no topo da página. Fechar o miniplayer pausa a reprodução.

Configurações → Reprodução → **Títulos da comunidade (DeArrow)** e
**Miniaturas da comunidade (DeArrow — envia o ID do vídeo)** vêm desativados por
padrão. Os títulos da comunidade consultam `sponsor.ajay.app` usando apenas um
prefixo de quatro dígitos hexadecimais do SHA-256 do ID do vídeo e mostram o
título original do YouTube ao passar o cursor sobre um título substituído. As
miniaturas da comunidade enviam o ID de cada vídeo diretamente para
`dearrow-thumb.ajay.app` e voltam à miniatura do YouTube quando indisponíveis.
Todas as respostas e miniaturas do DeArrow ficam apenas em um cache limitado em
memória e nunca são salvas em disco.

Configurações → Reprodução → Buffer de vídeo escolhe entre dois limites de cache
do demuxer: **Maior — até 60s (150 / 50 MiB)** (o padrão, que carrega até 60
segundos à frente para conexões instáveis e avanços/recuos próximos imediatos) e
**Menor — até 30s (50 / 20 MiB)** (para consumir menos RAM e dados ao pular vídeos
cedo).
Esses valores são limites máximos. O player ajusta o buffer à resolução e à
taxa de bits e volta aos limites escolhidos por um minuto sempre que a
reprodução trava. Até dois vídeos inativos ficam carregados por cinco minutos.
Quando há pouca memória, o app os libera antes, junto com as miniaturas fora
da tela; voltar a um vídeo liberado demora mais.
O modo apenas áudio (`Shift+A` ou o botão de fones de ouvido nos controles do
player) transmite e decodifica apenas a faixa de áudio (`ba/b` e `vid=no`) do
vídeo atual, voltando ao vídeo normal ao abrir outro vídeo ou reiniciar o app.
Configurações → Reprodução → **Sempre reproduzir apenas o áudio** (desativado
por padrão) faz todo vídeo e Short abrir assim; `Shift+A` ou o botão então
trazem a imagem de volta só no vídeo atual. Uma aba de vídeo à qual você volta
fica como você a deixou, e cada perfil lembra a própria escolha.

Configurações → Reprodução → **Preparar os próximos vídeos** (ativado por
padrão) consulta os vídeos antes de você abri-los, porque encontrar os streams
é a maior parte da espera: os dois próximos Shorts, o próximo vídeo de uma
lista em reprodução, os dois primeiros vídeos e o primeiro Short de uma
pesquisa e o card sob o cursor. Essas consultas são feitas sem a sua conta, no
máximo duas por vez, e param depois de 30 em dez minutos que você não abriu.
Elas descansam por meia hora se o YouTube pedir uma verificação. As legendas
carregam à parte depois que o vídeo começa, por isso não o atrasam.

Configurações → Reprodução → **Legendas** (desativado por padrão) mostra
legendas em todo vídeo que as tenha no seu idioma. Desativado, nenhum vídeo
começa com legendas. O botão de legendas e `C` mudam a mesma opção, e desligar
e ligar as legendas não reabre o vídeo.

Configurações → Reprodução → **Pular patrocínios (SponsorBlock)** vem desativado
por padrão e consulta o SponsorBlock (`sponsor.ajay.app`) usando apenas os quatro
primeiros dígitos hexadecimais do hash SHA-256 do ID do vídeo. Quando ativado,
escolha um comportamento para cada uma das oito categorias (**Patrocínio**,
**Autopromoção**, **Pedido de interação**, **Introdução**, **Encerramento**,
**Prévia**, **Trecho sem música**, **Digressão**): **Pular automaticamente**
(padrão para patrocínios, autopromoção e pedidos de interação), **Mostrar botão de
pular** (padrão para as demais categorias), **Apenas marcar na barra de progresso**
ou **Ignorar**. Segmentos de silenciamento em categorias definidas como **Pular
automaticamente** silenciam a reprodução automaticamente dentro do trecho (quando
ainda não estava silenciada) e reativam o som ao sair do trecho, parar, abrir
outro vídeo ou alternar o som manualmente.

A página do vídeo também mostra a descrição (os timestamps levam ao ponto
indicado), os capítulos e os comentários, carregados pela InnerTube. Os
capítulos ficam à direita do vídeo, acima de **A seguir**, e a lista acompanha a
reprodução; no modo cinema e em uma janela estreita, eles ficam abaixo da
descrição. Comentários e respostas também exibem anexos de imagem e GIF/WebP
animados. Os anexos usam o cache limitado de miniaturas, são decodificados em
segundo plano e só ficam animados enquanto visíveis. As páginas de canal têm
abas — vídeos, shorts, ao vivo, playlists e sobre — e uma pesquisa nos vídeos do
próprio canal.

As páginas de canal incluem um banner e a ordenação dos vídeos. As playlists
mostram a capa, os metadados e o item em reprodução. Os Shorts usam um palco em
retrato com controles de próximo/anterior e navegação pela roda do mouse; o
próximo entra deslizando para cima e o anterior, para baixo. Quando
os Shorts da lista acabam, vêm os próximos do próprio YouTube, então dá para
continuar. Vídeos exclusivos para membros exibem o selo **Somente para membros**
nas miniaturas de vídeos comuns (uma estrela dourada em miniaturas compactas) e
abaixo do título na página do vídeo quando o YouTube fornece o selo; cards de
Shorts e a estante de Shorts não o exibem. A interface começa em inglês. Escolha
English, Português (Brasil), Español, Français, Deutsch ou Italiano em
Configurações → Aparência → Idioma; a mudança vale na hora e é mantida entre
execuções, inclusive para as notificações na área de trabalho. Configurações
antigas também começam em inglês. Títulos de vídeos, comentários e preferências
de legenda mantêm seus próprios idiomas.

A página do vídeo pode mostrar uma transcrição sincronizada e pesquisável, além
de prévias em miniatura na linha do tempo, quando o YouTube fornece os metadados
públicos necessários. Essas solicitações opcionais começam sob demanda,
funcionam sem conta e usam downloads limitados. Legendas/storyboards ausentes ou
uma restrição do lado do YouTube podem deixar o recurso indisponível; a
reprodução continua pela libmpv.

Para prévias sintéticas da interface, compile com `--features demo` e execute:

```sh
cargo run --locked --features demo -- --demo --demo-view watch --demo-size 1280x800
cargo run --locked --features demo -- --demo --demo-view home --demo-light
cargo run --locked --features demo -- --demo --demo-view settings --demo-language pt-BR
cargo run --locked --features demo -- --demo --demo-view theater --demo-maximized
```

O modo demo abre uma janela isolada, sem contas, arquivos do usuário, rede,
reprodução ou registro nos controles de mídia do desktop. Ele desenha estados de
exemplo, não toda interação com o backend. `--demo-capture target/example.png`
captura essa janela e a fecha. `--demo-maximized` abre a prévia maximizada. Na
visualização do vídeo, `--demo-aspect 4:3` (também `16:9` ou `21:9`) estica a
arte sintética para outro formato; `9:16` usa o modo de retrato. As
visualizações `watch`, `theater` e `fullscreen` mostram esses layouts. Os atalhos
de reprodução seguem os
[atalhos publicados pelo YouTube](https://support.google.com/youtube/answer/7631406),
com as adaptações para listas e Shorts descritas acima.

As teclas e os painéis de mídia do desktop (MPRIS, então o `playerctl` também
funciona) controlam a reprodução, e abrir o app uma segunda vez entrega o link
ou a pesquisa à janela que já está aberta, em vez de abrir outra.

## Sua biblioteca, com ou sem conta

**Início** mostra o que há de mais novo nas suas inscrições — o feed da conta ou
os canais RSS do dispositivo —, agrupado por dia e paginado: role até o fim e
mais vídeos chegam. Os Shorts ficam em uma prateleira acima da lista: os da conta
são marcados pelo YouTube, e os dos canais do dispositivo vêm das abas Shorts
deles.

A **filtragem do feed** em **Início** e **Inscrições** acontece localmente
neste dispositivo: o botão persistente **Ocultar assistidos** oculta vídeos
assistidos no Início (incluindo a prateleira de Shorts) e da atividade e das
prévias de cartões em Inscrições; os menus dos cartões também oferecem **Não
tenho interesse** (oculta até 5.000 vídeos, removendo os mais antigos) e **Não
recomendar este canal** (bloqueia até 1.000 canais, removendo os mais antigos),
excluindo-os de Início, Inscrições e recomendações locais. Os resultados da
pesquisa e a página própria de um canal nunca são filtrados. Revise ou desfaça
vídeos ocultos (**Limpar**) e canais bloqueados (**Desbloquear**) em
**Configurações → Histórico**.

**Sem uma conta**, o YTNative guarda as inscrições, o histórico de exibição (com
o ponto onde cada vídeo parou, para retomá-lo), o Assistir mais tarde e as
playlists locais neste computador, em `%APPDATA%\ytnative\data\library.json`, e
as configurações (qualidade do vídeo, volume, velocidade de reprodução) em
`%APPDATA%\ytnative\config\settings.json`. Crie, renomeie, exclua e reordene playlists
do dispositivo em **Playlists** (marcadas como **Neste dispositivo** mesmo ao
entrar em uma conta) e adicione ou remova vídeos pelo menu **Salvar** da página
do vídeo ou pelo menu dos cards de vídeo. O feed do Início vem do RSS de cada
canal inscrito. Traga uma biblioteca existente pelo
[Google Takeout](https://takeout.google.com): escolha YouTube e YouTube
Music, com JSON como formato do histórico, e importe `subscriptions.csv` e
`watch-history.json`. Nada disso mexe em uma conta Google. As importações aceitam
arquivos de até 64 MiB e 20.000 inscrições únicas, e mantêm as 1.000 entradas
únicas mais recentes do histórico. A leitura e a mesclagem rodam em segundo plano.
Se a biblioteca mudar durante a mesclagem, tente importar de novo; essas mudanças
mais recentes nunca são substituídas por uma cópia mais antiga da importação.

Em **Configurações → Histórico**, **Fazer backup da biblioteca** exporta suas
inscrições do dispositivo, o histórico de exibição (incluindo posições de
retomada) e Assistir mais tarde como um arquivo JSON versionado
(`ytnative-library.json`) via **Exportar biblioteca (JSON)**, ou mescla um
backup de volta via **Importar backup** usando as mesmas regras de mesclagem em
segundo plano (limite de 64 MiB, até 20.000 inscrições únicas, 1.000 entradas
mais recentes do histórico e 5.000 vídeos de Assistir mais tarde). Contas e
sessões nunca são exportadas. **Exportar inscrições** grava as inscrições do
dispositivo como um arquivo OPML 2.0 (`ytnative-subscriptions.opml`) com a URL
do feed RSS de cada canal no YouTube via **Exportar OPML**.

**Sincronização do histórico**, em Configurações → Histórico, vale enquanto há
uma conta conectada:

- **Separado** (o padrão) mantém separadas as listas Conta e Este dispositivo.
- **Unificado no YTNative** abre o Histórico em **Todos**, combinando as duas
  listas sem vídeos duplicados. **Conta** e **Este dispositivo** continuam
  disponíveis como filtros. A pesquisa filtra a lista combinada; as notas de
  assistido locais continuam vindo deste dispositivo. Nada é enviado ao
  YouTube.
- **Unificado e enviado ao YouTube** também informa os vídeos que de fato começam
  a ser reproduzidos aqui, após dois segundos de reprodução ativa, à conta ativa
  no início da reprodução. Shorts passados rapidamente não são informados. Isso
  envia relatórios de reprodução ao Google a partir da sua conta; o Google pode
  tratar isso como acesso automatizado. Relatórios que falham não interrompem a
  reprodução. A lista da conta é atualizada na próxima vez que o Histórico for
  aberto depois de um relatório bem-sucedido.

A lista unificada mantém os títulos de dia do YouTube. Como o histórico da conta
tem rótulos de dia, e não horários exatos de exibição, a ordem entre as duas
fontes é aproximada; rótulos de dia desconhecidos mantêm a ordem da conta. O
botão de remover só está disponível para vídeos guardados neste dispositivo e
apaga apenas essa entrada local.
O histórico da conta continua somente leitura quanto à exclusão. Com a conta
conectada e o histórico da conta ativo, a retomada da reprodução e as barras de
progresso dos cartões combinam o progresso da conta e do dispositivo —
preferindo o dia de exibição mais recente ou, no mesmo dia, a conclusão e o
progresso mais avançado — atualizando o histórico da conta ao carregar telas no
máximo a cada 5 minutos sem interromper a reprodução. A configuração não tem
efeito sem uma conta conectada.

Um arquivo de biblioteca ou de configurações ilegível ganha uma cópia de
segurança antes que os valores padrão possam ser salvos. Uma falha de leitura ou
de cópia de segurança interrompe a inicialização em vez de sobrescrever o
original. Os salvamentos ao sair esperam os salvamentos em andamento e impedem
que cópias mais antigas na fila substituam o estado final.

**Perfis** separam coisas diferentes sem nenhuma conta, por exemplo um perfil
para estudar e outro para música. Crie e renomeie perfis na página da conta;
troque por ela, pelo botão redondo na barra superior ou pela paleta de
comandos. Cada perfil tem suas próprias inscrições, histórico, Assistir mais
tarde, playlists, vídeos ocultos, canais bloqueados, abas abertas e temas de
**Para você**. Sem conta, o **Para você** dele vem dos vídeos que o YouTube
lista como relacionados ao que você assistiu nesse perfil e dos temas que você
escolhe; quanto mais você assiste nele, melhor ele se ajusta. As escolhas de
**Recomendações** e **Sempre reproduzir apenas o áudio** também pertencem ao
perfil; as outras configurações e os downloads são compartilhados. A conta em
que você entra pertence ao perfil em uso, então um perfil também pode ter a
própria conta. Um perfil criado com a conta conectada continua usando a mesma
conta do Google, a menos que você desative isso ao lado do nome dele; o **Para
você** dele então começa em **Este perfil do YTNative**. O backup da
biblioteca contém o perfil em uso. Pode haver dez perfis, e remover um exclui
as listas dele.

**Recomendações**, abaixo dos perfis na página da conta, define de onde vem o
**Para você** do perfil. **Conta do Google** mostra as recomendações do
YouTube para a conta conectada; se o YouTube não tiver nenhuma, o YTNative
avisa e não mostra outra lista no lugar. **Este perfil do YTNative** usa só o
que você assistiu neste perfil e os tópicos dele, mesmo com a conta conectada.
Uma mudança recarrega o **Para você** na hora e esvazia as listas **A seguir**
que vieram da outra escolha. Tudo o que foi assistido no perfil conta,
inclusive os vídeos abertos enquanto ele usava **Conta do Google**: para
começar do zero, crie um novo perfil, que pode manter a mesma conta. Sem
conta, só **Este perfil do YTNative** funciona. As curtidas, as playlists da
conta e a reprodução com login usam a conta do Google com qualquer uma das
escolhas.

**Com suas contas do YouTube**, cada conta tem um nome e é guardada no
chaveiro em uma entrada própria: adicione várias, troque pela página da conta
ou com `a`, e aponte um login pelo navegador para um perfil (`Profile 1`,
`Default`, …). O feed, as inscrições, o histórico, o Assistir mais tarde,
os vídeos marcados com gostei e as playlists vêm da conta. O YouTube não oferece
login para apps como este, então o YTNative usa a sessão que um navegador já tem:

- **O login do seu navegador**: o YTNative lê os cookies do YouTube do
  navegador pelo yt-dlp, e os lê de novo sempre que expiram. No Windows, o
  Chrome, o Edge e navegadores parecidos não deixam outros apps lê-los. Nesse
  caso, o YTNative abre uma janela separada desse navegador: entre no YouTube
  nela, espere a página inicial do YouTube carregar e feche-a. O perfil
  temporário da janela é excluído depois, e suas próprias janelas do navegador
  ficam como estão.
- **Um arquivo cookies.txt**: exportado de uma janela anônima, o que mantém a
  própria sessão do navegador fora disso.

A sessão fica apenas no chaveiro do sistema (Secret Service, Keychain,
Credential Manager), nunca em um arquivo ou no log. **Usar uma conta dessa forma
pode ser tratado pelo Google como acesso automatizado**: a conta pode ter de se
verificar, ter a sessão encerrada ou ser suspensa. Uma conta secundária é a
escolha segura. Inscrever-se e o Assistir mais tarde do dispositivo agem
localmente. Avaliar um vídeo ou editar uma playlist da conta pela página do vídeo
altera a conta selecionada, com reversão se o YouTube recusar. A Sincronização do
histórico pode, além disso, informar reproduções iniciadas a essa conta quando
você escolhe explicitamente **Unificado e enviado ao YouTube**; o padrão não
envia relatórios de reprodução.

Trocar de conta limpa na hora as listas e os caches privados e fecha os menus
abertos. As gravações pendentes terminam na sessão de origem antes da troca, e
respostas atrasadas não podem atualizar a interface da nova conta. Uma sessão
expirada ou uma falha de login também descarta as respostas privadas do mesmo
lote pendente. Nenhum cache de cliente é gravado em disco; só a entrada da conta
selecionada no chaveiro pode restaurar a sessão dela.

**Remover** encerra imediatamente a sessão da conta atual e mantém a conta
na lista até o chaveiro confirmar a exclusão da sessão. Se o chaveiro falhar,
a conta permanece na lista para você tentar **Remover** novamente.

Os logs usam categorias de diagnóstico fixas em vez de nomes de contas, IDs de
vídeos, perfis de navegador, URLs ou textos de erros externos. Essa ocultação
também se aplica às dependências e a `--verbose` / `RUST_LOG`; um log mais
detalhado não desliga a proteção de privacidade. Os downloads de miniaturas são
compartilhados entre a exibição e o cache em disco, limitados a 4 MiB e quatro
milhões de pixels cada, com no máximo três tentativas automáticas para falhas
transitórias. O HTTP 429 respeita o `Retry-After` (segundos ou data HTTP); falhas
de acesso renovam a página original de comentários uma vez por comentário, sem
anexar cookies da conta aos downloads de imagens. Imagens removidas, links
inalterados/expirados, dados não suportados e limites esgotados mostram um
controle para tentar novamente. Um item corrompido do cache pode ser substituído
independentemente das outras imagens.
O cache em disco é podado durante o uso para 2.000 arquivos e 128 MiB; respostas
`no-store` só são mantidas para a exibição atual.

O log é o `ytnative.log` em `%LOCALAPPDATA%\ytnative\data\logs`. O
`ytnative.log` é rotacionado para `ytnative.log.1`; cada um tem no máximo 2
MiB. Esses arquivos cobrem o aplicativo inteiro, incluindo as categorias de
falha no download de imagens e nos decodificadores. Eles não são enviados para
lugar nenhum. O mesmo filtro de privacidade é aplicado antes do stderr e dos
arquivos, inclusive para os diagnósticos das dependências. `--verbose`
acrescenta categorias do modo de animação em cache/streaming; não há registros
de log por quadro. O log começa quando este binário passa a ser dono de uma
instância em execução; recompilar não atualiza um processo existente.

A reprodução de GIF/WebP nos comentários usa um worker decodificador e uma
textura reaproveitada por anexo visível, com no máximo dois anexos ativos. Os
quadros são reduzidos para caber em 320×200, preservando a proporção. Animações
pequenas ficam em cache até cerca de 8 MiB; as mais longas continuam
sequencialmente em vez de guardar todos os quadros no tamanho original ou de
rejeitar o clipe inteiro ao atingir um limite de quadros. As reservas controladas
de quadros, canvas e texturas dividem um orçamento de 64 MiB; a contabilidade
interna do decodificador/biblioteca/driver e o cache comum de miniaturas são
memória adicional do processo.
Um quadro que leva mais de 200 ms para ser decodificado interrompe a
decodificação automática seguinte e mantém uma prévia; esse é um limite de
trabalho observado, não a interrupção de um decodificador nativo no meio de um
quadro. Animações fora da tela são liberadas, os controles de pausa interrompem
os pedidos de quadros, e
contagens finitas de repetição da origem são respeitadas. Falhas de decodificação
depois de um quadro bem-sucedido mantêm esse quadro como prévia. Bloqueios
externos, mídia removida ou uma origem inutilizável ainda podem impedir uma
prévia ou a reprodução.

## Recomendações locais

Em **Início → Para você**, abra **Preferências de recomendações locais**.
Clique em qualquer chip de **Tópicos** ou altere a duração, a preferência de
canais ou a prioridade do ranking para salvar imediatamente e recarregar
automaticamente após uma breve pausa. Os
tópicos selecionados buscam candidatos públicos no YouTube em uma pesquisa
separada sem login — repassando seu filtro de duração e de vídeos recentes ao
YouTube — e os intercalam com o seu histórico assistido, para que um único
canal acompanhado não domine os tópicos escolhidos. Apenas os quatro primeiros
tópicos predefinidos que você selecionar disparam buscas; os demais apenas
favorecem títulos ou nomes de canais correspondentes no ranking local. Abra **Interesses
personalizados e termos silenciados** para informar interesses ou termos
silenciados separados por vírgula (até 300 caracteres por campo) e pressione
Enter ou selecione **Aplicar**. A busca por correspondências ignora maiúsculas
e minúsculas: tópicos pré-selecionados e interesses personalizados favorecem
títulos ou nomes de canais correspondentes, e termos silenciados ocultam
títulos correspondentes. O filtro de duração exclui vídeos de duração
desconhecida. A duração só filtra os vídeos já sugeridos com base no histórico.
Selecione um tópico (ou ative a busca por interesses personalizados) para buscar
novos vídeos com a duração escolhida.

Com a conta conectada, as recomendações do YouTube continuam sendo o padrão, e
estas preferências ficam esmaecidas porque o YouTube escolhe os vídeos. Ative
**Usar ranking local em vez das recomendações do YouTube** para aplicá-las ao
feed. É a mesma opção de **Recomendações** na página da conta: mudar uma muda
a outra. Ative **Buscar interesses personalizados no YouTube sem histórico de
exibição (sem login)** para buscar interesses personalizados quando não houver
histórico de exibição elegível. Ative **Buscar interesses personalizados no
YouTube com histórico de exibição (sem login)** separadamente para buscá-los
quando houver histórico elegível. Cada opção permite até três termos
personalizados dentro do limite de cinco buscas de tópicos por atualização. Os
termos silenciados nunca saem do dispositivo.

## Alertas de novos vídeos

As notificações do próprio YouTube não têm API, então o YTNative verifica suas
inscrições periodicamente (a cada 15 minutos por padrão; 5, 15, 30 ou 60 em
Configurações). O sino da barra superior abre uma lista rolável sem sair da
página atual; ali você pode verificar de novo ou limpar a lista. Abrir o sino
marca os alertas atuais como vistos, mas os mantém visíveis durante essa visita.
Vídeos encontrados por uma verificação enquanto a lista está aberta aparecem
nela e também são marcados como vistos.
A entrada Notificações do menu lateral continua abrindo a página completa. Novos
vídeos também podem aparecer como notificações na área de trabalho. Tanto as
verificações quanto as notificações na área de trabalho podem ser desativadas em
Configurações; a primeira execução só dispara o relógio, então uma instalação
nova não enche você de alertas.

## Fonte da interface

Configurações → Aparência → Fonte da interface. **Sistema** (o padrão) desenha o
YTNative com a fonte de interface do seu próprio desktop: San Francisco no macOS,
Segoe UI no Windows e, no Linux, a fonte que o seu desktop está configurado para
usar (a fonte de interface do GNOME, a configuração do GTK ou a do KDE) ou, na
falta dela, a que o `system-ui` do fontconfig indicar.
**Inter** é a fonte que vem com o YTNative, igual em todo computador. A mudança
vale na hora. Outras escritas (árabe, chinês, devanágari, ...) são desenhadas com
as fontes instaladas no computador em qualquer caso.

No Linux, o menu lista em seguida as fontes instaladas no computador (as que o
fontconfig diz que conseguem desenhar texto em inglês): digite no campo do menu
para filtrar a lista e escolha uma para desenhar a interface com ela. Texto em
negrito e médio usa os pesos da própria família quando ela os tem. Se uma fonte
escolhida for removida depois, o YTNative desenha com Inter e diz qual fonte está
faltando; escolha outra no mesmo menu. Windows e macOS oferecem apenas Sistema e
Inter.

Se a fonte do sistema não puder ser encontrada ou lida, o YTNative desenha com
Inter e o grupo Aparência avisa. **Copiar detalhes** copia a versão do
YTNative, o seu sistema operacional e a fonte que o seu desktop está
configurado para usar, para você colar onde pedir ajuda. O YTNative não envia
nada por conta própria. O tempo do player mantém os dígitos de largura fixa da
Inter em qualquer das escolhas, para que ele não fique tremendo enquanto conta.

## Temas

Configurações → Aparência. **Estilo da interface** escolhe entre doze estilos
visuais aplicados ao vivo: **Cupertino Quiet** (padrão), **Liquid Glass**,
**Cinema Minimal**, **Warm Studio**, **Adwaita (GNOME)**, **Fluent Mica**,
**Industrial (Braun)**, **Technical (Tiling)**, **Tactile Modern**, **Material
Tonal**, **Paper** e **Clássico** (a aparência e o ritmo originais). Os temas
escuro e claro integrados adaptam suas cores ao estilo escolhido, enquanto
paletas personalizadas mantêm as próprias cores e adotam as superfícies,
elevação tonal, cantos, bordas, barra flutuante do player e transições do
estilo.

**Automático** é escuro. **Escuro** e **Claro** são as cores próprias do
YTNative. As oito paletas compartilhadas (Catppuccin, Nord, Rosé Pine, Tokyo
Night e outras) são instaladas em `%APPDATA%\ytnative\config\themes` na primeira
execução, como arquivos JSON simples que você pode editar, copiar ou apagar;
adicione as suas ali no mesmo formato (uma `base` mais cores nomeadas, veja o
[fastframe-theme](https://github.com/crmne/fastframe)).

## Sobre

Configurações → Sobre mostra a versão instalada do YTNative, a licença e o
changelog incluído. O YTNative não se atualiza sozinho: para ter uma versão
mais nova, atualize esta pasta e execute o script de instalação de novo.

## Downloads

Os downloads vêm desativados por padrão. Abra **Configurações → Downloads** e
ative **Ativar downloads**; na primeira vez, o YTNative exibe um aviso único
lembrando que você deve baixar apenas conteúdo que tenha direito de guardar
(seus próprios envios, vídeos Creative Commons ou de domínio público) e que os
termos do YouTube não permitem baixar outro conteúdo. Clicar em **Entendi**
ativa o recurso. Desativá-lo depois pausa as transferências ativas e na fila
sem excluir seus registros ou arquivos salvos.

Os downloads sempre executam desconectados via `yt-dlp` com `--ignore-config`,
portanto cookies da conta e arquivos externos de configuração do `yt-dlp` nunca
são usados.

- **Iniciar um download**: clique em **Baixar** ao lado de **Salvar** na página
  de reprodução para escolher o formato (**Melhor até 1080p**, **Melhor até
  720p**, **Melhor até 480p**, **360p (arquivo único)** ou **Somente áudio**),
  ou escolha **Baixar** no menu de contexto de um cartão de vídeo (usa a
  **Qualidade padrão**). Também é possível executar **Baixar este vídeo** pela
  paleta de comandos.
- **Downloads em lote**: playlists, **Assistir mais tarde** e a aba **Vídeos**
  de um canal exibem **Baixar tudo (N)** quando os downloads estão ativados,
  ignorando vídeos já baixados ou na fila e limitando cada lote a 200 vídeos
  mediante confirmação.
- **Seleção múltipla em listas de vídeos**: listas de vídeos (resultados de
  busca, playlists, aba **Vídeos** de um canal, **Assistir mais tarde**,
  **Gostei**, **Histórico**, **Início** e **Inscrições**) oferecem o botão
  **Selecionar**. No modo de seleção, os cartões exibem caixas de seleção em vez
  de abrir o vídeo: clicar alterna um cartão, Shift+clique seleciona um
  intervalo, `Ctrl+A` (`Cmd+A` no macOS) seleciona todas as linhas carregadas e
  `Esc` sai do modo de seleção. A barra superior de seleção oferece **Baixar**
  (quando os downloads estão ativados, usando a mesma confirmação de 200
  vídeos), **Adicionar à fila**, **Assistir mais tarde** e **Limpar**.
- **ffmpeg**: combinar fluxos separados de vídeo e áudio (480p, 720p e 1080p,
  salvos em MP4 quando os fluxos permitem ou MKV caso contrário) requer o
  `ffmpeg` no `PATH`. O YTNative verifica `yt-dlp` e `ffmpeg` em
  **Configurações → Downloads → Ferramentas necessárias**. Quando o `ffmpeg`
  está ausente, apenas **360p (arquivo único)** e **Somente áudio** ficam
  disponíveis.
- **Legendas e capítulos**: quando o `ffmpeg` está disponível, o YTNative
  incorpora os capítulos do vídeo automaticamente. Ativar **Salvar legendas**
  (desativado por padrão em **Configurações → Downloads**) também baixa legendas
  nos idiomas do reprodutor e na faixa original: com `ffmpeg`, elas são
  incorporadas ao arquivo de vídeo; sem `ffmpeg`, são salvas ao lado do vídeo
  como arquivos `.vtt`, carregadas automaticamente na reprodução offline e
  removidas junto com o vídeo ao escolher **Excluir arquivo**.
- **Fila e limites**: o YTNative executa **Downloads simultâneos** (padrão 1,
  configurável de 1 a 3), espaça inícios consecutivos entre 2 e 6 segundos e
  compartilha a pausa de solicitações ao YouTube. **Limite de velocidade**
  (**Desativadas** por padrão, ou **1 MB/s**, **2 MB/s**, **5 MB/s**,
  **10 MB/s** em **Configurações → Downloads**) limita a largura de banda total
  dividida entre os downloads simultâneos e se aplica a downloads iniciados
  depois. Se o YouTube limitar as solicitações, as transferências entram em
  **Aguardando o YouTube** e são retomadas quando o circuito estiver pronto (ou
  clique em **Tentar agora** após o tempo de espera). Downloads na fila são
  retomados automaticamente ao reiniciar; downloads pausados mantêm seus
  arquivos parciais até serem retomados, enquanto cancelar remove os arquivos
  parciais. **Notificar ao concluir** (ativado por padrão) exibe uma notificação
  da área de trabalho ao finalizar cada download.
- **Indicador e página Downloads**: a barra superior exibe um indicador com
  anel de progresso, contador ativo, estado de aviso ao aguardar o YouTube e
  ponto de conclusão. Clicar nele abre um popover compacto (até 5 itens) com
  **Pausar tudo** / **Retomar tudo** e **Ver todos os downloads**. A página
  **Downloads** (também na barra lateral quando ativada e na paleta de
  comandos) agrupa os itens em **Baixando**, **Na fila**, **Pausado**,
  **Concluídos**, **Falharam** e **Excluindo…**, com ações para **Pausar**,
  **Retomar**, **Remover**, **Tentar novamente**, **Assistir**, **Mostrar na pasta**,
  **Remover da lista** ou **Excluir arquivo**. Itens na fila podem ser
  reordenados com **Mover para cima**, **Mover para baixo**, **Mover para o
  topo** ou arrastar e soltar, sem afetar transferências em andamento.
  **Remover da lista** mantém os arquivos de um download concluído. **Excluir
  arquivo** apaga o vídeo ou áudio, as legendas salvas e a miniatura.
  **Remover** em um download não concluído interrompe o download e apaga seus
  arquivos parciais e os arquivos que ele já salvou. **Limpar concluídos** pede
  confirmação da quantidade de downloads a excluir. Cada item permanece na
  lista até seus arquivos serem apagados. Se a exclusão falhar, o item continua
  disponível para outra tentativa.
- **Reprodução offline**: abrir um vídeo baixado em qualquer lugar do app
  reproduz o arquivo local diretamente sem `yt-dlp` nem solicitações de rede (o
  menu de qualidade do player fica oculto para arquivos locais). Sem conexão, a
  página do vídeo exibe os metadados salvos (descrição, capítulos, data e
  visualizações) com o aviso **Offline: exibindo detalhes salvos**, e as
  miniaturas usam a cópia local salva.
- **Onde os arquivos ficam**: os arquivos de mídia são salvos por padrão na
  pasta Vídeos da plataforma em `YTNative` (alterável em **Configurações →
  Downloads → Pasta de downloads**). Os registros da fila (até 500 entradas)
  ficam em `downloads.json`, as miniaturas salvas em
  `<data>/downloads/thumbnails/` e os arquivos parciais em andamento em
  `<cache>/downloads/partial/<id>/`.

## Ajuda

Se o YouTube limitar as solicitações ou pedir que você prove que não é um robô,
o YTNative pausa novas solicitações ao YouTube para evitar um bloqueio mais
longo. O aviso mostra quanto tempo falta. **Tentar novamente** e **Carregar
mais** ficam desativados quando precisam acessar o YouTube, mas você ainda
pode exibir as linhas já carregadas. Quando a contagem terminar, tente
reproduzir ou carregar uma lista de novo, abra um vídeo ou envie uma busca para que uma
solicitação verifique se o YouTube voltou a aceitá-las. As solicitações em
segundo plano só são retomadas após uma verificação bem-sucedida. A espera
começa em dois minutos e aumenta se o YouTube continuar recusando a verificação.

Esperar dá tempo para o YouTube retirar o limite temporário. Se a próxima
tentativa ainda for bloqueada, usar outra rede pode ajudar: o limite pode se
aplicar a um endereço IP público compartilhado. Mudar de rede não pula a
contagem regressiva do aplicativo.

Quando você está conectado e o YouTube pede uma verificação anti-robô na
reprodução desconectada, o YTNative tenta reproduzir esse vídeo uma vez com a
sua sessão sem pausar o aplicativo e continua usando essa sessão para
reprodução por 30 minutos antes de tentar desconectado novamente. Para isso,
transmissões ao vivo precisam de uma conta lida do navegador. Quando você está
desconectado, o erro oferece **Entrar**. O uso desconectado e os downloads
nunca leem cookies do navegador.

Se a reprodução com a sua conta também falhar, o player diz o motivo. Quando a
sua entrada está incompleta ou expirou, ele oferece **Entrar**, e uma conta de
uma janela de login oferece **Entrar novamente** na página de contas. Se o
YouTube pedir uma verificação anti-robô também para a conta, espere antes de
tentar de novo: cada nova tentativa consulta o YouTube outra vez.

O YouTube recusa os streams de um vídeo por alguns segundos depois de
entregá-los (até o horário `available_at` deles). A libmpv 0.42+ (com Lua)
espera esse horário; com uma libmpv mais antiga, o YTNative tenta abrir de novo
o stream recusado depois de 0, 1, 3 e 7 segundos, então um vídeo pode começar
alguns segundos depois do que começaria na 0.42.

Se a reprodução mostrar **"Não foi possível reproduzir este vídeo. O player não
identificou a causa. Tente reabrir o vídeo."**, o stream continuou recusado
depois de cerca de 11 segundos de tentativas, ou outra coisa falhou: siga os
[passos de solução de problemas da instalação](install.md#se-algo-der-errado).

Leia o [CONTRIBUTING.md](../../../CONTRIBUTING.md) para relatar bugs e o
[SECURITY.md](../../../SECURITY.md) para problemas privados de conta/segurança.

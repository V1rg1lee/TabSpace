<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Manual do usuário

Veja como usar o mouse, o teclado e as configurações. Para começar, consulte [Início rápido](QUICKSTART.md). Se algo der errado, veja [Recuperação](RECOVERY.md).

**É sua primeira vez?** O TabSpace oferece um tour na primeira inicialização. Para fazê-lo de novo: ícone perto do relógio > **Configurações** > **Geral** > **Fazer o tour**.

## Guias e grupos

| Ação | Efeito |
|---|---|
| **`Ctrl+Alt+P`** | Abre a [paleta de comandos](#comandos-e-atalhos). Digite o que quer fazer ou para onde quer ir. |
| `Ctrl+Alt+G` | Escolher as janelas para agrupar (setas, Space, Enter, Escape)  |
| `Ctrl+A` | Seleciona todas as janelas da lista que podem ser agrupadas, inclusive as que estão fora da área visível. Clique ou pressione Space para desmarcar uma janela. |
| Clique duas vezes em uma área vazia da barra de guias | Maximiza o grupo ou restaura o tamanho anterior |
| Deixar o ponteiro sobre o botão de maximizar da barra | Escolher um lugar para o grupo inteiro entre os layouts do Windows 11 ou os do TabSpace. Com `Shift` pressionado antes, aparecem os outros |
| Clicar em uma guia, `Ctrl+Alt+→` / `Ctrl+Alt+←` | Mudar de guia |
| Arrastar uma guia, `Ctrl+Alt+Shift+→` / `←` | Movê-la dentro da barra |
| Soltar uma guia em **outra barra** | Mover a guia para esse grupo |
| Soltar uma guia na **barra de título de uma janela independente** | Criar um grupo com essa janela |
| Manter uma guia sobre a própria janela, perto de uma borda | Ver várias guias ao mesmo tempo na [exibição dividida](../../LAYOUTS.md) |
| Soltar uma guia **em qualquer outro lugar** | Voltar a ter uma janela independente no tamanho original |
| Arrastar a barra de título da janela ou a parte vazia da barra de guias | Mover o grupo inteiro |
| Soltar um grupo em outra barra de guias | Mesclar os dois grupos |
| Soltar uma janela em uma barra ou usar `+` | Adicionar a janela ao grupo na posição indicada pela marca |
| `Escape` ou clique com o botão direito durante o arraste | Cancelar sem alterar nada |
| Clicar duas vezes no nome do grupo | Renomear o grupo. Na primeira vez, clique com o botão direito em uma guia. |
| Manter o ponteiro sobre uma guia inativa | Visualizar a janela |
| Seta no fim de uma barra cheia, `Ctrl+Alt+↓` | Listar todas as guias. Use a roda do mouse para rolar a barra. |
| `×` ou clique com o botão do meio | Pedir ao aplicativo que feche a janela |
| Arrastar a parte vazia da barra até a borda superior, esquerda ou direita da tela | Maximizar o grupo ou encaixá-lo na metade correspondente |
| `Ctrl`+clique, `Shift`+clique | Selecionar várias guias para mover, fixar ou fechar de uma só vez |
| Clicar duas vezes em uma guia | Dar um nome à guia |
| Clicar com o botão direito em `+` | Abrir um aplicativo no grupo |
| Clique em `…` | as ações principais do grupo: separar uma janela, nomear, ordenar, maximizar, desfazer |
| Clicar com o botão direito nas guias selecionadas > *Pilha de guias* | Reuni-las sob um só nome: uma [pilha](../../TABS.md#stacks-tabs-folded-into-one). Clique no nome para recolhê-la ou expandi-la |
| Ao arrastar um arquivo, parar sobre uma guia | Mostrar a janela para soltar o arquivo nela. Na guia de uma janela do Explorador de Arquivos, o arquivo pode ser [solto na hora](../../TABS.md#carry-a-file-to-a-tab) |
| Clicar com o botão direito em uma guia | Fixar, colorir, ordenar, fechar várias guias, mudar a posição e o tamanho da barra, manter o grupo em primeiro plano, gerenciar Espaços e mais |
| **`Ctrl+Alt+M`** ou menu do ícone | Abrir o [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | Abrir o [alternador de janelas](../../INTEGRATION.md) com grupos e janelas em ordem de uso, do mais recente ao mais antigo |
| `Ctrl+Alt+↑` ou menu do ícone | Listar os Espaços |
| Clicar com o botão direito no ícone | Acessar [perfis de trabalho e regras](../../WORKSPACES.md), ajustar as configurações ou restaurar o último grupo desfeito |
| **`Ctrl+Alt+Shift+Q`** | **Restaurar tudo e sair** |

**[Manual completo das guias](../../TABS.md)** · [Exibição dividida](../../LAYOUTS.md)

| Visualização ao passar o ponteiro | Soltar uma guia em outra barra |
|---|---|
| ![Visualização de uma guia em segundo plano](../../images/preview-dark.png) | ![Uma guia arrastada de um grupo para outro com um cartão que indica o destino](../../images/move-dark.png) |

Durante o arraste, um pequeno cartão acompanha o ponteiro e informa o que vai acontecer quando você soltar o botão. Até lá, nada muda.

Ao mover ou redimensionar um grupo, só a janela ativa fica na tela. As outras aguardam fora da tela. Com uma única sombra ao redor do grupo, como no início, elas aguardam lá o tempo todo.

## Conceitos

|  |  |
|---|---|
| **Guia** | Uma janela representada na barra de guias |
| **Grupo** | Janelas que compartilham uma barra de guias e se movem juntas |
| **Pilha** | Algumas guias de um grupo reunidas sob um só nome |
| **Espaço** | Onde ficam os grupos e as janelas. Pode ser uma área de trabalho virtual do Windows ou, com [esta opção](../../SCREEN-SPACES.md), um dos Espaços que o TabSpace cria para cada monitor. |
| **Perfil de trabalho** | Arquivo em que você salva um layout com um nome para [restaurá-lo mais tarde](../../WORKSPACES.md). |

## Mission Control

Com `Ctrl+Alt+M` você vê tudo em uma tela. Na parte superior ficam os Espaços. Abaixo, aparecem os grupos do Espaço selecionado, suas guias e as janelas sem grupo. As visualizações são atualizadas em tempo real.

![Mission Control com os Espaços em cima e, embaixo, um grupo com duas guias visíveis e uma janela](../../images/real-mission.png)

| Ação | Efeito |
|---|---|
| Digitar | Pesquisar em todos os Espaços por aplicativo, título, grupo ou Espaço. `Enter` leva ao primeiro resultado. |
| Setas, `Tab`, `Enter` | Escolher um Espaço, cartão ou guia e ir até lá |
| Clicar em um Espaço | Ver o conteúdo sem mudar de Espaço. Clique de novo para ir até ele. |
| Clicar em um cartão ou guia | Ir até a janela no Espaço dela |
| Arrastar um grupo para um Espaço ou para `+` | Mover o grupo para lá ou para um novo Espaço |
| Arrastar uma guia ou janela para um grupo, uma janela, um Espaço ou uma área vazia | Entrar no grupo, criar um grupo, mudar de Espaço ou sair do grupo, conforme o destino |
| Parar sobre um Espaço durante o arraste | Mostrar os cartões desse Espaço para soltar o item em um deles |
| Arrastar uma guia dentro do cartão, `Ctrl+←` / `Ctrl+→` | Alterar a ordem das guias |
| Arrastar um grupo para outro grupo ou para uma janela | Juntar os dois |
| `Ctrl+S`, `Ctrl+O` | Salvar o Espaço selecionado como [perfil de trabalho](../../WORKSPACES.md) ou abrir os perfis de trabalho |
| `Ctrl`+clique, `Shift`+clique, `Space` | Selecionar várias janelas e arrastá-las juntas |
| Clique com o botão direito em uma guia, `Shift+F2` | Abrir o menu da guia ou dar um nome a ela |
| `F2`, duas vezes `Delete` | Renomear um Espaço ou grupo ou remover um Espaço vazio que não esteja na tela |
| `Escape` | Cancelar o arraste, depois limpar a pesquisa e por fim fechar sem alterações |

| Mover uma janela para outro Espaço | Mesclar dois grupos |
|---|---|
| ![Uma janela a caminho de outro Espaço com um cartão que indica o destino](../../images/real-mission-drag.png) | ![Um grupo arrastado para cima de outro](../../images/mission-control-join-light.png) |

O Mission Control abre no monitor do ponteiro. Depois de fechado, o Mission Control não executa nenhuma tarefa em segundo plano. Aplicativos que bloqueiam capturas de tela exibem o ícone no lugar da visualização e abrem como os outros. Para abrir o Mission Control com três dedos, veja [Gestos](../../GESTURES.md).

## Comandos e atalhos

- A paleta de comandos localiza comandos, guias abertas, grupos, Espaços e perfis de trabalho salvos. [Todos os comandos](../../COMMANDS.md).
- Em **Configurações** > **Atalhos de teclado** no menu do ícone, altere qualquer atalho ou atribua um a um perfil de trabalho, Espaço ou grupo. Os conflitos aparecem antes de salvar.
- Em **Configurações** > **Cantos, bordas e gestos**, escolha as ações do mouse e os aplicativos que ficam de fora. Todas as ações vêm desativadas. [Instruções](../../INPUTS.md).
- Com o TabSpace em execução, use `.\tabspace-cli.exe tabs next` em um terminal ou script. [Linha de comando](../../CLI.md).

## Espaços

Os gestos com quatro dedos, `Win+Ctrl+arrows` e a Visão de Tarefas funcionam como de costume. Grupos e barras de guias acompanham a mudança. Na lista, use as setas e Enter, um número ou um clique para ir para um Espaço. Use `F2` para renomeá-lo e a última linha para criar outro.

Ao mover um grupo, ele mantém as janelas, o nome, a posição e a guia ativa. Você continua no mesmo Espaço (para alterar esse comportamento, use `follow-moved-group`). Uma janela movida para outra área de trabalho pela Visão de Tarefas sai do grupo. Uma janela exibida em todas as áreas de trabalho não consegue acompanhar o grupo e também sai dele.

O TabSpace só cria, renomeia ou troca áreas de trabalho a seu pedido. Só é possível remover uma área de trabalho vazia pelo Mission Control. Essas funções usam interfaces não documentadas do Windows. Se uma atualização as tornar incompatíveis, não será possível mover grupos nem criar áreas de trabalho, mas as guias continuarão funcionando.

Para ter Espaços próprios em cada monitor, consulte [Espaços por monitor](../../SCREEN-SPACES.md). Essa opção vem desativada.

## Configurações

Clique com o botão direito do mouse no ícone ou edite `state\settings.txt`. O arquivo é lido na inicialização.

| Chave | Valores | Padrão |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (passe o ponteiro sobre a linha fina para exibir a barra) | `never` |
| `bar-width` | Largura das barras à esquerda ou à direita, de 120 a 400 | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Botão Fechar* (**Configurações** > **Grupos**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Layouts de ajuste ao apontar para Maximizar* | `windows` |
| `folder-drops` | `yes`, `no`: [Soltar arquivos na guia de uma pasta](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: cada guia mantém seu próprio tamanho, e o grupo assume o da guia mostrada; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (voltar à primeira guia depois da última), `no` | `yes` |
| `follow-moved-group` | `yes` (acompanhar o grupo ao movê-lo para outro Espaço), `no` | `no` |
| `restore-spaces` | `yes` (na inicialização, devolver ao Espaço de origem os grupos encontrados em outro), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (monitor em que o Mission Control abre) | `pointer` |
| `animations` | `yes`, `no`. Também fica desativado se o Windows não exibir animações. | `yes` |
| `language` | `en`, `system` ou o código de um arquivo da pasta `locales` | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | Um atalho como `Ctrl+Alt+Right` ou `Win+F6`, ou o valor `none` | Veja [acima](#guias-e-grupos) |
| `palette` | Como acima | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | Como acima | `none` |
| `tab-keys` | Por exemplo, `Ctrl+Win` com um número de 1 a 9 leva à guia correspondente. Também aceita `none`. | `none` |
| `color` | `program.exe blue`, uma linha por programa | Nenhum |
| `exclude` | Nome de um programa que nunca será agrupado, um por linha | Nenhum |
| `bar-theme`, `saved-theme`, `snap-layout` | **Configurações** > **Temas da barra de guias**; **Configurações** > **Aparência** > **Layouts personalizados** | Nenhum |
| `switcher`, `alt-tab`, `taskbar-groups`… | Veja [Integração](../../INTEGRATION.md#in-the-settings-file) | Tudo desativado, exceto o alternador de janelas |
| `screen-spaces`… | Veja [Espaços por monitor](../../SCREEN-SPACES.md#in-the-settings-file) | Desativado |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | Veja [Entrada](../../INPUTS.md#in-the-settings-file) | Desativado |

O Windows gera as visualizações diretamente das janelas em tempo real. O TabSpace não recebe a imagem, portanto não grava nem salva nada. Janelas que bloqueiam capturas de tela não têm visualização.

Com `regroup = applications`, o grupo é recriado com outra janela do mesmo programa quando a original não existe mais, por exemplo, após reiniciar o computador. Com `same-windows`, só entram as janelas que continuam abertas.

**Se você usava a versão 0.1.0**, as configurações e os grupos em `etat\` são lidos uma vez e copiados para `state\` com nomes em inglês. A pasta antiga é mantida para que você possa continuar usando a versão 0.1.0. Veja [Arquitetura](../../../ARCHITECTURE.md#data-of-version-010).

## Trocar de guia com três dedos

O TabSpace não altera as configurações do Windows. Acesse **Configurações > Bluetooth e dispositivos > Touchpad > Gestos avançados** e grave `Ctrl+Alt+→` para deslizar para a esquerda e `Ctrl+Alt+←` para deslizar para a direita. Mantenha os gestos de quatro dedos como estão, pois o Windows os usa para trocar de área de trabalho. Consulte as instruções e limitações em [Gestos](../../GESTURES.md).

<!-- Translation of README.md, version 9eb4f4b36dab. The English page prevails. -->
<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/readme/pt-BR-dark.svg">
  <img src="../../images/readme/pt-BR-light.svg" width="100%" alt="TabSpace — Guias para seus apps do Windows.">
</picture></p>

<p align="center"><strong>Reúna aplicativos diferentes em uma barra de guias, divida a tela e mova as janelas em conjunto.</strong><br>
Gratuito e de código aberto · Windows 11 x64 · Sem privilégios de administrador, conta ou telemetria.</p>

<p align="center">
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-setup.exe"><img src="../../images/readme/pt-BR-exe.svg" alt="Baixar instalador (.exe)"></a>
<a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/TabSpace-0.6.1-alpha.5-win-x64-portable.zip"><img src="../../images/readme/pt-BR-zip.svg" alt="Baixar versão portátil (.zip)"></a>
</p>

<p align="center"><strong>Estado: alfa · Arquivos sem assinatura digital</strong> · <a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.5">Notas da versão (v0.6.1-alpha.5)</a> · <a href="https://github.com/V1rg1lee/TabSpace/releases/download/v0.6.1-alpha.5/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
<a href="QUICKSTART.md#requisitos"><img src="https://img.shields.io/badge/Windows%2011-x64-4257C9" alt="Windows 11 x64"></a>
<a href="../../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/Rust-475569?logo=rust" alt="Escrito em Rust"></a>
<a href="../../../LICENSE"><img src="https://img.shields.io/badge/MIT-147D72" alt="MIT"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img src="https://img.shields.io/github/stars/V1rg1lee/TabSpace?style=flat&amp;label=%E2%98%85&amp;logo=github" alt="GitHub ★"></a><br>
Gostou do TabSpace? Apoie o desenvolvimento com uma estrela no GitHub.</p>

---

<p align="center"><a href="#recursos">Recursos</a> · <a href="#como-obter">Como obter</a> · <a href="QUICKSTART.md">Início rápido</a> · <a href="USER_GUIDE.md">Manual do usuário</a> · <a href="KNOWN-ISSUES.md">Problemas conhecidos</a> · <a href="#saiba-mais">Todos os manuais</a></p>

<details>
<summary>🌐 Ler em 21 idiomas</summary>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · Português (Brasil) · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · <a href="../tr/README.md">Türkçe</a> · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a> · <a href="../cs/README.md">Čeština</a> · <a href="../ar/README.md">العربية</a></p>
<!-- end of the languages -->

</details>

<p align="center"><a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><img src="../../images/readme/demo.svg" width="100%" alt="Ver a demonstração completa — Mission Control (2:06)"></a><br>
<a href="https://github.com/user-attachments/assets/448c2510-6e89-4dbe-80a5-44d6bff97854"><strong>Ver a demonstração completa</strong></a> · <em>Apresentação animada, com som.</em></p>

Dez janelas abertas e a que você precisa nunca está na frente. O TabSpace reúne as janelas relacionadas em uma barra de guias, **mesmo que sejam de aplicativos diferentes**. Você pode mover o editor, o terminal e a documentação juntos, redimensionar o conjunto ou levá-lo para outro Espaço. Depois, basta procurar uma janela pelo nome ou ver tudo em uma só tela.

- **Suas janelas continuam sendo janelas comuns.** O TabSpace não injeta código nelas, não as incorpora a outro programa nem é executado como administrador. Ao sair, elas voltam ao lugar.
- **É leve.** Um programa de 2 MB em Rust, cerca de 7 MB de memória privada com um grupo e nenhuma atividade mensurável em repouso. [Números](#consumo-de-memória-e-tempo-de-resposta).
- **Tudo fica no seu computador.** Não exige permissões de administrador nem conta. Não há código de rede nem telemetria. A edição portátil dispensa instalação.

> **Versão alfa.** Testada em apenas um computador. Primeiro, aprenda a sair com **`Ctrl+Alt+Shift+Q`**. Esse atalho restaura todas as janelas e fecha o TabSpace. Depois, leia os [problemas conhecidos](KNOWN-ISSUES.md).

## Como obter

É preciso ter o Windows 11 de 64 bits. Não são necessários componentes adicionais nem permissões de administrador.

Na [página de versões](https://github.com/V1rg1lee/TabSpace/releases), escolha um dos dois arquivos. Ambos contêm os mesmos programas.

- **Instalador** `TabSpace-0.6.1-alpha.5-win-x64-setup.exe` para instalar só na sua conta de usuário, escolher atalhos e opções, atualizar sem perder as configurações e desinstalar o programa.
- **Edição portátil** `TabSpace-0.6.1-alpha.5-win-x64-portable.zip` para extrair em uma pasta sua. Em seguida, execute `tabspace.exe`.

Os arquivos ainda não têm assinatura digital, então o Windows pode avisar que o fornecedor é desconhecido. O [início rápido](QUICKSTART.md) explica cada etapa, inclusive a verificação do arquivo. [Como escolher, atualizar e desinstalar](INSTALL.md)

**Compilação a partir do código-fonte.** Use Git, Rust 1.88 ou posterior e as ferramentas de C++ do Visual Studio.

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Um ícone aparece ao lado do relógio.

## Recursos

### Guias de vários aplicativos

Use `Ctrl+Alt+G` para reunir janelas em uma barra de guias. Solte uma janela na barra para adicioná-la e arraste uma guia para fora para separá-la. Você pode fixar, nomear, colorir e ordenar as guias, passar o ponteiro sobre uma delas para visualizar a janela ou selecionar várias para movê-las juntas. Aplicativos executados como administrador ficam de fora. [Guias](../../TABS.md)

![Um terminal é solto na barra de um grupo com um editor e um histórico. Um cartão indica onde ele vai ficar.](../../images/real-tabs.png)

### Exibição dividida

Veja de duas a oito guias de um grupo ao mesmo tempo, lado a lado, uma acima da outra ou em painéis dentro de painéis. Arraste os divisores para ajustar o tamanho. O grupo continua se movendo como um todo. [Exibição dividida](../../LAYOUTS.md)

![Editor e terminal lado a lado sob a mesma barra de guias](../../images/real-split.png)

### Mission Control

Com `Ctrl+Alt+M`, você vê todos os Espaços, grupos e janelas em uma tela, com visualizações em tempo real. Digite para pesquisar ou arraste um grupo para outro Espaço. [Como usar](USER_GUIDE.md#mission-control)

| Tudo em uma tela | De um Espaço para outro |
|---|---|
| ![Mission Control com os Espaços em cima e um grupo e uma janela embaixo](../../images/real-mission.png) | ![Uma janela a caminho de outro Espaço com um cartão que indica o destino](../../images/real-mission-drag.png) |

### Espaços próprios em cada monitor

O Windows troca a área de trabalho em todos os monitores de uma vez. Com esta opção, **você muda de Espaço em um monitor sem alterar o outro**. É um recurso experimental e vem desativado. [Guia e limitações](../../SCREEN-SPACES.md)

![Dois monitores. O principal mudou para o Espaço “Research” e o outro continua igual.](../../images/real-screens.png)

|  | Áreas de trabalho do Windows | Espaços por monitor |
|---|---|---|
| Quem cria | O Windows. O TabSpace move grupos entre as áreas de trabalho. | O TabSpace, em paralelo às áreas de trabalho do Windows |
| Como mudam | Todos os monitores juntos | Um monitor por vez ou todos juntos se estiverem vinculados |
| Como acessar | Quatro dedos, `Win+Ctrl+arrows` ou Visão de Tarefas | Mission Control, paleta de comandos, atalhos ou gestos à sua escolha |
| Barra de tarefas e Alt+Tab do Windows | Mostram as janelas da área de trabalho atual | Mostram todas as janelas. Ao escolher uma, você vai para o Espaço dela. |

### Perfis de trabalho

Salve os grupos, as posições e os layouts de um projeto com um nome para restaurá-los outro dia. O TabSpace mostra antes o que será movido. Só inicia os aplicativos que faltam se você pedir, não fecha nada e permite desfazer a restauração. [Perfis de trabalho](../../WORKSPACES.md)

![Visualização da restauração antes que qualquer janela seja movida](../../images/real-workspace.png)

### Tudo pelo teclado

Use `Ctrl+Alt+P` para localizar comandos, guias, grupos, Espaços e perfis de trabalho pelo nome. Com `Ctrl+Alt+S` você alterna entre grupos e janelas. É possível alterar todos os atalhos e usar a [linha de comando](../../CLI.md) em scripts. [Comandos](../../COMMANDS.md)

| Paleta de comandos | Atalhos de teclado |
|---|---|
| ![Paleta de comandos com o resultado da busca pelo nome de um perfil de trabalho](../../images/real-palette.png) | ![Tela em que é possível alterar todos os atalhos](../../images/shortcuts-light.png) |

### Recursos opcionais

Você decide quando ativar cada recurso. Todos têm um botão para voltar à configuração anterior.

- **`Alt+Tab` por grupo** e **um botão por grupo na barra de tarefas**. [Guia](../../INTEGRATION.md)
- **Cantos ativos, bordas da tela e gestos do mouse**. [Entrada](../../INPUTS.md), [touchpad](../../GESTURES.md)
- **Regras** para novas janelas, como “Adicionar terminais ao grupo *Development*”. [Regras](../../WORKSPACES.md)
- **Espaço próprio para tela cheia**, também pensado para máquinas virtuais. Foram feitas apenas simulações, **sem testes com máquinas virtuais reais**. [Detalhes](../../VIRTUAL-MACHINES.md)

## Quatro conceitos

|  |  |
|---|---|
| **Guia** | Uma janela representada na barra de guias |
| **Grupo** | Janelas que compartilham uma barra de guias e se movem juntas |
| **Espaço** | Onde ficam os grupos e as janelas. Pode ser uma área de trabalho do Windows ou um [Espaço de um monitor](../../SCREEN-SPACES.md). |
| **Perfil de trabalho** | Arquivo em que você salva um layout com um nome para restaurá-lo mais tarde. |

## Se algo der errado

Para mostrar uma guia, o TabSpace posiciona as outras janelas do grupo **logo além dos limites da tela**. Ele não fecha, minimiza nem oculta essas janelas. Por isso, é importante saber como trazê-las de volta.

|  |  |
|---|---|
| Você sai ou pressiona `Ctrl+Alt+Shift+Q` | Todas as janelas voltam ao lugar. |
| O TabSpace falha | Um processo de proteção separado restaura as janelas em poucos segundos. |
| Os dois processos param ao mesmo tempo | As janelas podem ficar fora da tela **até que** você clique duas vezes em `restore-windows.cmd` ou inicie o TabSpace novamente. |

Esses casos foram testados com janelas criadas para esse fim em um único computador. Não há garantias além desses testes. Salve seu trabalho como de costume. [Recuperação passo a passo](RECOVERY.md)

## Consumo de memória e tempo de resposta

Um grupo de três janelas em um computador, em 28 de dezembro de 2026. Duas execuções de cada programa, alternadamente.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Memória privada | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Mediana do tempo entre o clique na guia e a ativação da janela | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Mediana do tempo entre o clique e a mudança na tela | 45,7 / 45,7 ms | 177 / 175 ms |
| Distância entre os painéis ao arrastar a exibição dividida pela barra de título de um painel, percentil 95 | 22 / 22 px | **14 / 14 px** |

Interprete os números com cuidado. São de uma versão anterior. A 0.6.1-alpha.5 [só foi comparada à versão anterior](../../BENCHMARKS.md#security-and-performance-work-061-alpha5), com outros monitores (6,9 MB de memória e 62,1 ms até a mudança na tela). O [WindowTabs](https://github.com/leafOfTree/WindowTabs) tem recursos que o TabSpace não oferece, e seu consumo de memória inclui o ambiente de execução do .NET. Os números variam de um computador para outro. [Método e resultados completos](../../BENCHMARKS.md)

## Saiba mais

| Como usar |  |
|---|---|
| Primeiros passos | [Início rápido](QUICKSTART.md) · [Instalação, atualização e desinstalação](INSTALL.md) · [Manual do usuário](USER_GUIDE.md) · [Recuperação](RECOVERY.md) · [Problemas conhecidos](KNOWN-ISSUES.md) |
| Organização | [Guias](../../TABS.md) · [Exibição dividida](../../LAYOUTS.md) · [Perfis de trabalho e regras](../../WORKSPACES.md) · [Espaços por monitor](../../SCREEN-SPACES.md) · [Máquinas virtuais](../../VIRTUAL-MACHINES.md) |
| Controle | [Comandos](../../COMMANDS.md) · [Atalhos, cantos e bordas](../../INPUTS.md) · [Touchpad](../../GESTURES.md) · [Alternador de janelas, Alt+Tab e barra de tarefas](../../INTEGRATION.md) · [Linha de comando](../../CLI.md) |

| Sobre o projeto |  |
|---|---|
| Situação atual | [Status](../../STATUS.md) · [Compatibilidade](../../COMPATIBILITY.md) · [Medições](../../BENCHMARKS.md) · [Tudo pronto para a versão alfa?](../../READINESS.md) |
| Por dentro | [Arquitetura](../../../ARCHITECTURE.md) · [Formato dos perfis de trabalho](../../PROFILES.md) |
| Evolução | [Planos](../../../ROADMAP.md) · [Histórico de alterações](../../../CHANGELOG.md) |

## Participe

[Uma estrela no GitHub também ajuda outras pessoas a descobrir o TabSpace.](https://github.com/V1rg1lee/TabSpace)

[Relatar um problema ou sugerir uma ideia](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Contribuir, compilar e testar](../../../CONTRIBUTING.md) · [Relatar um problema de segurança](../../../SECURITY.md)

**Tradução.** A interface de referência está em inglês. Basta adicionar um arquivo de texto por idioma, sem precisar compilar. [Como traduzir](../../../TRANSLATING.md)

## Licença

A licença [MIT](../../../LICENSE) permite usar, alterar e distribuir o programa livremente desde que você mantenha o aviso de direitos autorais. Não há garantia. Consulte os [avisos](../../../THIRD-PARTY-NOTICES.txt) sobre componentes de terceiros nos executáveis.

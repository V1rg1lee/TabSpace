<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# Problemas conhecidos da versão 0.6.1-alpha.5

Esta versão alfa é usada por poucas pessoas e foi testada em **um único computador** (Windows 11, compilação 26300, dois monitores com 120 e 96 dpi). Lembre-se de [como recuperar as janelas](RECOVERY.md) e salve seu trabalho como de costume.

## O que pode dar errado

|  |  |
|---|---|
| Programa sem assinatura digital | O instalador e o TabSpace não têm certificado. O SmartScreen pode exibir um aviso na primeira execução e o Controle Inteligente de Aplicativos pode bloquear a abertura. |
| Instalador | Verificado em máquinas do GitHub (Windows Server 2025, um monitor) com janelas de teste. Apenas uma pessoa o testou manualmente no Windows 11. |
| Windows 10, ARM e outras compilações do Windows 11 | Sem testes. |
| Vários monitores | Somente a 120 e 96 dpi. As novidades da 0.6.1-alpha.4 e da alpha.5 foram testadas em um só monitor. |
| Recriação dos grupos após uma reinicialização real do Windows | Funcionou uma vez: os aplicativos foram abertos após a reinicialização e o grupo voltou. O teste não foi repetido. A inicialização do TabSpace com o Windows não foi testada. |
| Minimizar um grupo | Funciona no uso diário em um computador. A última correção é provável, não certa. |
| Atualização do Windows | Mover um grupo para outro Espaço depende de funções não documentadas do Windows. Se elas mudarem, o recurso poderá parar de funcionar. As guias continuarão funcionando. |
| TabSpace e processo de proteção encerrados ao mesmo tempo | As janelas podem ficar fora da tela até você executar `restore-windows.cmd` ou iniciar o TabSpace novamente. |
| Logo após abrir o menu Iniciar | Se você clicar em uma guia em menos de um décimo de segundo, o clique poderá ir para o menu. |
| Uma única sombra (ativada no início), guias com tamanho próprio | Testado com janelas de teste, em um só monitor. As guias que não são mostradas esperam fora dos monitores: se a barra de tarefas ou o próprio aplicativo fechar uma delas ali, o aplicativo poderá abrir fora de vista na próxima vez. Feche-a pela barra de guias |
| Falha do TabSpace com os Espaços por monitor ativados | O teste só passou 2 de 5 vezes, causa desconhecida, e não foi repetido desde então: ele precisa de dois monitores. Se uma janela continuar fora de vista, siga o [guia de recuperação](RECOVERY.md) |
| Abrir um aplicativo em um grupo pelo `+` | Em um teste, a janela abriu fora do grupo. A causa é desconhecida. |
| Barra de guias com atraso de 0,2 s | Ocorreu uma única vez e não se repetiu. A causa é desconhecida. |
| Redimensionamento rápido da exibição dividida com quatro painéis ou mais | O fundo aparece por um instante perto dos divisores (em 13% dos quadros com quatro painéis, em 32% com oito) e aplicativos que demoram a redesenhar o conteúdo exibem áreas em branco. |
| Arquivos soltos na guia de uma pasta | Testado apenas com o Explorador de Arquivos de um computador. Se nenhuma pasta for encontrada, nada acontece e os arquivos ficam onde estão. |
| Painéis dentro de painéis, pilhas, condições das regras, gestos de vários movimentos | Testado apenas com janelas de teste, em um único monitor. |
| Jogos em tela cheia | Ficam de fora. Jogos com proteção contra trapaças não foram testados. |
| Navegador em tela cheia com Espaço próprio | Não testado com Chrome, Edge ou Firefox. Testado com um vídeo no VS Code. |
| Narrador e outros leitores de tela | A barra de guias é lida como um único texto. No Mission Control, só o item selecionado é lido. |

## Recursos desativados por padrão

Esses recursos mudam o comportamento do Windows ou passaram por menos testes. Só são ativados se você quiser e [podem ser desativados separadamente](RECOVERY.md#restaurar-o-padrão-do-windows).

- **Espaços por monitor** e **Espaços próprios para tela cheia** são experimentais. Como o Windows não oferece esses recursos, o TabSpace os simula movendo as janelas para fora da tela. A barra de tarefas e o Alt+Tab do Windows continuam mostrando todas as janelas. A desconexão de um monitor só foi simulada, sem desconectar o cabo.
- O TabSpace identifica **máquinas virtuais** pelo nome do programa. **Não houve testes com sessões reais do VirtualBox, VMware ou Hyper-V nem com sessões remotas reais.**
- **Alt+Tab** controlado pelo TabSpace e **um botão por grupo** na barra de tarefas.
- Cantos, bordas, gestos, regras automáticas e inicialização com o Windows.
- **Cada guia mantém seu próprio tamanho**.

## Ativado no início, embora pouco testado

- **Layouts de ajuste ao apontar para Maximizar**: os do Windows 11 são experimentais. Os do TabSpace podem ser escolhidos em **Configurações** > **Aparência**.
- **Manter uma única sombra ao redor do grupo**, **Soltar arquivos na guia de uma pasta**: **Configurações** > **Grupos**.

## Limites intencionais

- **Aplicativos executados como administrador**: o Windows não permite que o TabSpace mova essas janelas, por isso elas ficam de fora.
- O Snap Assist do Windows oferece também as outras guias do grupo.
- Um perfil de trabalho não consegue distinguir duas janelas do mesmo navegador. Ele avisa antes de agir.

## Idiomas

A interface está disponível em inglês e em vinte traduções. Elas foram verificadas por programas e visualizadas em um computador, mas **ainda não foram lidas por falantes nativos**. [Correções são bem-vindas](../../../TRANSLATING.md). Os nomes das teclas continuam em inglês. Em árabe, a interface é disposta da direita para a esquerda; ela só foi testada com janelas de teste, sem um teclado árabe.

## Saiba mais

[Compatibilidade por aplicativo](../../COMPATIBILITY.md) · [Status e prioridades](../../STATUS.md) · [Medições](../../BENCHMARKS.md)

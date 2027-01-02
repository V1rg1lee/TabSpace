<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Recuperação

Para mostrar uma guia, o TabSpace move as outras janelas do grupo para logo além dos limites da tela. Elas continuam sendo janelas comuns de seus aplicativos, que seguem funcionando se o TabSpace parar. Uma janela que ficar fora da tela só ficará visível quando voltar ao lugar. O TabSpace faz isso ao sair. Em caso de falha, um processo de proteção separado assume a tarefa. Se isso não bastar, siga as instruções abaixo.

## Tente nesta ordem

|  | Ação | Resultado |
|---|---|---|
| 1 | Pressione **`Ctrl+Alt+Shift+Q`**. | Todas as janelas voltam ao lugar e o TabSpace fecha. |
| 2 | Ícone ao lado do relógio > **Restaurar tudo e sair** | O mesmo resultado. |
| 3 | Se você instalou o programa, vá ao menu Iniciar > **Restaurar minhas janelas (TabSpace)**. Também pode clicar duas vezes em **`restore-windows.cmd`** na pasta do programa ou executar `.\tabspace.exe restore`. | O mesmo resultado, por fora do programa. Se o TabSpace não estiver mais em execução ou não responder em três segundos, as janelas serão restauradas com base no registro de recuperação. |
| 4 | Encerre `tabspace.exe` no Gerenciador de Tarefas (`Ctrl+Shift+Esc`). | O processo de proteção restaura as janelas em poucos segundos. |
| 5 | Inicie `tabspace.exe` novamente e saia. | Ao iniciar, o programa recupera as janelas que ficaram fora da tela após um encerramento inesperado. |

Se só faltarem as janelas dos outros Espaços de um monitor, escolha o ícone > **Mostrar janelas de todos os Espaços**. O TabSpace continua em execução.

## Se ainda faltar uma janela

Use apenas os recursos do Windows, sem o TabSpace.

1. Vá até a janela com `Alt+Tab` ou clique no botão dela na barra de tarefas.
2. Use `Win+Shift+←` ou `Win+Shift+→` para mover a janela ativa para outro monitor. Para maximizar, pressione `Win+↑`.
3. Use `Win+Tab` para ver se ela está em outra área de trabalho.

Se o processo do aplicativo terminou e ele sumiu da barra de tarefas, o aplicativo fechou por conta própria. O TabSpace só fecha uma janela quando você pede.

## Depois de reiniciar o computador

As janelas anteriores já não estão abertas, como de costume. Os grupos são recriados quando você abre os mesmos aplicativos. Para evitar isso, inclua `regroup = no` em `state\settings.txt`.

## Se a instalação ou a desinstalação parar

Nada muda até que o TabSpace seja fechado e todas as janelas voltem ao lugar. A mensagem informa o que falta.

1. **O TabSpace ainda está em execução.** Siga os passos 1, 2 e 4 acima e tente novamente.
2. **Algumas janelas podem não ter voltado ao lugar.** Siga o passo 3 ou 5 e tente novamente. Se a mensagem voltar, verifique suas janelas como descrito acima. Se todas estiverem visíveis, renomeie `state\journal.txt` e tente novamente.

Não exclua a pasta do TabSpace enquanto alguma janela estiver fora da tela. Ela contém os arquivos necessários para recuperá-la.

## Se as configurações impedirem a inicialização

1. Saia do TabSpace.
2. Renomeie a pasta `state` ao lado de `tabspace.exe`. Na próxima inicialização, o programa criará uma pasta com as configurações padrão.
3. A pasta antiga mantém seus grupos, regras e perfis de trabalho (`state\profiles`). Copie de volta o que precisar.

Linhas danificadas nas configurações ou em um arquivo de idioma são ignoradas e não impedem a inicialização.

## Restaurar o padrão do Windows

| Opção desativada por padrão | Onde desativar |
|---|---|
| Alt+Tab abre o alternador de janelas e a barra de tarefas mostra grupos | Ícone > **Configurações** > **Alternador de janelas e Windows** > **Restaurar o padrão do Windows** |
| Espaços próprios em cada monitor | Ícone > **Configurações** > **Espaços** |
| Cantos, bordas e gestos | Ícone > **Configurações** > **Cantos, bordas e gestos** |
| Iniciar com o Windows | Ícone > **Configurações** > **Geral** > **Iniciar com o Windows** |

## Relatar o problema

[Abra uma ocorrência](https://github.com/V1rg1lee/TabSpace/issues/new/choose) com a última ação realizada e a versão. O arquivo `state\diagnostic.log` pode ajudar. Ele contém nomes de programas, posições e horários, sem títulos. **Leia o arquivo antes de enviá-lo** e não envie o restante da pasta `state`.

## O que foi testado

O programa foi encerrado à força durante o arraste, a troca de área de trabalho, o uso da tela cheia e a restauração de um perfil de trabalho. Também foram testados o encerramento dos dois processos em sequência, a desconexão simulada de um monitor e registros danificados. Tudo em um único computador com janelas de teste. Se o TabSpace **e** o processo de proteção forem encerrados ao mesmo tempo, as janelas só voltarão após o passo 3 ou 5.

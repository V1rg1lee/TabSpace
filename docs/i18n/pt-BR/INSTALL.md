<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Instalação, atualização e desinstalação

As duas edições incluem os mesmos dois programas e funcionam no Windows 11 de 64 bits sem permissões de administrador.

|  | Instalador | Edição portátil |
|---|---|---|
| Arquivo | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Indicação | Para a maioria das pessoas | Para usar em um pendrive, experimentar ou usar em um computador que não permite instalações |
| Local | `%LocalAppData%\Programs\TabSpace` ou uma pasta à sua escolha | A pasta onde você extrair o arquivo |
| Atalhos e inicialização com o Windows | Você escolhe durante a instalação | A opção de iniciar com o Windows fica em **Configurações** > **Geral** do TabSpace |
| Configurações | Na pasta `state` ao lado do programa | Igual à edição instalada |
| Atualizar | Executar o novo instalador | Substituir os arquivos e manter `state` |
| Remover | **Configurações > Aplicativos > Aplicativos instalados** | Excluir a pasta |

Nenhuma das edições tem assinatura digital. O Windows pode avisar que o fornecedor é desconhecido. [Veja o que fazer](QUICKSTART.md#2-iniciar). Nunca desative uma proteção do Windows para executar o programa.

## Instalador

O instalador pergunta primeiro em que idioma deve aparecer. O idioma do TabSpace é escolhido em uma página posterior.

Escolha uma pasta e depois uma configuração inicial.

- **Padrão.** Guias, exibição dividida, Mission Control e atalhos de teclado. `Alt+Tab` e a barra de tarefas continuam como estão.
- **Avançada.** Além dos recursos da opção Padrão, `Alt+Tab` mostra seus grupos e cada grupo tem um botão na barra de tarefas.

![Página do instalador em que se escolhe a configuração inicial](../../images/installer.png)

Na página seguinte, escolha separadamente os atalhos, a inicialização com o Windows, `Alt+Tab`, a barra de tarefas e o recurso experimental [Espaços por monitor](../../SCREEN-SPACES.md), desativado nas duas configurações. Você pode alterar todas as opções depois nas **Configurações** do TabSpace. O [Espaço próprio para tela cheia](../../SCREEN-SPACES.md) é configurado no próprio TabSpace, pois você precisa escolher os aplicativos que vão usá-lo.

O instalador não adiciona serviços nem drivers, não instala nada para os outros usuários do computador e não exige reinicialização.

## Atualizar

Execute o instalador da nova versão. Ele mantém a pasta, as configurações, os grupos, os perfis de trabalho, o idioma e as opções sem perguntar de novo. Só o idioma do próprio instalador é perguntado a cada vez.

Se o TabSpace estiver em execução, primeiro ele restaura todas as janelas e fecha, como ao pressionar `Ctrl+Alt+Shift+Q`. O instalador verifica se isso aconteceu. Caso contrário, **nada é alterado**. O instalador nunca força o encerramento do TabSpace. Os grupos são recriados na próxima inicialização.

## Desinstalar

Acesse **Configurações > Aplicativos > Aplicativos instalados > TabSpace > Desinstalar**. O TabSpace restaura todas as janelas e fecha. Se houver a possibilidade de alguma janela ainda estar fora da tela, a desinstalação é interrompida e os arquivos necessários para recuperá-la são mantidos. Consulte [Recuperação](RECOVERY.md).

Suas configurações, grupos e perfis de trabalho são mantidos, a menos que você escolha excluí-los. Se instalar o TabSpace na mesma pasta, ele voltará a encontrá-los. Arquivos que o TabSpace não criou nunca são excluídos.

## As duas edições no mesmo computador

Só uma cópia do TabSpace pode ser executada por vez, seja qual for a edição. Iniciar a segunda abre, na primeira, a lista das janelas que podem ser agrupadas.

O instalador preserva a cópia portátil e as configurações dela no local de origem e não permite instalar por cima. Para transferir as configurações, saia do TabSpace e copie a **pasta `state`** da edição portátil para a pasta da edição instalada. Ative **Iniciar com o Windows** na cópia que pretende usar. O Windows mantém uma única entrada de inicialização para as duas.

## Instalação silenciosa

| Opção do instalador | Efeito |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Instala sem exibir janelas. O código 0 indica conclusão. Outro código indica que nada foi alterado. |
| `/DIR="C:\My folder"` | Define a pasta de destino. |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | Ativa somente as opções indicadas na primeira instalação. |
| `/LANG=en` | Define o idioma. |
| `/LOG="file"` | Registra as ações realizadas. O arquivo contém caminhos do seu computador. |

O desinstalador `unins000.exe`, na pasta do TabSpace, também aceita a primeira e a última opção, além de `/REMOVESETTINGS=yes`.

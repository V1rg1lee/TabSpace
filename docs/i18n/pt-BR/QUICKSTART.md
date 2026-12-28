<!-- Translation of docs/QUICKSTART.md, version a413ebbe21b1. The English page prevails. -->
# Início rápido

Do download ao primeiro grupo, você leva cerca de dez minutos. Não precisa saber programar.

## Requisitos

- **Windows 11 de 64 bits** em um processador Intel ou AMD. O programa não foi testado no Windows 10 nem em ARM.
- Não é preciso ter permissões de administrador, pacote do Visual C++ ou conta.

O TabSpace é uma **versão alfa testada em um único computador**. Antes de experimentar, salve seu trabalho e leia os [problemas conhecidos](KNOWN-ISSUES.md).

## 1. Baixar

<!-- before the release -->
> **Ainda não foi publicado.** A primeira versão estará na página indicada abaixo. Até lá, só é possível [compilar o TabSpace a partir do código-fonte](README.md#como-obter).
<!-- end -->

1. Abra a [página de versões](https://github.com/V1rg1lee/TabSpace/releases). É o único local onde o projeto publica seus arquivos. Baixe `SHA256SUMS.txt` e um dos dois arquivos a seguir. Ambos contêm os mesmos programas.
   - `TabSpace-<version>-win-x64-setup.exe` é o **instalador**, indicado para a maioria das pessoas.
   - `TabSpace-<version>-win-x64-portable.zip` é a edição **portátil**, que não instala nada. [Qual escolher?](INSTALL.md)
2. **Verifique o arquivo.** Na pasta do download, clique com o botão direito do mouse em uma área vazia, escolha **Abrir no Terminal** e execute o comando abaixo.

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   O resultado deve ser igual ao valor em `SHA256SUMS.txt`, sem diferenciar maiúsculas de minúsculas. Se for diferente, exclua o arquivo.
3. Somente na edição portátil, clique com o botão direito do mouse no arquivo compactado e escolha **Extrair Tudo…**. Use uma pasta sua, como `Documents\TabSpace`. Evite `Program Files` porque o TabSpace salva as configurações junto ao programa.

## 2. Iniciar

- **Instalador.** Clique duas vezes nele e siga as instruções. Na dúvida, mantenha a opção **Padrão**. Você pode alterar tudo depois.
- **Edição portátil.** Clique duas vezes em `tabspace.exe` na pasta extraída.

Um ícone aparece ao lado do relógio. Se estiver oculto atrás da seta `^`, arraste-o para fora para mantê-lo à vista.

**O Windows pode avisar que o fornecedor é desconhecido**, pois o programa não tem assinatura digital. Se a verificação acima deu certo, escolha **Mais informações** e depois **Executar assim mesmo**. Se o Controle Inteligente de Aplicativos ou uma política da empresa impedir a execução sem oferecer essa opção, não será possível usar o TabSpace nesse computador. Não desative nenhuma proteção do Windows para isso.

## 3. Saiba como sair

| Objetivo | Como fazer |
|---|---|
| Restaurar todas as janelas e sair | **`Ctrl+Alt+Shift+Q`** ou ícone > **Restaurar tudo e sair** |
| Fazer o mesmo se nada responder | Menu Iniciar > **Restaurar minhas janelas (TabSpace)** ou `restore-windows.cmd` ao lado de `tabspace.exe` |

Nos dois casos, seus aplicativos continuam abertos. Leia [Recuperação](RECOVERY.md).

## 4. Criar um grupo

1. Abra duas ou três janelas, por exemplo, um navegador, uma pasta e um documento de texto.
2. Pressione **`Ctrl+Alt+G`**. Selecione as janelas com as setas e Space. Depois, pressione Enter.
3. Uma barra aparece acima das janelas com uma guia para cada uma. Clique em uma guia ou alterne entre elas com `Ctrl+Alt+→` e `Ctrl+Alt+←`.

Arraste o grupo pela barra de guias. Todas as janelas se movem juntas. Experimente também estas ações.

| Objetivo | Como fazer |
|---|---|
| Adicionar uma janela | Arraste-a pela barra de título e solte-a na barra de guias. |
| Separar uma janela | Arraste a guia para fora da barra. |
| Ver duas janelas ao mesmo tempo | Arraste uma guia sobre a própria janela, perto de uma borda. Quando a área ficar azul, solte para abrir a [exibição dividida](../../LAYOUTS.md). |
| Ver mais opções | Clique com o botão direito do mouse em uma guia. |

![Um terminal é solto na barra de um grupo. Um cartão indica onde ele vai ficar.](../../images/real-tabs.png)

## 5. Ver tudo

Pressione **`Ctrl+Alt+M`** para abrir o Mission Control. Os Espaços ficam na parte superior e os grupos e janelas logo abaixo. Clique em uma janela para ir até ela, arraste-a para outro Espaço ou digite para pesquisar. Pressione `Escape` para fechar.

| Teclas | Função |
|---|---|
| `Ctrl+Alt+P` | Paleta de comandos. Digite o que quer fazer. |
| `Ctrl+Alt+S` | Alternador de janelas. Os grupos e janelas usados por último aparecem primeiro. |

No menu do ícone, escolha **Atalhos de teclado…** para alterar qualquer atalho ou **Idioma…** para mudar o idioma.

## Recursos desativados por padrão

No menu do ícone, você pode ativar `Alt+Tab` por grupo, um botão por grupo na barra de tarefas, cantos, bordas, gestos, regras automáticas, Espaços próprios em cada monitor, um Espaço próprio para tela cheia e a inicialização com o Windows. [Recursos e limitações](KNOWN-ISSUES.md#recursos-desativados-por-padrão)

## Desinstalar

- **Edição instalada.** No Windows, acesse **Configurações > Aplicativos > Aplicativos instalados > TabSpace > Desinstalar**. Você poderá escolher se quer excluir as configurações também.
- **Edição portátil.** Se ativou **Iniciar com o Windows**, desative a opção no menu. Saia com `Ctrl+Alt+Shift+Q` e exclua a pasta. Suas configurações e perfis de trabalho ficam na subpasta `state`. Guarde uma cópia se pretende voltar a usar o programa.

[Mais informações](INSTALL.md#desinstalar)

## Se algo der errado

Se alguma janela estiver fora da tela, consulte [Recuperação](RECOVERY.md). Depois, [relate o problema](https://github.com/V1rg1lee/TabSpace/issues/new/choose) informando sua última ação, a versão que aparece no nome do arquivo e o que você observou. Não inclua capturas de tela pessoais nem títulos de documentos.

Continue no [manual do usuário](USER_GUIDE.md).

# Lab

Uma **bancada de pesquisa**. Um estudo reúne uma pergunta, os ativos sobre os quais ela é feita, cada execução lançada para respondê-la, as tabelas, os arquivos baixados e o relatório. Você mesmo executa as análises, ou entrega um objetivo a um agente que usa as mesmas.

O Lab não adiciona um motor próprio para o que o app já faz: as estatísticas vêm do Quant Tools, os sinais do Scanner, as estratégias do Backtest, os dados de empresas do Fundamentals, as tabelas do Editor. Ele precisa do **Historical Data** e do **Editor** instalados.

O Lab serve para pesquisa. Ele não envia nenhuma ordem e não mexe nos bots de trading.

## Estudos

**Lab → Novo estudo** começa de um estudo em branco ou de um modelo:

| Modelo | Pede | Pergunta que define |
|---|---|---|
| Testar uma ideia | um conjunto de dados | Este padrão ou esta regra se manteve no histórico do ativo? |
| Descobrir um ativo | um conjunto de dados | Quais são as características deste ativo? |
| Encontrar ativos que se comportam de forma semelhante | um conjunto de dados | Quais ativos se movem com ele ou compartilham seu perfil? |
| Pesquisa fundamental | uma empresa | O que dizem seus índices, sua receita, suas margens e seu crescimento? |
| Analisar um conjunto de ativos | um universo | Quais ativos do conjunto se destacam? |

Um modelo preenche a pergunta, anexa os ativos, coloca suas ações sugeridas no topo do catálogo e escreve um objetivo de agente que você pode editar. Nada começa sozinho.

Os estudos ficam em **pastas** (aninhadas), levam **tags** e podem ser pesquisados, movidos, duplicados e arquivados. Um estudo arquivado é somente leitura. Excluir um estudo exclui suas execuções, peças e notas; duas caixas de seleção decidem se suas tabelas (sua pasta do Editor) e seus objetos temporários em outros módulos vão junto.

## Universos

Um **universo** é uma lista com nome de instrumentos (símbolo, provedor, timeframe) com um intervalo de datas. A biblioteca (**Lab → Universos**) é compartilhada: um universo pode ser anexado a vários estudos, e um estudo pode conter vários.

**Adicionar instrumentos** abre o mesmo seletor de Charts: pesquise em todas as fontes das quais o Historical Data pode baixar, ou pegue um instrumento recente, favorito ou armazenado, e marque um ou mais timeframes para cada um. As linhas podem ser reordenadas ou removidas, e **Duplicar** copia um universo.

**Início** e **Fim** definem o intervalo mais amplo que o universo contém; um fim vazio significa até agora. Sem uma data de início nada é baixado, e as execuções leem o que já está armazenado.

A tabela mostra, para cada instrumento, o intervalo e o número de barras armazenadas, e seu estado: pronto, a baixar, baixando ou download falhou com o motivo.

Você não precisa preparar os dados antes: uma execução iniciada a partir do Lab baixa as barras que faltam pelo Historical Data, espera por elas e então começa. **Baixar** faz isso com antecedência. Só a parte do intervalo que não está armazenada é buscada. Excluir um universo mantém as barras no Historical Data.

O Lab não lê nenhum arquivo por conta própria. Importe primeiro um CSV no Historical Data, depois escolha-o em **Armazenados**.

### Escopo das execuções

No fim da aba **Universo** de um estudo, **Escopo das execuções** restringe cada execução desse estudo, à mão ou pelo agente:

- um intervalo de datas dentro do intervalo do universo. Uma data vazia usa a do universo;
- dias da semana e sessões intradiárias. As sessões não se aplicam a barras de um dia ou mais;
- datas a manter exclusivamente, ou a deixar de fora.

Um backtest só abre operações dentro do escopo. Qualquer outra ação lê apenas as barras dentro dele. O resultado de uma execução informa o escopo usado.

## Ações

A aba **Ações** lista o catálogo. Escolha uma ação, marque os conjuntos de dados, preencha o formulário, execute.

| Família | Ações |
|---|---|
| Descobrir | Perfil do ativo (retorno, risco, distribuição, regime de volatilidade, tendência, sazonalidade, liquidez), Ativos semelhantes |
| Quant e estatística | Risco, Estatística, Volatilidade, Regimes, Pares, Cesto, Carteira, Regressão, Alvo de vol |
| Probabilidades e eventos | Eventos (o que se seguiu a uma condição), Kelly, Risco de ruína |
| Sinais | Análise de sinal: onde um sinal do Scanner se verificou no histórico de cada ativo, e o que se seguiu |
| Ideias | Backtest: uma estratégia sobre cada ativo |
| Fundamentos | Fundamentos de uma empresa, Empresas lado a lado, Série macro |
| Código | Script Python, veja [Sandbox de código](#code-sandbox) |

Os campos de porcentagem recebem porcentagens: digite `2` para 2 %, `95` para uma confiança de 95 %.

### Sinais e estratégias sem sair do formulário

**Análise de sinal** recebe um sinal salvo no Scanner, ou um construído no formulário: um evento (movimento, gap, nova máxima ou mínima, pico de volume, expansão de range), um padrão de candles (engolfo, pin bar, inside bar, rompimento, consolidação e outros) ou um momento do dia ou da semana. **Criá-lo também no Scanner** cria uma colmeia com esses ativos e um alerta ativado, que depois notifica a cada ocorrência.

**Backtest** recebe uma estratégia salva no módulo Backtest, executada pelo motor dele, ou uma regra construída no formulário: entrar quando uma condição dispara, manter por N barras, com stop e alvo opcionais. Essa regra roda no Lab sobre as barras armazenadas. A condição é avaliada no fechamento de uma barra, a entrada é feita na abertura da seguinte, e o resultado informa as premissas de custo que usou.

### Ler um resultado

Um resultado abre com seus números principais, depois gráficos e tabelas. Eventos, Análise de sinal, Backtest, Pares e Ativos semelhantes acrescentam **uma frase de veredito** em relação a uma referência (uma barra qualquer, buy and hold, um teste de cointegração), com a regra que o produziu. Com casos de menos, o veredito diz isso em vez de concluir.

Ativos que não negociam no mesmo calendário são comparados em um relógio mais amplo, e o resultado o nomeia.

### Todos os ativos de uma vez

Uma ação que recebe um conjunto de dados pode rodar sobre **cada ativo** de um universo, até 100. A comparação alinha os ativos em uma tabela: ordene, escolha as colunas, exporte como CSV ou salve como tabela do estudo. Um ativo que falha é listado com o motivo e não interrompe os outros.

A partir de um ranking de Ativos semelhantes, marque linhas para parear uma com o ativo alvo, traçar o perfil delas ou salvá-las como um novo universo.

## Tabelas

Uma tabela de um estudo é um **banco de dados do Editor**, guardado na pasta do Editor `Lab/<estudo>`. A aba Tabelas as lista e **Abrir no Editor** dá as visualizações, ordenações e filtros do Editor. Existe uma única cópia, então uma edição de um lado é a mesma edição do outro.

## Peças e vínculos

As **peças** são os arquivos de um estudo: uploads, páginas obtidas de uma URL, exportações, scripts e o que eles produziram. O visualizador mostra PDF, HTML, Markdown, CSV, JSON, imagens e texto. Uma página HTML obtida é exibida sem scripts e sem acesso à rede. Marque várias peças para excluí-las de uma só vez.

Os **objetos ligados** são objetos de outros módulos em que o estudo se apoia: um documento, um conjunto de dados, um backtest salvo, uma estratégia, um indicador, um sinal, alerta ou colmeia do Scanner, uma lista de gráficos. Desvincular nunca exclui o objeto. Um objeto excluído no próprio módulo aparece como «em falta».

Os **objetos temporários** são os que uma execução criou em outro módulo para este estudo. Lá eles se chamam `lab:<código do estudo>/...`, para que possam ser distinguidos. **Manter** torna um deles permanente e remove o prefixo. Eles podem ser excluídos um a um, por execução ou todos de uma vez; nada é excluído sem um pedido.

## Agente {#agent}

A aba **Agente** recebe um objetivo de pesquisa. A execução trabalha no servidor: feche a página e volte, o fluxo é reproduzido desde o início. Você pode enviar uma instrução enquanto ela trabalha (ela é lida no fim da rodada em curso), pausar, retomar, parar e continuar uma execução terminada com um acompanhamento. Uma execução interrompida por um reinício do servidor pode ser retomada.

O agente usa os provedores, modelos, personas, memória e servidores MCP externos do [módulo Agent](/pt/modules/agent). Nenhum provedor vem pré-selecionado, e o Lab não funciona como agente até que um esteja configurado lá. A parte manual do Lab não precisa de nenhum.

O que ele faz em uma execução:

- executa as ações do catálogo, uma a uma ou em lote, e lê os resultados;
- cria e preenche tabelas;
- obtém páginas web como peças e as lê;
- executa Python no sandbox quando ele está iniciado;
- mantém uma página **Plano e notas** na pasta do Editor do estudo (objetivo, plano, decisões, progresso, constatações, perguntas em aberto), relida a cada retomada;
- inicia **subagentes** para tarefas delimitadas. Cada um trabalha no próprio contexto e devolve um resultado curto;
- escreve o relatório, com uma fonte para cada número.

Um resultado de ferramenta longo demais para o contexto é guardado como peça e lido em partes. Execuções longas são compactadas em um resumo.

### Acesso

**Acesso além do Lab** define o que uma execução pode alcançar fora do estudo:

- **Pesquisa Lab** (padrão): lê todos os módulos exceto os de trading (corretoras, ordens, bots), cria em Lab, Editor, Scanner, Backtest, Charts, Quant Tools, Fundamentals e Historical Data, não exclui nada fora do estudo. Seus níveis podem ser alterados em **Configurações → MCP**, no token chamado «Lab research».
- **Um dos meus tokens**: os módulos e níveis de um token MCP que você escolhe.
- **Só o Lab**: o estudo, suas ações, tabelas, peças e notas.

**Modo automático** desligado: toda escrita fora do estudo pergunta a você antes, seja o que for que a persona permita. Ligado: as criações passam. Uma exclusão pergunta nos dois casos.

### Configurações da execução

Por estudo: o modelo do agente principal, dos subagentes e dos resumos, o nível de raciocínio, a janela de contexto e o limiar de compactação, o máximo de tokens de saída, as rodadas de ferramentas por execução e por subagente, os subagentes ao mesmo tempo, o cache do prompt e um limite por execução em tokens de saída ou em dólares. **Consumo do agente** mostra tokens, leituras e escritas de cache, requisições e custo por execução, por papel e por modelo.

## Grafo

A aba **Grafo** desenha o percurso de um estudo em faixas: entradas (conjuntos de dados, fontes web), execuções, o que os agentes iniciaram, saídas (tabelas, peças, objetos em outros módulos), relatório. Ele é construído a partir das execuções e dos vínculos, e se atualiza enquanto uma execução trabalha. Clique em um nó para abrir a execução, a tabela, a peça ou o objeto no seu módulo.

## Relatório

A aba **Relatório** contém um relatório Markdown por estudo. Há três maneiras de preenchê-lo, e elas se combinam:

- **Escrever com IA** inicia o agente do estudo. Ele lê o relatório atual, as notas e todos os resultados, depois escreve o relatório completo, ou completa o que já existe. A página mostra o texto à medida que é escrito. Isso requer um agente configurado, veja [Agente](#agent).
- **Inserir resultados em bruto** faz um rascunho a partir das execuções, tabelas e peças. Ele pergunta antes de substituir um relatório que já tem conteúdo.
- Edite-o à mão.

Uma fonte é citada com `[run:<id>]`, `[group:<id>]` (um lote), `[piece:<id>]` ou `[table:<id>]` e aparece como um link numerado para ela. Exportação em Markdown, texto ou PDF.

### Gráficos em um relatório

Um bloco de código delimitado da linguagem `chart` desenha um gráfico. Ele nomeia uma fonte do estudo, nunca os números, de modo que um gráfico sempre mostra o que sua fonte contém:

````md
```chart
{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"], "title": "Sharpe by asset"}
```
````

| Fonte | Bloco |
|---|---|
| Um gráfico de uma execução | `{"run": "<id>", "chart": "equity"}` |
| Um número principal de um lote, uma barra por ativo | `{"group": "<id>", "y": "max_drawdown"}` |
| Colunas de uma tabela | `{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"]}` |
| Colunas de uma peça CSV | `{"piece": "<id>", "kind": "line", "x": "time", "y": ["rsi"]}` |
| Uma imagem, por exemplo uma feita por um script | `{"piece": "<id>"}` |

O próprio agente escreve esses blocos. Os gráficos aparecem na página e no PDF; um que não pode ser desenhado diz o motivo.

## Sandbox de código {#code-sandbox}

Para o que o catálogo não cobre, um estudo pode executar um **script Python**. O sandbox é um contêiner separado e opcional. Sem ele, o resto do Lab funciona.

Inicie-o no host (o comando também aparece em **Definições do Lab**, com um botão de cópia):

```bash
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core
```

- O script recebe os conjuntos de dados, tabelas e peças que você marca, em `data/`, `tables/` e `pieces/`, listados em `inputs.json`. Ele escreve em `out/`. Os arquivos escritos ali viram peças, e os arquivos CSV podem virar tabelas.
- O contêiner não tem rede, nem acesso ao banco de dados, nem segredo algum. Ele também não pode chamar o app.
- Limite de tempo por execução: 120 s por padrão, 1800 s no máximo. Memória e CPU são limitadas por `OTW_LAB_SANDBOX_MEM` (2 GB) e `OTW_LAB_SANDBOX_CPUS` (2).
- Instalados: pandas, numpy, scipy, statsmodels, scikit-learn, matplotlib, pyarrow. Adicione pacotes em **Definições do Lab → Pacotes extra** e depois rode o comando de novo para reconstruir a imagem. A rede só é usada no build.

O script e sua saída são guardados como peças da execução, então um cálculo pode ser relido e executado de novo.

O código só é iniciado a partir do app: a execução de scripts não está no catálogo MCP.

## A partir de um agente externo

Os estudos, universos, ações, execuções, tabelas, peças, vínculos, grafo e relatório do Lab estão no [catálogo MCP](/pt/config/ai-agents), sob o módulo `lab` de um token. Um agente externo pode conduzir um estudo como o integrado faz. A execução de código e o download de arquivos binários ficam de fora.

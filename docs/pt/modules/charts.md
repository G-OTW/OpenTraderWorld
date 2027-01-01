# Charts {#histviz}

Veja em um gráfico qualquer instrumento que seus [connectors](/pt/config/connectors) sirvam, baixado ou não. As barras já armazenadas são lidas do seu banco de dados e só as que faltam são buscadas. Nada é armazenado sem você pedir.

O Charts exige o módulo [Historical Data](/pt/modules/market-data#histdata) instalado.

## Encontrando um instrumento

Clique no **símbolo no canto superior esquerdo de um gráfico**. Uma única busca cobre todos os connectors concedidos ao Charts, e cada resultado indica o seu. Na mesma janela você pode filtrar por tipo de ativo e marcar ou desmarcar connectors. Sem busca, ela lista seus instrumentos recentes e armazenados.

- **Abrir um arquivo no gráfico** (o botão de upload) mostra um arquivo de barras pelo formulário de [importação](/pt/modules/market-data#import). Ele dura só a sessão, a menos que você marque *Manter em Dados Históricos*.
- **Futuros na Interactive Brokers**: a **série contínua** (`MNQ@CME`) aparece antes dos vencimentos datados. Em um contrato datado, as barras anteriores a ele virar o vencimento principal vêm da série contínua, deslocadas pela diferença de preço entre os dois. O gráfico marca onde elas terminam (*Contínuo*).

## Workspaces {#workspaces}

Um workspace é uma grade de gráficos, de 1x1 a 3x4. Escolha linhas e colunas na barra de ferramentas, arraste os divisores para redimensionar, maximize um gráfico ou use **Organizar** para trocar dois de lugar. Cada gráfico tem seu instrumento, timeframe, tipo e indicadores.

- **Salvar** é manual: *Guardar* (<kbd>Ctrl/⌘+S</kbd>), *Guardar como novo workspace* e *Voltar ao último guardado*. Você é avisado antes de sair com alterações não salvas.
- **Sincronizar mira**: *Desligado*, *Vertical* (tempo), *Horizontal* (preço) ou *Ambas*.
- **Grupos vinculados**: dê a mesma cor a vários gráficos pelo botão de vínculo e eles compartilham o símbolo e a mira, e também o período visível quando estão no mesmo timeframe.
- **Relógios**: *Adicionar um fuso horário*, pelo relógio da barra inferior.

## A lista de instrumentos {#rail}

A lista à esquerda traz dois tipos de listas. Clique em uma linha para abri-la no gráfico ativo, ou arraste-a para outro.

- **Listas do gráfico**, criadas com `+`, e seus instrumentos **Recentes**.
- **As listas do módulo Watchlists**, aqui somente leitura. Editar uma cria uma cópia como lista do gráfico. *Copiar esta lista para as Listas de acompanhamento* faz o inverso. Uma linha cotada por um connector só é exibida por esse mesmo connector.

## Carregando histórico

Um gráfico abre nas **últimas 1500 barras**. O botão na borda esquerda carrega as mais antigas, e nada mais antigo é pedido até você clicar.

- **Timeframes**: o menu lista todos os que o connector serve. Digite outro (`7m`, `3D`) para criar um personalizado. Clique com o botão direito em um, ou pressione <kbd>F</kbd> sobre ele, para adicioná-lo aos **Favoritos**.
- **Mercado fechado**: um gráfico intraday mostra a última sessão.
- **Cache**: as barras carregadas ficam no seu navegador, veja [Cache dos gráficos](/pt/config/settings#chart-cache).

## Streaming ao vivo {#live}

O gráfico entra ao vivo sozinho quando o connector permite. O controle ao vivo mostra o estado da conexão e o atraso, e inicia ou para o feed. As barras ao vivo não são armazenadas, a menos que o instrumento esteja salvo: nesse caso, as barras fechadas entram no conjunto de dados dele.

- Gráficos na mesma conta compartilham uma só conexão com o provedor.
- Se um provedor tem vários connectors, escolha qual usar no controle ao vivo.
- O que cada provedor transmite está em [Streaming ao vivo](/pt/config/connectors#streaming-ao-vivo).

### Feed ao vivo por polling {#polled-live}

Provedores sem feed ao vivo (Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com, fontes HTTP personalizadas) são consultados em intervalo fixo pelas últimas barras. O controle ao vivo mostra então *consultado a cada 15 s*.

O intervalo é a configuração do connector *Live poll interval (s)*: 15 por padrão, de 5 a 3600. Cada consulta é uma requisição por instrumento na tela e conta no limite de requisições do connector; esgotado o limite, a consulta pausa até ele ser renovado. A chave gratuita da Alpha Vantage permite 25 requisições por dia, então dura poucos minutos.

### Quando o ao vivo não inicia

| Mensagem | Causa | O que fazer |
|---|---|---|
| *Credenciais* / *Plano* | Credenciais erradas, ou um plano sem dados ao vivo (uma chave gratuita da Massive só baixa histórico) | Corrija o connector e clique em *Tentar de novo* |
| *Subscrição* | Sua conta não tem dados ao vivo deste instrumento (o Alpaca gratuito cobre IEX, não SIP nem OPRA) | Adicione a assinatura no provedor, ou escolha outro instrumento |
| *Símbolo* | O feed ao vivo não conhece este símbolo | Confira o ticker |
| *Lugar ocupado* | Outro programa usa a única conexão ao vivo da conta | Feche-o; o gráfico tenta de novo sozinho |
| *Não suportado* | Este timeframe ou tipo de ativo não é transmitido | Escolha um timeframe listado pelo controle |
| *Conector sem permissão para o gráfico* | O Charts não pode usar este connector | Conceda-o pelo link da mensagem |
| *Linhas de dados* quase todas em uso | A Interactive Brokers limita quantos símbolos são transmitidos ao mesmo tempo | Feche um gráfico ou pare um feed ao vivo |
| *Ligação* | A conexão caiu | Nada, ela volta sozinha |

## Tipos de gráfico e configurações

- **Tipos**: velas, velas vazadas, velas de volume, barras OHLC, máxima-mínima, colunas, linha, linha com marcadores, linha em degraus, área, área HLC, linha de base, Heikin Ashi, Renko, range, line break, Kagi, point & figure.
- **Indicadores**: sobre o preço ou em painel próprio. Oculte, configure ou remova um pela linha dele no cabeçalho do gráfico, que também mostra o valor sob o cursor.
- **Navegar**: arraste para mover, use a roda para o zoom. A barra de períodos sob o gráfico vai de `1D` a `All`.
- **Painéis**: arraste uma borda para redimensionar, dê um duplo clique nela para restaurar, reordene com *Mover painel para cima* e *Mover painel para baixo*.
- **Os modelos de gráfico** salvam indicadores e layout com um nome, para aplicar a outros gráficos.
- **Preços muito pequenos** são escritos `0.0₅4549`: o algarismo pequeno é o número de zeros.

A engrenagem de cada gráfico abre as configurações dele, com *Aplicar a todos os gráficos*:

| Aba | O que você define |
|---|---|
| *Símbolo*, *Escalas*, *Tela* | Cores, escala linear ou logarítmica, lado da escala, grade, separadores de dias, fechamento anterior, mira, tooltip, linha e etiqueta do último preço, contagem regressiva até o fechamento da barra, linhas bid e ask (gráficos ao vivo, se o provedor as transmitir) |
| *Trading* | Como posições, ordens e execuções são desenhadas, veja [No gráfico](/pt/config/trading#no-grafico) |
| *Dados* | **Gravação automática de dados**: armazena cada instrumento na primeira vez que você o abre. Desligado por padrão |

## Comparando dois instrumentos

Adicione um segundo instrumento a um gráfico e escolha como ler os dois:

- **Variação percentual**: ambos partem de zero à esquerda da janela.
- **Razão**: o primeiro dividido pelo segundo, começando em 100. Sobe quando o primeiro vai melhor.

## Salvando o gráfico

- **Como imagem**: um PNG do gráfico como aparece.
- **Como página**: um arquivo HTML com a imagem, as barras, o instrumento, o período e os indicadores. Abre offline. Nada é enviado.

Tipo, indicadores e desenhos são salvos por instrumento no servidor logo após cada alteração. Eles voltam em qualquer gráfico, workspace ou navegador.

## Indicadores personalizados no gráfico {#custom-indicators-on-the-chart}

A janela de indicadores tem quatro abas: **Catálogo**, **Personalizado**, **Pine Script** e **Série de dados**.

Os indicadores da aba **Personalizado** compartilham uma biblioteca com o [Backtest](/pt/modules/market-data#strategies-and-custom-indicators). Crie um aqui ou escolha um existente, depois decida se ele fica sobre o preço ou em painel próprio. A fonte dele pode ser um preço, outro indicador, uma fórmula ou uma [série de dados](#data-series) (por exemplo `@close / @cpi`). Para uma variação ou volatilidade calculada sobre uma série de dados, defina **Entre valores** como *Só valores novos*. Excluir um indicador da biblioteca o remove de todos os gráficos e modelos.

**Pine Script**: cole um indicador v5 ou v6.

- Ele precisa de `//@version=5` ou `6` e de `indicator()`. `strategy()` e `library()` são recusados.
- Não suportados: `request.*`, `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*`, `strategy.*`. Um plot que precise deles é um erro; no resto, são ignorados com um aviso.
- `alert()` e `alertcondition()` são ignorados: crie um [alerta](#alerts) sobre o plot.
- Qualquer plot pode servir de condição em um [backtest](/pt/modules/market-data#backtest).

**Futuros**: o tamanho do tick, o valor do ponto e a moeda são preenchidos com a base de dados do [QuantConnect Lean](https://github.com/QuantConnect/Lean) (Apache 2.0) quando você os deixa vazios. Se um contrato é negociado em várias bolsas, coloque a bolsa no ticker (`ES@CME`). As margens não são preenchidas.

## Séries de dados no gráfico {#data-series}

A aba **Série de dados** lista as séries armazenadas em [Fundamentos](/pt/modules/fundamentals#macro): FRED, o BCE, uma [fonte de valores](/pt/modules/market-data#value-series) ou um arquivo importado. Uma série é desenhada em degraus, em painel próprio ou sobre as velas: cada valor vale até o próximo.

**Colocada em** define onde um valor começa:

- **Publicação** (padrão): o dia em que foi publicado, ou o fim do período dele quando a fonte não informa a data de publicação. O CPI de janeiro aparece em fevereiro.
- **Início do período**: o primeiro dia do período dele, portanto antes de ser conhecido.

## Ferramentas de desenho

A barra à esquerda do gráfico traz: linha de tendência, linha horizontal e vertical, raio horizontal, canal paralelo, retângulo, retração e extensão de Fibonacci, texto, balão, posição long e short (entrada, alvo, stop e R:R) e uma régua (preço, porcentagem, barras, tempo).

- Arraste as alças para editar. O **ímã** as prende à abertura, máxima, mínima ou fechamento de uma barra.
- **Os modelos de estilo** salvam um estilo para reutilizar. Um deles pode ser o padrão dos novos desenhos.
- <kbd>Ctrl/⌘+C</kbd> e <kbd>Ctrl/⌘+V</kbd> copiam um desenho, também para outro instrumento. <kbd>Ctrl/⌘+D</kbd> o duplica. <kbd>Ctrl/⌘+Z</kbd> desfaz o último desenho ou a última ordem do backtest rápido.
- Um desenho pertence ao instrumento: aparece em todos os timeframes e gráficos daquele símbolo.

### A lista de objetos

Ela lista todos os desenhos do instrumento, com o preço. Ali você pode ocultar, travar, excluir ou reordenar; a ordem decide qual fica por cima.

## Atalhos IA {#ai-shortcuts}

Um atalho é um prompt que você salva uma vez e executa em qualquer gráfico. A resposta do modelo é desenhada no gráfico em vez de escrita como texto. É preciso ter um provedor configurado no [módulo Agent](/pt/modules/agent#adicione-um-provedor).

Clique no botão de brilhos ao lado de **Indicadores** na barra do gráfico, depois **Gerir…** → **Novo atalho**.

| Campo | O que faz |
|---|---|
| **Prompt** | O que procurar, p. ex. *os suportes e resistências principais das últimas 200 barras*. |
| **Saída** | **Níveis**: preços, como linhas ou raios horizontais. **Pontos**: pontos em um horário e um preço. **Previsão**: velas depois da última barra, que são um palpite do modelo. **Desenhos**: só as ferramentas que você marcar (linha de tendência, canal, retângulo, Fibonacci, texto…). |
| **Barras enviadas** | De 10 a 5000, 200 por padrão. Se o gráfico tiver menos, o dataset armazenado completa. Mais barras custam mais tokens, e o provedor retorna um erro se elas passarem do limite do modelo. |
| **Enviar indicadores** | Envia também os valores dos indicadores visíveis no gráfico. Desligado por padrão. |
| **Fornecedor**, **Modelo** | Sem alteração, o provedor do agente e o modelo padrão dele. |
| **Competência** | Uma das competências do agente, ou um texto seu, somada às instruções. |
| **Raciocínio**, **Tokens máx.** | Quanto o modelo pensa e o máximo que pode escrever. O raciocínio conta como tokens de saída. |

Para executar um atalho, abra o menu e clique nele. O menu mostra o tempo decorrido e um botão **Cancelar**; uma execução para sozinha após 10 minutos. Depois ele mostra a duração, os tokens e, se o provedor informar, o custo.

- O resultado são desenhos comuns: oculte, trave ou exclua um por um na [lista de objetos](#a-lista-de-objetos). **Remover desenhos IA** exclui os deste instrumento e mantém os seus.
- Uma segunda execução se soma à primeira, não a substitui.
- Uma resposta desenha no máximo 50 objetos, ou 500 velas em uma previsão.
- O modelo recebe seu prompt, a competência, o instrumento, as barras e os indicadores, se você os enviar. Ele não tem ferramentas, então não pode ler seus outros módulos nem enviar uma ordem.
- *Answer cut at max tokens*: aumente **Tokens máx.** ou reduza **Raciocínio**. Os tokens já usados são cobrados mesmo assim.
- As chamadas são contadas em **Configurações → Taxa da API**, não no **Consumo** do agente.

## Alertas {#alerts}

Um alerta vigia o instrumento e avisa você quando a condição é atendida, no app e nos [canais](/pt/config/settings#notifications) que você escolher (todos por padrão).

Crie um pela janela de alertas, por uma linha horizontal ou pelo `+` da escala de preços. O `+` da escala de tempo cria um alerta *no horário*, que dispara uma vez naquele horário.

**Condição**: dois valores e como eles se encontram. Um valor é um preço, volume, um indicador, um plot de Pine Script, uma métrica ou um número fixo.

| Condição | Dispara quando |
|---|---|
| *Cruza para cima*, *cruza para baixo*, *cruza* | o primeiro valor atravessa o segundo. Não dispara se já tiver passado dele |
| *Fecha acima de*, *fecha abaixo de* | uma barra fecha além do nível, e de novo a cada barra que fizer isso |

Exemplos: *SMA 9 cruza para cima SMA 21*, *variação em 5 barras acima de 3 %*, *volume relativo (20) acima de 2*.

**Onde ele é vigiado**:

| Modo | Funciona com o app fechado | Lê |
|---|---|---|
| *Ao vivo, app aberto* (padrão quando o provedor transmite o instrumento) | Não | o feed ao vivo |
| *Segundo plano ao vivo* | Sim | o feed ao vivo. Usa um dos streams do provedor |
| *Segundo plano* | Sim | barras fechadas, então pode disparar com até uma barra de atraso |

- Um Pine Script é sempre lido no fechamento da barra. Um plot que lê além da própria barra é recusado.
- Os indicadores são lidos no timeframe do gráfico.
- **Com que frequência**: uma vez, toda vez, uma vez por fechamento de barra, por tempo de espera ou por sessão de mercado. A data de validade é opcional.

**Todos os alertas** lista os de todos os instrumentos, com a última vez que cada um disparou e o motivo quando algum não consegue rodar. Ali você pode editar, pausar, rearmar ou excluir. Os alertas ativos também são marcados nas escalas; clique em uma marca para abri-lo.

### Trade no alerta {#trade-on-alert}

Marque *Send an order to a broker account when this alert fires* para entrar em uma posição, ou para sair da que você tem. O tamanho é em *Units*, *Amount* ou *Risk*. Entrada, stop loss e take profit são distâncias: *Amount*, *% of price*, *Ticks* ou *ATR 14*.

Confira a ordem com **Preview** e arme com **Arm**. Ela é enviada uma vez e espera ser armada de novo. Os requisitos da conta e as recusas estão em [Trade no alerta](/pt/config/trading#trade-on-alert).

## Book do broker {#broker-book}

Sincronize uma [conta de broker](/pt/config/brokers) e o gráfico mostra uma linha para cada posição aberta, no preço médio dela, e para cada ordem pendente. Uma posição sem preço médio não tem linha.

É somente leitura e atualiza quando você clica em *Sincronizar*. Com o trading ativado na conta, você também move, cancela e fecha pelo gráfico: veja [Operar pelo gráfico](/pt/config/trading), que cobre o painel de ordens, o [corta-circuito](/pt/config/trading#risk-limits) e as [guardas](/pt/config/trading#guards).

**Marcadores de entrada e saída** (configurações do gráfico, aba *Trading*, desligado por padrão) mostra suas execuções dos últimos 30 dias, 7 na Interactive Brokers.

## Backtest rápido

Opere um gráfico à mão, sem enviar nenhuma ordem. Ative com o botão do raio e **clique no gráfico para abrir uma posição e de novo para fechá-la**. Mantenha pressionado para escolher o lado e o tamanho, e clique na seta de um marcador para invertê-lo.

- A sessão cobre todos os gráficos do workspace, e os números são o total deles.
- O tamanho é em unidades, contratos (vezes o valor do ponto) ou nocional.
- A barra sob o workspace mostra o resultado, **Desfazer** e **Reiniciar**. Expanda-a para as abas **Operações**, **Estatísticas** e **Desempenho**.
- O R é medido pela pior perda em aberto de cada operação, já que não há stop.
- A sessão dura até você fechá-la ou sair da página. Ela nunca entra no [Trading Journal](/pt/modules/journal).

O botão **Backtest** abre o instrumento no [Backtest](/pt/modules/market-data#backtest), armazenando-o antes se preciso.

## Quando faltam dados

Um aviso acima do gráfico dá o motivo. As barras que chegaram continuam na tela.

| Motivo | O que aconteceu |
|---|---|
| **auth** | A credencial do connector está ausente ou foi recusada. |
| **quota** | O connector atingiu o próprio [limite de requisições](/pt/config/connectors#limites-de-requisicoes). |
| **rate_limit** | O provedor limitou a requisição. |
| **symbol** | O provedor não conhece este ticker. |
| **depth** | O provedor não serve histórico tão antigo neste timeframe. |
| **empty** | Nenhuma barra nesta janela. |
| **history_start** | Não há barras mais antigas: o histórico do provedor começa aqui. |
| **provider** | Qualquer outra resposta do provedor. |

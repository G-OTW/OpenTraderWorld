# Dados de mercado e backtesting

Estes módulos formam uma cadeia: o **Historical Data** baixa histórico de preços para conjuntos de dados locais; o **Backtest** e o **Quant Tools** trabalham sobre esses conjuntos de dados, o **Charts** plota qualquer instrumento que um connector sirva, armazenado ou não, e o **Scanner** varre instrumentos nos mesmos connectors. Os quatro exigem o Historical Data instalado, já que ele é dono do catálogo de conjuntos de dados que eles leem. O **Options** lê as suas cadeias direto de um connector e não precisa de nenhum conjunto de dados.

## Historical Data {#histdata}

Baixe candles OHLCV de provedores externos para conjuntos de dados armazenados no seu banco, ou [importe um arquivo](#import) que você já tem. Uma vez armazenados, os dados são seus: plote-os, faça backtest, exporte, sem buscar de novo.

### Provedores e credenciais

Os provedores são configurados uma vez, de forma central, como **[data connectors](/pt/config/connectors)**: uma conta de provedor nomeada com suas credenciais, um limite de requisições opcional e os módulos autorizados a usá-la. O Historical Data **não tem configurações de provedor próprias**: o botão **Conectores** no cabeçalho da página, ao lado das abas *Download* e *Conjuntos de dados*, abre a mesma tela compartilhada que você encontraria nas Configurações, numa janela. Quando o connector escolhido não tem as suas credenciais, o formulário as nomeia e oferece *Abrir configurações*, que abre essa janela.

Alguns provedores são **sem chave** (Binance e Binance futures, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo Finance) e funcionam de imediato; outros precisam de uma chave de API, e a maioria tem planos gratuitos. Um connector sem suas credenciais mostra *precisa de credenciais* e é ignorado até você defini-las.

As chamadas de saída são contadas em **Configurações → Taxa da API** para você acompanhar o uso do plano gratuito.

### Baixando

Escolha provedor, tipo de ativo, timeframe, ticker e intervalo de datas, depois **Baixar**. Notas:

- **Os tickers são verificados antes.** A caixa de ticker sugere símbolos do provedor enquanto você digita. Em **Baixar**, cada ticker precisa ser resolvido no provedor antes de qualquer coisa entrar na fila: um que ele não lista é recusado com as correspondências mais próximas que ele lista, e nada entra na fila. Um provedor sem busca de símbolos verifica o ticker com o seu primeiro download.
- **Futuros** usam códigos de contrato: base + letra do mês + dígito do ano (`F G H J K M N Q U V X Z` = jan…dez), por exemplo `GCJ5` para ouro de abril de 2025.
- **Opções** são montadas a partir do subjacente, vencimento, call/put e strike.
- **Limites intradiários**: o Yahoo Finance só serve barras intradiárias por um período limitado: 30 dias em 1m, 60 dias em 5m e 15m, 730 dias em 1h. O histórico mais antigo está disponível em **1d / 1w** sem limite. Num connector Yahoo, o formulário avisa antes de você enfileirar um intervalo impossível.

::: warning Conjuntos de dados baixados antes da v0.0.15
Antes da v0.0.15, um download ou uma atualização que chegasse ao momento atual podia armazenar o candle ainda em formação, e as atualizações seguintes começavam depois dele. Um conjunto de dados assim pode conter **candles incompletos** (máxima, mínima, fechamento e volume cortados). Baixe-o de novo para substituí-los. Desde a v0.0.15, um candle só é armazenado quando seu período terminou.

| Provedor | Conjuntos de dados que podem conter candles incompletos |
|---|---|
| Coinbase, Kraken, Yahoo Finance, Alpaca, Massive, EODHD, Alpha Vantage, Capital.com, Interactive Brokers | baixados ou atualizados antes da v0.0.15 |
| Binance (spot) | baixados ou atualizados antes da v0.0.12 |
| Binance USDⓈ-M, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, OANDA, TradeStation, FOREX.com | nenhum |
:::

### Vários de uma vez

Um formulário enfileira um lote inteiro: marque **quantos timeframes** precisar e digite **vários tickers separados por vírgula** (`BTCUSDT, ETHUSDT, SOLUSDT`). Um download é enfileirado por par símbolo × timeframe (3 símbolos × 2 timeframes = 6 downloads), todos no mesmo connector e no mesmo intervalo de datas.

Antes de você pressionar Baixar, o formulário **precifica o lote**: quantos downloads são, aproximadamente quantas requisições ao provedor isso custa, e o tempo mínimo que levará (eles rodam um após o outro para respeitar os limites de taxa do provedor). Quando o connector tem um [limite de requisições](/pt/config/connectors#limites-de-requisicoes), um pequeno medidor mostra quanto da janela atual já foi gasto, e a linha avisa quando o lote passa dele. Ele não é bloqueado: o restante espera a cota reiniciar e retoma sozinho.

### Acompanhando os jobs

Os downloads rodam como **jobs** em segundo plano, pedaço por pedaço, com progresso ao vivo. Filtre jobs por status, provedor, timeframe ou ticker; um lote é agrupado sob um cabeçalho mostrando quantos de seus downloads terminaram.

- **Um job que atingiu um limite está `waiting`, não falhou.** A linha diz por quê (*cota atingida* ou *limite de taxa do provedor*) e faz a contagem regressiva até o momento em que retoma sozinho.
- **Cancelar** interrompe qualquer job não terminado, e um clique cancela **o restante de um lote**. Um cancelamento vale em menos de um segundo, mesmo no meio de uma requisição: o pedaço em andamento é descartado e as barras já gravadas são mantidas.
- **Reiniciar** num job que falhou, foi cancelado ou ficou parcial o enfileira de novo de onde parou; as barras já armazenadas são mantidas.
- Uma parada longa e o fim de um lote geram uma notificação, enviada aos [canais](/pt/config/settings#notifications) concedidos ao Historical Data.

### Conjuntos de dados

A aba **Conjuntos de dados** lista tudo o que está armazenado: contagem de barras, intervalo de datas, tamanho. Filtre a lista por provedor, timeframe, ticker, tag ou um tamanho mínimo (*MB mín.*), e ordene-a pelo tamanho do arquivo. Cada linha traz três botões para onde a série vai em seguida: **Gráfico**, **Backtest** e **Quant**, cada um abrindo o módulo nesse conjunto de dados. Tudo o que mantém a série fica no menu **Mais ações** da linha:

- **Buscar mais novos**: puxar barras mais novas que a última armazenada (completar um conjunto de dados).
- **Atualizar**: uma [atualização agendada](#refresh) das suas últimas barras.
- **Procurar lacunas**: encontra candles faltantes, distinguidos de feriados e minutos sem negócios, e busca os que você escolher depois de mostrar a estimativa de requisições.
- **Exportar** como **CSV** ou **Parquet**. O CSV abre em qualquer planilha; o Parquet são as mesmas barras tipadas e comprimidas, mais ou menos um décimo do tamanho, lidas por `pd.read_parquet` sem interpretação de datas nem adivinhação de dtypes. O arquivo Parquet também carrega o instrumento, o timeframe e a fonte nos próprios metadados, então importá-lo de volta em qualquer lugar do app preenche o formulário sozinho.
- **Excluir** um conjunto de dados (descarta todas as suas barras).

Os downloads da Capital.com, da OANDA e da FOREX.com também armazenam o **bid e o ask** de cada candle; para os outros provedores um backtest os busca quando [precisa deles](#bid-ask-providers).

Os conjuntos de dados importados ficam na mesma lista, com o nome de onde veio o arquivo e não de um provedor. O menu **Mais ações** deles não tem *Buscar mais novos*: não há provedor por trás, e a forma de estender um é outro arquivo.

#### Atualização agendada {#refresh}

**Atualizar** num conjunto de dados define com que frequência suas últimas barras são puxadas de novo: desligado, a cada minuto, 5 minutos, 15 minutos, hora ou dia, sobre uma janela das últimas *N* barras (200 por padrão). Cada passagem usa o connector do próprio conjunto de dados, uma fonte HTTP personalizada incluída, respeita o seu intervalo entre requisições e para na sua cota declarada; só são gravadas as barras cujo período terminou, por cima do que está armazenado. A linha mostra quando rodou pela última vez, ou por que falhou.

Um conjunto de dados importado se atualiza quando sabe onde seu arquivo está: uma **URL** (buscada sob a mesma proteção contra endereços privados de uma fonte HTTP personalizada), ou um caminho na **pasta de importação** do servidor (`OTW_IMPORT_DIR`, `/data/import` por padrão; descomente o volume em `deploy/docker-compose.yml`). O arquivo é lido de novo com o mapeamento da sua última importação, e suas últimas *N* barras são gravadas. Um caminho que sai da pasta, por `..` ou por um link, é recusado. Uma fonte push não tem nada para buscar, e uma importação sem origem não tem nada para ler: ambas recusam uma atualização e dizem isso.

### Importando seu próprio arquivo {#import}

**Importar** na aba Conjuntos de dados lê um histórico de preços que você já tem: um dump de exchange, uma exportação de broker, uma planilha, o arquivo de um fornecedor. CSV, TSV, TXT, JSON ou **Parquet**, até 20 MB, uma linha por barra.

O arquivo nunca sai do seu navegador entre as etapas e nunca é armazenado no servidor: cada etapa o envia de novo, então não há upload pela metade para retomar ou limpar.

**As colunas são propostas, você as confirma.** Os cabeçalhos são comparados com um dicionário multilíngue (seis idiomas) *e* com o aspecto real dos valores, então `Date;Ouverture;Plus haut;…` e `open_time,open,high,low,close,volume` caem mapeados. Um ponto ao lado de cada coluna diz o quão seguro o detector está; o que ele não tem certeza fica para você. Corrigir uma coluna o ensina: o próximo arquivo com esse cabeçalho se mapeia sozinho. As colunas **ajustadas** de abertura, máxima, mínima e fechamento (o `Adj Close` de um fornecedor) são mapeadas para campos próprios e nunca lidas como o preço.

Um arquivo que empilha várias tabelas (um extrato de broker, cada linha marcada com a sua seção) ganha um seletor **Tabela**: escolha a tabela que contém as barras, ou *Arquivo inteiro, plano* para lê-lo como uma só grade.

Um arquivo Parquet é lido na mesma grade de um CSV, então a detecção de colunas, a etapa de mapeamento e a prévia funcionam de forma idêntica. Seus tipos são respeitados: um timestamp INT96 legado (o que Spark e pandas antigos escrevem) e um `DATE` viram datas, um `DECIMAL` mantém sua escala, um nulo continua sendo uma célula vazia. O mesmo leitor serve as importações do Journal e do Portfolio, que também aceitam Parquet.

Os **timestamps** são lidos como datas ou como inteiros Unix em segundos, milissegundos, microssegundos ou nanossegundos, detectados por coluna e substituíveis. Um timestamp de texto que não carrega fuso horário é lido no offset que você escolher, o que decide *a qual período* cada linha pertence, e não apenas como ela é exibida.

**O que falta é preenchido, nunca inventado.** Um arquivo com uma única coluna de preço é uma série de fechamento (um NAV, um nível de índice): abertura, máxima e mínima são preenchidas a partir do fechamento, formando uma barra plana, e o formulário diz isso. Uma coluna que você *mapeou* e que está vazia em uma linha é um erro que nomeia a linha, não um zero.

Antes de qualquer coisa ser gravada, a prévia informa sobre o arquivo inteiro: barras, linhas, colunas, a primeira e a última data, o espaçamento que seus timestamps realmente têm (oferecido como timeframe), períodos ausentes nesse espaçamento, linhas que compartilham um período, barras cuja máxima/mínima não contém a abertura/fechamento, e cada linha que não pôde ser lida.

**O que o arquivo não consegue dizer, você diz.** Um arquivo diz "Close"; ele não diz que as barras são AAPL diário. Então a importação pergunta:

- **Ticker**, **tipo de ativo** e **timeframe** (o timeframe é preenchido a partir do espaçamento do próprio arquivo).
- **Fonte**: o broker, venue ou fornecedor de onde o arquivo veio, texto livre. Ela é *parte da identidade da série*, então o mesmo instrumento exportado por dois brokers continua sendo dois conjuntos de dados em vez de duas fitas tiradas em média em uma só.
- **Nome** e **tags**: seus próprios rótulos, usados para encontrar a série de novo no catálogo e filtrá-la.

**Importar duas vezes é seguro.** Uma reimportação cai no mesmo conjunto de dados e sobrescreve período a período: mesmo arquivo, mesmo resultado. Os períodos sobrepostos são contados na prévia antes de você confirmar.

Um arquivo Parquet exportado daqui pula a maior parte desse formulário: ele já conhece seu ticker, tipo de ativo, timeframe e fonte, e só preenche as caixas que você deixou vazias, então o que você digitou ainda vence. Exporte, edite no pandas, importe de volta.

Uma vez importada, a série é um conjunto de dados comum: backtests, Quant Tools, enriquecimento do journal e os proxies de fator da carteira a leem como qualquer uma baixada.

### Uma fonte HTTP personalizada {#custom-http}

Um endpoint REST que responde candles em JSON pode ser um connector sem nenhum código: **Adicionar connector**, escolha **Custom HTTP source**, descreva o endpoint, depois **Testar conexão**. Cada connector assim é sua própria fonte, com seu próprio id de provedor, então dois deles nunca compartilham um conjunto de dados.

| Campo | O que diz |
|---|---|
| URL template | O endpoint de barras. `{symbol}` é obrigatório; `{tf}`, `{from}`, `{to}`, `{limit}` e `{asset_type}` são preenchidos quando presentes. `{from}`/`{to}` seguem a unidade de timestamp; `{from_s}`, `{from_ms}`, `{from_iso}` (e o mesmo para `to`) forçam uma. |
| Método, corpo POST | `GET` ou `POST`. Um corpo POST é JSON com os mesmos placeholders. |
| Timeframes | JSON do timeframe do gráfico para o token próprio da fonte, ex. `{"1m": "1", "1h": "60", "1d": "D"}`. Só esses timeframes são oferecidos. |
| Rows path | Caminho com pontos até as linhas (`data.candles`, `result.0`). Vazio quando a resposta são as linhas. |
| Colunas | JSON que nomeia onde ficam `ts`, `open`, `high`, `low`, `close` e `volume`. Um número é uma posição (cada linha é uma lista), um texto é uma chave (cada linha é um objeto, ou a resposta é um objeto de listas paralelas). `ts` e `close` são obrigatórios; um open, high ou low ausente gera uma barra plana no close. |
| Unidade de timestamp | `s`, `ms` ou `iso`. Um horário ISO sem offset é lido como UTC. |
| Carimbo da barra | `open` (padrão) ou `close`. Um carimbo de close é movido uma barra para trás. |
| Fuso do diário | Nome IANA de onde começa o dia da fonte (`America/New_York`). Barras diárias e semanais são armazenadas na meia-noite desse dia. |
| Tipos de ativo | Grupos separados por vírgula sob os quais as barras são arquivadas. Vazio significa `other`. |
| Barras por requisição, atraso | O máximo de barras que uma requisição retorna (`{limit}`), e a pausa mantida entre duas requisições. |
| Header ou parâmetro de query de auth | Onde vai a credencial `auth_value`. O valor em si é uma credencial selada, definida pelo cofre. |
| Símbolos, URL, caminho e chave dos símbolos | Uma lista fixa para a busca de símbolos, ou um endpoint que responde uma. Sem nenhum dos dois, digite o símbolo no gráfico. |
| Símbolo de teste | O que **Testar conexão** pede. O teste mostra as últimas barras que interpretou, exatamente como um download as armazenaria. |
| Permitir hosts privados | `true` para alcançar um servidor na sua própria rede. Por padrão um endereço que resolve para loopback, link-local ou uma faixa privada é recusado, e o erro o nomeia. |

Um download percorre cada janela: quando uma resposta cobre só parte dela, o resto é pedido de novo, e uma fonte ainda incompleta após muitas requisições é um erro que nomeia *Barras por requisição*, nunca um buraco silencioso. Uma linha que não pode ser lida é um erro que nomeia a linha.

**Presets.** *Exportar preset* num connector dá suas configurações em JSON, nunca suas credenciais. Cole um em *Colar um preset* no formulário de adição para montar a mesma fonte em outro lugar.

Uma fonte HTTP personalizada entra ao vivo por polling, como os provedores REST: veja [Feed ao vivo por polling](/pt/modules/charts#polled-live). Um script também pode enviar barras para uma por um webhook, como numa fonte push abaixo.

### Fonte push {#custom-push}

Uma fonte que o OpenTraderWorld não consegue buscar (requisições assinadas, OAuth, paginação por cursor, protobuf, vários símbolos por resposta) é alimentada por um script seu: **Adicionar connector**, escolha **Custom push source**, depois crie um webhook em [Webhooks](/pt/modules/productivity#webhooks) com o alvo **Historical data** ligado a ela. O script faz POST de JSON na URL do webhook, em qualquer linguagem.

| Campo | O que diz |
|---|---|
| Timeframes | Timeframes separados por vírgula nos quais o script envia barras (`1m, 1d`). Um gráfico ao vivo também pode dobrar ticks em qualquer um deles. |
| Colunas, Unidade de timestamp, Carimbo da barra, Fuso do diário, Tipos de ativo | Lidos exatamente como numa fonte HTTP personalizada. |
| Símbolos | Uma lista fixa opcional para a busca de símbolos. |

Dois payloads:

- `{"symbol": "ACME", "timeframe": "1m", "bars": [...]}`: as barras, como lista de listas ou lista de objetos seguindo *Colunas*. As barras cujo período terminou são gravadas no conjunto de dados de `(source, asset type, symbol, timeframe)`, criado na primeira gravação. A barra ainda em formação chega aos gráficos que a observam mas não é armazenada: envie-a de novo quando seu período acabar. As barras mais novas chegam aos gráficos que as observam. A resposta diz `written`, `first`, `last` e `forming_skipped` (barras em formação deixadas de fora). Uma barra que não pode ser lida falha o payload inteiro com o motivo; nada é gravado pela metade.
- `{"symbol": "ACME", "tick": {"ts": ..., "price": ..., "size": ...}}`: um negócio, `ts` na unidade de timestamp. Ele é dobrado no candle em formação de todo timeframe em tela. Um tick é só ao vivo: sem gráfico observando, é respondido `ignored` e não é armazenado em lugar nenhum, e um gráfico que grava armazena os candles fechados que dobrou.

Um `asset_type` opcional escolhe um dos tipos de ativo da fonte (padrão: o primeiro). Um corpo tem no máximo 64 KB, então envie históricos longos em lotes. Uma fonte push não baixa nada: o gráfico mostra o que o script enviou. A demo recusa pushes.

### Séries de valores {#value-series}

Uma fonte pode carregar **um número por período** em vez de candles: IPC, uma taxa, um índice de sentimento, qualquer série temporal. Defina **Shape** como `value` numa fonte HTTP personalizada ou push e mapeie, em *Colunas*, `period_start` e `value` (ambos obrigatórios) e opcionalmente `released_at`, o instante em que o valor foi publicado. **Frequência** é `1d`, `1W`, `1M`, `1Q`, `1Y` ou `irregular` (cada linha vale sozinha: decisões de juros, divulgações), e **Unidade** é texto livre. Timeframes não são pedidos. Uma linha sem valor (vazio, `null`, `NA`, `N/A`, `NaN`, `.`, `-`) é ignorada e contada, nunca armazenada como 0 nem como o valor anterior; qualquer outro texto na coluna de valor é um erro.

Uma fonte de valores não é um mercado: suas séries são armazenadas no [Fundamentals](/pt/modules/fundamentals#macro), não como conjuntos de dados, e seus símbolos são códigos de série.

- **HTTP.** `{symbol}` na URL é o código da série. Adicione a série pelo Fundamentals (**Adicionar série**, sua fonte na lista de provedores): ela é buscada uma vez para conferir o código, depois atualizada com as outras séries macro.
- **Push.** Faça POST de `{"series": "CPI", "observations": [...]}` (linhas conforme *Colunas*, `"title"` opcional) no webhook ligado à fonte. A série é criada no seu primeiro push.
- **Arquivo.** A importação armazena um arquivo mapeado com `shape: value` do mesmo jeito, sob o código de série que você der.

Um período é armazenado uma vez: um valor posterior para ele substitui o anterior (a última vintage vence; sem histórico de revisões), e a ausência de horário de divulgação nunca apaga um já armazenado. Uma linha que não pode ser lida falha o payload com o seu número de linha.

No gráfico, uma série é desenhada pela aba **Séries de dados** da ficha de indicadores (veja [Séries de dados no gráfico](/pt/modules/charts#data-series)).

### Olhe antes de baixar

Você não precisa enfileirar um job para descobrir se um símbolo vale a pena armazenar. O gráfico busca uma janela por um connector e **não armazena nada**; quando a janela parece certa, **salve-a** e o job de download normal é enfileirado para exatamente esse intervalo. Salvar sobre barras que você já tem consolida em vez de duplicar, então completar um conjunto de dados a partir do gráfico é seguro.

## Charts {#histviz}

O Charts tem uma página própria: [Charts](/pt/modules/charts).

## Backtest {#backtest}

*Combine sinais de indicadores, dimensione com pirâmide, meça a vantagem.* Escolha um conjunto de dados ou uma carteira inteira, defina regras, execute. Sem código.

Um instrumento que você ainda não armazenou está a uma busca de distância: **Buscar um símbolo ao vivo** no seletor de conjuntos de dados abre a busca de instrumentos do gráfico, e a janela que você escolher é baixada e armazenada no Historical Data, então toda execução lê as mesmas barras e pode ser reproduzida. O Quant Tools tem o mesmo botão.

### Estratégia

- **Regras de entrada / saída** por lado, montadas a partir de comparações entre indicadores, preço e valores fixos. Agrupe regras com **AND** (todas devem valer) ou **OR** (qualquer uma basta).
- **Direção**: long, short ou ambos. Opções: derivar o lado short como espelho do long (operadores inversos, níveis de osciladores espelhados: RSI abaixo de 30 vira RSI acima de 70; filtros de ADX, ATR e volume mantidos como estão), e **stop & reverse** (inverter a posição quando o sinal oposto dispara).
- **Stop-loss / take-profit** por lado: cada um é uma caixa que você liga ou desliga de forma independente (porcentagem da entrada média, ou um múltiplo do ATR do último candle fechado antes da entrada). Sem regras de saída, as saídas acontecem por SL/TP, pelo stop móvel ou por reversão.
- **Stop móvel** por lado: uma porcentagem do melhor preço desde a entrada ou uma distância de preço (*Distância*), opcionalmente adiado até o trade ter esse lucro (*Começar em*), com um movimento opcional para o preço de entrada (*Ponto de equilíbrio em*). O seu nível é recalculado a cada fecho de candle e nunca recua; a saída dispara dentro do candle, como o stop-loss.

### Dimensionamento, conta e custos

- Dimensione por **porcentagem do patrimônio** ou **quantidade/lotes/contratos fixos**, com **alavancagem** e **capital inicial**. A quantidade fixa **escala com a alavancagem**, seguindo a convenção do varejo, então uma alavancagem de 3 com tamanho fixo de 1 abre 3 unidades.
- **Pirâmide**: permite até N entradas empilhadas quando o sinal de entrada dispara de novo; SL/TP então acompanham o preço médio de entrada. Um aumento é enviado na abertura, antes de o candle ser testado: um candle que então atinge o stop fecha a posição que o aumento fez, e um stop que o aumento moveu (breakeven) é testado nesse mesmo candle.
- **Custos**: taxa (fixa ou % do nocional, por trade ou por unidade) e **spread %**, para os resultados não serem fantasia. Uma taxa pode ser negativa, para um rebate de maker ou um broker que paga por execução. A taxa de entrada sai do caixa na execução, como um broker a debita, então o patrimônio, o drawdown e os aumentos de uma posição aberta são líquidos dela.
- Configurações sem sentido (sem capital, um tamanho ou alavancagem zero ou abaixo, um contrato que não vale nada, uma grade que não pode ser operada) são recusadas antes da execução, e também um conjunto de dados com um candle que não é um (uma máxima abaixo da mínima, um preço que não é número), com o candle nomeado.

### Dimensionamento (avançado)

Além de porcentagem do patrimônio e quantidade fixa:

- **Risco por trade**: dimensione para que um stop-loss atingido custe uma % fixa do patrimônio (precisa de um stop no lado operado).
- **Kelly fracionário**: dimensione a partir do win rate e do payoff dos últimos *N* trades de sinal da estratégia, os ignorados incluídos (um trade de breakeven não é ganho nem perda), escalado pela fração escolhida e limitado; um tamanho de aquecimento é usado até a janela encher. Uma fase de perdas pausa as entradas sem pará-las de vez: elas retomam quando a vantagem volta.
- **Faixas de patrimônio**: uma tabela de limiares; a maior faixa cujo nível é ≤ o patrimônio atual define o tamanho.

### Portfolio (multiativo)

Adicione vários conjuntos de dados (até 8) e execute uma estratégia em todos eles sobre um **relógio mesclado** (todos travados no mesmo timeframe):

- Uma **prévia de alinhamento** mostra o comprimento do relógio mesclado, a janela de sobreposição, as barras de aquecimento dos indicadores (incluindo o lookback cumulativo de um indicador personalizado encadeado) e as barras faltantes por ativo, tudo antes de você simular.
- **Limites da carteira**: limite o número de posições abertas e a exposição total / por ativo. Uma posição mantida em uma abertura conserva seu lugar ali mesmo se fechar depois no mesmo candle.
- **Sessões**: ativos cujos candles abrem em horas diferentes (um dia cripto às 00:00 UTC, um de Nova York às 13:30) agem nessa ordem. Uma ordem na abertura anterior dimensiona e verifica seus limites sobre o fechamento anterior do ativo posterior, não sobre uma abertura que ainda não aconteceu.
- Um **detalhamento por ativo** informa trades, PnL líquido, taxas, win rate e exposição de cada instrumento.

### Estratégia de grade

Uma escada de níveis de preço em **um** conjunto de dados, entre um limite inferior e um superior; cada célula compra baixo e vende no próximo nível acima, **long**, **short** ou **neutra**. Dimensione uma quantidade fixa por nível ou divida um orçamento total entre as células, com stops opcionais acima/abaixo da escada. Os resultados informam execuções, round trips e inventário final.

- **Neutra** opera os dois lados da linha central: as células abaixo dela compram e vendem um nível acima, as células acima vendem short e recompram um nível abaixo. Ela precisa de um número ímpar de níveis.
- Uma compra repousa apenas em uma linha **abaixo** do último fechamento (uma venda acima dele), e é executada na linha, ou na abertura quando o candle abre além dela. Os alvos são executados do mesmo jeito.
- Um **stop** abaixo ou acima da escada é executado no seu nível (na abertura em um gap), depois das execuções que o preço encontrou no caminho até ele, e então interrompe a grade.
- Sem limites, a escada abrange o intervalo conhecido até agora: a mínima mais baixa e a máxima mais alta dos candles anteriores a cada um.
- Fora da janela de trading com *fechar*, o inventário sai na abertura, antes de qualquer outra coisa no candle.

### DCA (plano de poupança)

Um terceiro modo ao lado das regras de sinal e da grade, para a forma como a maior parte do dinheiro é de fato investida: uma **cesta ponderada**, comprada ao longo do tempo, nunca rebalanceada.

- **Pesos, fixos.** Cada euro aplicado é dividido pelos pesos que você define por ticker. Nada é rebalanceado, então uma regra que dispara em um ativo de cinco aplica a parcela própria desse ativo.
- **Dinheiro entrando.** O capital inicial é comprado de uma vez na primeira barra de cada ativo. Tudo depois disso é **dinheiro novo**: um aporte recorrente (por barra, dia, semana, mês, trimestre ou ano, investido na chegada ou mantido em caixa), e regras de compra que pagam um valor quando sua condição vale.
- **Regras de compra**: um valor fixo, uma % do caixa, da carteira ou da base de custo, com um número máximo de disparos e um cooldown, executadas na abertura da próxima barra.
- **Regras de venda**: uma % da posição, a posição inteira, um número de unidades ou um valor, acionadas por um **objetivo de ganho**, uma condição, ou ambos, com o produto mantido em caixa ou retirado.
- **Condições** são os grupos de regras comuns do motor mais duas famílias escritas para este modo: **métricas de mercado** (queda desde a máxima, alta desde a mínima, variação em N barras, variação desde o início, volume relativo) e a **posição ao vivo** (P&L %, desvio desde a última compra, custo médio, unidades, valor, peso %, caixa %, drawdown). Elas são avaliadas por padrão sobre um **índice de cesta ponderada**, ou por ativo, que então compra apenas os ativos que valem.
- **Medidas para um plano de poupança**, não para uma estratégia: drawdown e Sharpe sobre a curva **ajustada por depósitos (ponderada pelo tempo)**, para um depósito não ser lido como alta; retorno sobre o dinheiro aportado; **IRR** para o retorno ponderado pelo dinheiro; e um benchmark do mesmo total aportado aplicado de uma vez no início.

Dimensionamento, pirâmide e stops não se aplicam aqui: as regras do próprio plano decidem cada execução.

### Janela de trading

Uma etapa de **Filtros** decide *quando* a estratégia pode abrir, no relógio que você escolher: um fuso horário nomeado (`America/New_York`), que segue o horário de verão, ou um offset UTC fixo, que não segue:

- **Dias da semana** e **sessões** (várias por dia, um fim antes do início passa da meia-noite).
- **Calendário**: opere apenas em datas dadas, ou nunca nelas. *Nunca* vence *apenas*.
- Fora da janela a posição é **mantida** ou **fechada**, e os aumentos de pirâmide também podem ser bloqueados. As entradas são controladas; saídas, stops e take-profits continuam rodando em toda barra.

### Custos e realismo de execução

- **Slippage**: um número fixo de ticks ou uma porcentagem do preço, aplicado a toda execução.
- **Funding**: uma taxa anual constante sobre o nocional aberto para estimativas de perp (longs pagam, shorts recebem).
- **Circuit breakers**: interrompe o trading após uma perda diária máxima (pelo dia) ou um drawdown máximo (pela execução).
- **Perfil do instrumento**: tick de preço, passo de lote, quantidade mínima e multiplicador do contrato, para que tamanhos e preços se ajustem a um contrato realista. Toda execução e todo stop, alvo, limit e linha de grade é arredondado para o tick, contra o trader: uma compra paga o tick acima, o stop de um long fica um tick abaixo.

### Execução de ordens {#execution}

Como stops e alvos são executados, sempre:

- Um trade é testado contra seu stop e take profit **no candle em que abre**, não a partir do próximo.
- O **take profit é uma ordem limit**: é executado no alvo, sem slippage e sem spread cobrado, assim que o lado que negocia o alcança (o bid para um long, o ask para um short), ou apenas quando o preço **atravessa** o alvo, se você escolher isso (Avançado, *Execução*). Um candle que **abre além do alvo** o executa nessa abertura, antes de qualquer outra coisa no candle.
- O **stop loss é uma ordem stop**: é executado no stop, ou na abertura quando o candle dá um gap além dele, e paga spread e slippage.
- Quando um candle alcança **tanto** o stop quanto o alvo e nada mais diz qual veio primeiro, o stop vence.
- Um trade fechado dentro de um candle (stop, alvo, limit) não é reaberto na abertura desse candle, um preço anterior à saída: uma nova entrada espera o próximo candle.
- Todo sinal decidido em um fechamento é acionado na **próxima abertura**: uma entrada, a condição de saída e *sair quando a entrada deixa de valer*. Nada é executado no fechamento que produziu a própria decisão.
- MAE e MFE contam apenas o que o trade viveu: da execução até a saída, nunca o restante do candle depois de ele sair.

Opções da etapa **Avançado** (*Execução*), todas desligadas por padrão:

- **Ordem de entrada**: market, ou **limit**. Um limit repousa abaixo da referência para comprar e acima dela para vender, a um offset (porcentagem, distância de preço ou múltiplo de ATR) do fechamento do candle do sinal ou da abertura do próximo candle. Ele continua válido pelo número de candles que você definir, é executado ao toque ou apenas quando o preço o atravessa, e é executado ao seu próprio preço sem slippage (na abertura quando um candle abre além dele). Um sinal que continua valendo não move uma ordem em repouso. Os aumentos de pirâmide seguem a mesma regra.
- **Ordem de saída**: a mesma escolha para saídas por sinal (a condição de saída, e *sair quando a entrada deixa de valer*). Um limit de saída que não é executado a tempo **vira market** na próxima abertura ou é **cancelado**. Um stop-and-reverse continua sendo uma inversão a mercado.
- **Verificar timeframe menor para SL/TP**: quando um candle alcança tanto o stop quanto o alvo, ou um limit é executado no meio do candle, a execução lê um timeframe menor do mesmo instrumento (mesmo provedor) dentro *apenas desse candle* para ver o que veio primeiro. Ela lê primeiro um conjunto de dados armazenado nesse timeframe, depois candles baixados por uma execução anterior, que são mantidos para as execuções seguintes. *Auto* usa o timeframe armazenado mais fino, caso contrário o mais fino que o provedor serve em uma requisição por candle. Candles de timeframe menor que não correspondem ao candle (extremos diferentes) não são usados.
- **Baixar candles faltantes de timeframe menor**: com esta opção, os candles de que uma execução precisa e não tem são baixados do provedor, e apenas esses. Depois de uma execução, um aviso diz quantos candles foram resolvidos como stop por falta deles, com o custo (requisições e tempo) e uma caixa para buscá-los. Um download de até cerca de 4 minutos começa sozinho numa janela de progresso; um mais longo espera por você, com o limite de taxa do provedor e a cota restante no seu connector, já que pode falhar quando não sobra o bastante. A execução então é repetida com os candles baixados. Quando o provedor recusa (sem permissão ou assinatura para esses dados, uma chave, um limite de taxa) ou falha três vezes seguidas, a execução para de pedir a ele e diz isso ao lado dos resultados. Um [bot](/pt/modules/robots) com a opção baixa os candles sob o candle que acabou de fechar quando precisa deles, esperando um momento para o provedor publicá-los; sem a opção, ou quando eles nunca vêm, o stop vence.
- **Usar preços bid/ask**: as execuções leem o bid e o ask em vez do meio e do spread (uma compra a mercado paga o ask, o stop e o alvo de um long disparam no bid). Eles são buscados do provedor apenas para os candles em que uma execução pode acontecer, da forma mais fácil que ele oferece (veja a tabela abaixo), e mantidos para as execuções seguintes. Uma busca curta começa sozinha depois da execução, uma longa pergunta antes, com a mesma janela de progresso do timeframe menor. Um candle sem bid/ask usa o spread, e o resultado diz quantos usaram. Provedores sem bid/ask histórico deixam a opção desligada e dizem por quê.
- **Taxa de maker separada** (no bloco de Custos): execuções limit (limits de entrada e saída, take profit) pagam sua própria taxa, negativa para um rebate.
- **Preços brutos**: ações e ETFs são precificados em barras ajustadas por splits e dividendos quando o provedor as oferece (Yahoo, EODHD, Alpaca; as barras da Interactive Brokers vêm ajustadas por splits). Marque para rodar com os preços como negociados. Um conjunto de dados de ações sem série ajustada é sinalizado ao lado dos resultados.

O resultado mostra as ordens limit colocadas, executadas e expiradas, em quantos candles havia um stop e um alvo ao alcance e como foram resolvidos (timeframe menor ou pior caso), e quantas execuções foram precificadas em bid/ask.

#### Bid/ask e preço ao vivo por provedor {#bid-ask-providers}

| Provedor | Bid/ask histórico (backtest) | Preço ao vivo (stops, alvos, limits do bot) | Bid/ask ao vivo (execuções do bot) |
|---|---|---|---|
| Capital.com | Candles de bid e ask | Sim | Sim |
| OANDA | Candles de bid e ask | Não, verificado no fechamento do candle | Não usado |
| Interactive Brokers | Séries de candles de bid e ask | Sim | Sim |
| FOREX.com | Candles de bid e ask | Não, verificado no fechamento do candle | Não usado |
| Alpaca | Cotações na abertura e no fechamento do candle (ações, ETFs, cripto) | Sim | Sim |
| Massive | Cotações na abertura e no fechamento do candle (ações, ETFs, opções, forex) | Sim | Sim |
| Binance, Binance Futures, Kraken, OKX, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, Coinbase | Nenhum, o spread se aplica | Sim | Sim |
| TradeStation, Yahoo, EODHD, Alpha Vantage | Nenhum, o spread se aplica | Não, verificado no fechamento do candle | Não usado |

Com cotações lidas na abertura e no fechamento, o spread dentro do candle é a média delas em torno da máxima e da mínima do próprio candle.

#### Bots no preço ao vivo {#paper-live}

Um [bot de trading](/pt/modules/robots) (o que as sessões paper se tornaram) lê seus sinais em candles fechados, no seu timeframe, e observa seus níveis no preço ao vivo no meio-tempo:

- O **stop loss, o take profit e as ordens limit** (entrada e saída) disparam no primeiro preço ao vivo que os alcança, sem esperar o candle fechar. O **trailing stop** ainda se move a cada fechamento, e o preço ao vivo o aciona no nível definido então.
- A execução é precificada no bid/ask ao vivo quando a estratégia usa bid/ask, caso contrário no preço ao vivo: o spread e o slippage da estratégia não são somados, já que os custos são os do broker. Ela é **alertada de imediato**, e a próxima execução a reproduz no seu candle como aconteceu, sem um segundo alerta.
- Um provedor sem preço ao vivo para o instrumento é nomeado no assistente do bot e nas configurações do bot: ali, stops, alvos e limits são verificados no fechamento do candle. Se o feed ao vivo para, ou o app está offline, o candle assume de novo e o log do bot diz isso.
- Uma entrada é **alertada no fechamento que dá seu sinal**. Uma ordem a mercado é anunciada ao preço desse fechamento, com seu tamanho (tomado sobre o patrimônio marcado nesse fechamento) e seu **valor** em dinheiro para um broker que aceita uma ordem nocional em unidades fracionárias, depois executada na próxima abertura: no primeiro preço ao vivo quando o provedor transmite um (seu stop e alvo são então observados ao vivo a partir dessa execução), caso contrário na abertura desse candle depois que ele fechou. O preço é atualizado sem um segundo alerta. Uma ordem limit é anunciada quando é colocada (*Acionando ordem limit*), e sua execução é alertada quando acontece.
- Uma entrada limit executada ao vivo recebe seu stop e alvo da próxima execução; até lá essa posição é protegida no fechamento do candle.

Um bot roda o mesmo motor do backtest, com os sinais, o stop, o alvo e as opções de execução da estratégia, mas não os seus custos, janela de trading, capital nem instrumento (veja [Executar como bot](#run-as-robot)). Com *Baixar candles faltantes de timeframe menor* ou bid/ask ligados, uma execução busca o que o candle que acabou de fechar precisa, esperando um momento para o provedor publicá-lo. O dashboard do bot lista as ordens que ele tem pendentes.

### Estratégias e indicadores personalizados {#strategies-and-custom-indicators}

- **Estratégias nomeadas**: salve, busque, duplique e edite configurações completas de estratégia. A janela **Estratégias** busca por nome ou tag, filtra por tag e ordena das mais recentes ou das mais antigas; cada linha tem *Abrir*, *Automatizar* (veja [Executar como bot](#run-as-robot)), duplicar e excluir. Salvar pede um nome e tags, e sobre uma estratégia já salva oferece *Guardar como nova* ou *Substituir*.
- **Versões de estratégia** (opcional): com o versionamento ligado em [Configurações → Versões](/pt/config/settings#versioning), uma estratégia salva pode ser versionada pelo menu de histórico no cabeçalho. Salve uma versão (datada, com uma nota opcional), reveja o que cada etapa dizia, restaure-a (o estado restaurado é salvo como uma nova versão, anotada com a data da versão restaurada, e mantém seu nome) ou exclua-a. O histórico abre em uma janela com busca em notas e datas; a versão que corresponde à estratégia atual é marcada. As notas são limitadas a 500 caracteres. As edições não salvas são salvas antes de a versão ser tirada. Desligar o versionamento de uma estratégia pergunta se você quer manter ou excluir suas versões. Excluir uma estratégia com versões pergunta se você quer mantê-las; as mantidas podem restaurá-la em **Estratégias eliminadas** no cabeçalho da janela **Estratégias**. Agents com acesso de escrita ao Backtest podem fazer o mesmo por [MCP](/pt/config/ai-agents), salvando uma versão após cada atualização como um commit.
- **Indicadores personalizados**: monte os seus a partir de etapas nomeadas, sem código. Cada etapa aplica um indicador integrado a uma **fonte** (um campo de preço ou a saída de uma etapa anterior) ou calcula uma **fórmula** referenciando etapas anteriores pelo nome (`@volume / @vol_avg`, com `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). Isso permite encadear indicadores: uma Hull MA de um RSI, um MACD de um RSI, uma razão de volume suavizada e assim por diante. Indicadores que leem candles completos (ATR, Stochastic, ADX, VWAP…) só se aplicam ao preço, não a uma etapa derivada. As etapas destacadas são a saída. Os indicadores personalizados viram operandos no editor de regras ao lado dos integrados, e a biblioteca é **compartilhada com o gráfico**, que desenha a mesma definição ([Indicadores personalizados no gráfico](/pt/modules/charts#custom-indicators-on-the-chart)).
- **Seletor de indicadores pesquisável**: escolha indicadores de uma lista agrupada com filtro por digitação (tanto no editor de regras quanto no construtor de indicadores personalizados) em vez de rolar um dropdown longo.

### Janelas de datas e varreduras de parâmetros (API)

**Janelas de datas.** O *Período do backtest* (*Início*, *Fim*) da etapa **Dados** restringe o intervalo simulado de cada conjunto de dados selecionado, cada um cortado aos candles que tem; vazio, a execução usa todos os dados. É o que a validação walk-forward e o fatiamento por regime precisam: rode 2019 a 2021, depois 2022 a 2024, e compare. Pela API, a mesma janela é `from` / `to` em uma execução (e na prévia de alinhamento), com `to` incluindo o dia inteiro.

**Varreduras de parâmetros** vivem na API e não no formulário. Elas existem para o [assistente](/pt/modules/agent) e para quem controla o app por [MCP](/pt/config/ai-agents):

- **`POST /api/backtest/sweep`**: execute uma grade de parâmetros no servidor e receba **todas as tentativas de volta**, junto com a contagem de tentativas. Os caminhos da grade alcançam arrays (`long.entry.conditions.0.left.period`), então os períodos dos indicadores são varríveis; limitado a 4 eixos e 64 tentativas.

Uma varredura também retorna um **Sharpe deflacionado**: o Sharpe que a melhor de N estratégias *sem valor* esperaria alcançar, dado o quanto essas tentativas específicas variaram. Compare o vencedor com essa barra, não com zero: em barras diárias reais, a melhor de oito médias móveis cruzadas marcando 0,59 contra uma barra de seleção de 0,70 significa *nenhuma evidência de vantagem*, o que o máximo sozinho teria escondido.

Ela também retorna a **probabilidade de overfitting do backtest** (PBO) da grade: as curvas de patrimônio das tentativas são cortadas em 16 blocos, cada metade é usada uma vez como conjunto in-sample e uma vez como out-of-sample, e a PBO é a parcela de divisões em que o vencedor in-sample fica na metade de baixo fora da amostra. A aba [Comparar](#quant) do Quant calcula o mesmo número em execuções salvas.

### Otimizador

Pegue uma execução terminada e **varie seus parâmetros**: comprimentos e limiares de indicadores por lado, stops (stop móvel incluído), dimensionamento, custos, limites da carteira, configurações de grade, e quais dias da semana excluir (todo subconjunto é tentado). Cada parâmetro recebe um de / até / passo, e o cabeçalho conta as variantes conforme você as amplia, limitado para a grade continuar finita.

- **Antes de começar**, ele estima o custo a partir do que execuções passadas mediram na sua máquina: milissegundos por variante, workers, tempo total. Você pode parar a qualquer momento e manter o que foi calculado.
- O **ranking** é pela métrica que você escolher (Sharpe, Sortino, retorno, P&L líquido, profit factor, win rate, expectancy, trade médio, drawdown máximo, trades); qualquer coluna reordena depois. Com uma divisão out-of-sample, todo número ranqueado é o **in-sample**, e o retorno out-of-sample é mostrado mas nunca ranqueado: um vencedor escolhido nele o teria visto.
- A **análise** mostra a dispersão da métrica escolhida em todas as variantes: pior, média, melhor, e quantas ficaram positivas. Um único número bom significa pouco se seus vizinhos são péssimos. Por parâmetro, ela mostra a média de cada um dos seus valores e o seu melhor: um parâmetro cujas barras têm todas a mesma altura não importou.
- A **nuvem 3D** desenha um ponto por variante em três eixos que você escolhe (uma métrica ou um parâmetro varrido), colorido como lucrativo, perdedor ou neutro. Arraste para girar, use a roda para zoom, estreite cada eixo com o seu controle deslizante e clique num ponto para abrir essa variante.
- **Desconto por múltiplos testes**: medido nos candles por ano que os dados realmente têm (um mercado 24/7 tem cerca de cinco vezes mais candles horários que uma ação), o melhor Sharpe é mostrado contra a **barra de seleção**, o Sharpe que a melhor de tantas estratégias *sem valor* esperaria alcançar. Abaixo da barra, tentar tantas variantes basta para explicar o vencedor.
- Clique em uma variante para ler seu **backtest completo**, reproduzido a partir das próprias configurações. Nada é armazenado até você **mantê-la** no histórico.

### Divisão out-of-sample

Divida os dados em uma cabeça **in-sample** e uma cauda **out-of-sample**; a estratégia roda nas duas e os dois blocos de estatísticas (retorno, profit factor, win rate, drawdown máximo, trades) são mostrados lado a lado. Uma grande diferença entre as colunas é sinal de overfitting.

### Executar como bot {#run-as-robot}

*Uma execução terminada, deixada rodando para a frente.* **Executar como bot** em um resultado, ou **Automatizar** em uma estratégia salva na janela **Estratégias**, abre o assistente do [Trading Bots](/pt/modules/robots), onde os instrumentos, a conta, o capital, as proteções, a agenda e as notificações são definidos. As sessões paper agora vivem lá, com seus dados, concessões e canais; um antigo link de paper abre a página do bot.

Um bot roda o motor de backtest comum, nos seus próprios termos:

- **Só os sinais são congelados.** As entradas, saídas, stop e alvo da estratégia são mantidos como rodaram; editar a estratégia depois não muda nada no bot até você atualizá-lo. O dinheiro é do bot: a sua alocação, a parte em uma posição, a alavancagem e as entradas por posição (uma numa conta de broker). As suas exclusões substituem a janela de trading da estratégia. Taxas, spread, slippage e funding ficam por conta do broker, e o tamanho do tick, o valor do ponto e o passo de tamanho vêm da bolsa.
- **Os seus próprios instrumentos.** A etapa *Instrumentos* do assistente escolhe o que o bot opera, cada um com a sua fonte de dados, que pode ser mudada depois.
- **Ele começa agora, não no passado.** Um bot de sinal age só sobre o último candle fechado: o que a janela mostra antes dele nunca é registrado nem alertado, e as posições que ele toma são levadas adiante como foram executadas. Um bot de grade ou de DCA semeia o seu book a partir da janela uma vez, resumido em um único evento.
- **No relógio da estratégia.** O bot roda a cada fechamento do timeframe da sua estratégia e decide sobre o candle que acabou de fechar. Ele **baixa o candle que espera**, uma vez fechado; uma execução que não encontra candle novo não custa nada. A agenda definida no assistente planeja um **relatório de estado**, não as execuções.
- **Primeira execução na criação.** O bot roda de imediato, numa janela que acompanha o download do seu histórico (*Continuar em segundo plano* para fechá-la). Numa conta de broker, a mesma janela então oferece *Armar*.
- **Exclusões**: dias inteiros, intervalos de horas e intervalos de datas no fuso horário do bot, em que ele não abre nada e continua gerindo as suas saídas. Com *Sair do mercado*, ele também cancela as suas ordens e fecha as suas posições quando um período começa.
- Seus stops, alvos e limits são observados [no preço ao vivo](#paper-live) entre os fechamentos.

### Resultados

- Estatísticas de destaque: retorno (vs **buy & hold**), PnL líquido e taxas, win rate, profit factor, expectancy, drawdown máximo, Sharpe/Sortino. Numa carteira, o buy & hold é uma cesta de pesos iguais dos seus ativos.
- **Avisos** acima dos resultados dizem o que os números escondem: nenhum trade aberto (com o que verificar), menos de 30 trades, trades que duram cerca de uma barra, uma execução sem custos, uma cauda out-of-sample sem trade.
- **Buracos nos dados.** Nenhum trade atravessa um trecho de candles faltantes: um trade cortado por um fica fora dos resultados, contado e listado (*Mostrar operações excluídas*). Cada buraco diz se ainda não foi baixado, se está baixando ou se não há dados no provedor, e *Baixar os dados ausentes* enfileira os downloads a partir do resultado.
- **Curva de patrimônio** sobreposta ao preço com marcadores de entrada/saída.
- Um **resumo de desempenho** completo (lucro/perda bruto, payoff ratio, maior ganho/perda, máximo de ganhos/perdas consecutivos, média de barras em trade…) e a **lista de trades** completa com **MAE/MFE** por trade (pior perda aberta / melhor lucro aberto enquanto no trade), filtrável, e motivos de saída (sinal esmaeceu, sinal de saída, stop-loss, stop móvel, take-profit, revertido, reinício da grelha, janela fechada, fim dos dados).
- **Insights** numa execução salva lê os seus trades em busca de padrões que valem uma ação, veja [Insights](/pt/modules/journal#insights).
- **Histórico** guarda cada execução por conta própria, as últimas 300; uma execução que você favorita, ou nomeia com *Salvar resultados*, nunca é descartada. A janela **Histórico** busca por símbolo ou nome, mostra *Todas* ou *Favoritas*, e por execução oferece *Carregar configurações*, *Relatório*, favoritar e excluir, além de *Limpar histórico*. O menu **Relatórios** de uma execução terminada a exporta inteira, por lado e por ativo: um **PDF** com todos os gráficos (*Imprimir / PDF* abre a página do relatório para o navegador imprimir), ou **Markdown** apenas com os números (*Baixar .md*). Nenhum dos dois traz a lista de trades; o arquivo recebe o nome da estratégia e do momento em que foi exportado.

## Quant Tools {#quant}

Análises sobre seus conjuntos de dados, seus backtests salvos e, para derivativos, direto de um provedor. As abas vêm em seis grupos.

Quais abas precisam do quê:

- **Ativo** e **Multiativos** leem conjuntos de dados armazenados do [Historical Data](#histdata). **Buscar um símbolo ao vivo** no seletor armazena um na hora, como no [Backtest](#backtest).
- **Estratégia** lê execuções salvas do [Backtest](#backtest).
- **Dimensionamento** e **Calculadoras** recebem números que você digita (o alvo de volatilidade também lê um conjunto de dados).
- **Derivativos** lê um [connector](/pt/config/connectors) da Interactive Brokers ou da Massive concedido ao Quant.

### Ativo

Um conjunto de dados e uma janela de tempo, compartilhados por todas as abas do grupo.

- **Risco**: volatilidade histórica anualizada, drawdown máximo, **Value at Risk** e **Conditional VaR** na sua confiança. A cauda além do VaR é estimada de três formas (normal, Cornish-Fisher, um ajuste de Generalized Pareto das piores perdas). Uma tabela lista os piores drawdowns com sua profundidade, datas e as barras que levou para chegar ao fundo e se recuperar, já que um único número de drawdown máximo esconde quanto tempo o buraco levou para ser preenchido.
- **Estatística**: que tipo de série é esta.
  - Distribuição contra uma normal de mesma média e volatilidade: assimetria, curtose em excesso, um gráfico QQ.
  - Dependência serial: autocorrelação dos retornos e dos retornos absolutos, com p-valores de Ljung-Box. Os retornos raramente mostram alguma, os retornos absolutos geralmente mostram: é o agrupamento de volatilidade.
  - Tendência ou reversão à média: Hurst (R/S e DFA), razões de variância por horizonte e a meia-vida do preço.
  - Estacionariedade: ADF e KPSS, lidos juntos.
  - Se o Sharpe é distinguível de sorte: t-stat, Sharpe probabilístico, comprimento mínimo de histórico.
- **Volatilidade**:
  - Cinco estimadores sobre as mesmas barras. Close-to-close usa apenas os fechamentos; Parkinson, Garman-Klass, Rogers-Satchell e Yang-Zhang também leem a amplitude da barra.
  - Seus caminhos móveis.
  - Um **cone de volatilidade** que diz se a leitura de hoje é alta ou baixa para o seu horizonte.
  - Uma previsão **GARCH(1,1)** com sua persistência e meia-vida de choque.
- **Regimes**:
  - Um modelo oculto de Markov gaussiano divide os retornos em 2 a 4 estados, o mais calmo primeiro, e sombreia o gráfico de preço pelo estado mais provável.
  - O retorno, a volatilidade, o tempo gasto e a permanência típica de cada estado.
  - As probabilidades de transição, e em qual estado o mercado mais provavelmente está agora.
- **Eventos**: escolha uma condição (gap, grande fechamento, cruzamento de SMA ou RSI, nova máxima ou mínima de N barras, sequência, pico de volume) e veja o que o mercado fez depois.
  - Retornos futuros em vários horizontes contra a linha de base incondicional sobre as mesmas barras, com um p-valor por horizonte.
  - O caminho médio em torno do evento.
- **Sazonalidade**:
  - Um heatmap mês × dia da semana de retorno médio, volatilidade, amplitude da barra ou volume, mais faixas por mês, dia da semana e (apenas intradiário) hora.
  - Cada célula mostra sua contagem de amostras e win rate. O relógio horário é **UTC**.

### Multiativos

Dois ou mais conjuntos de dados com o mesmo timeframe.

- **Carteira**: matriz de correlação, **fronteira eficiente** (uma nuvem de alocações aleatórias; clique no ponto de Sharpe máximo ou de volatilidade mínima para ler seus pesos) e **risk parity**.
- **Pares**:
  - Cointegração (Engle-Granger, e Johansen nas duas direções) e o spread com seu hedge ratio, z-score e meia-vida.
  - Correlação e beta móveis.
  - Correlação lead-lag e causalidade de Granger, para ver se uma série se move primeiro.
- **Cesto**:
  - **PCA**: quantas apostas independentes o cesto realmente tem.
  - Um **dendrograma** de correlação: quem se move junto.
  - Uma alocação de **hierarchical risk parity**.
  - Uma tabela de força relativa em 1, 3, 6 e 12 meses.
  - Um stress test que mantém uma ponderação em cada crise passada que os dados cobrem (2008, 2020, 2022 e outras).
- **Regressão**:
  - Os retornos de um ativo sobre um ou mais conjuntos de dados de fatores (um índice, títulos, ouro, um setor).
  - Alpha com seu t-stat, o beta de cada fator, R², tracking error e information ratio.
  - Captura de alta/baixa e um beta móvel.

Misturar classes de ativos é permitido, inclusive provedores diferentes: as barras são associadas pelo **período** a que pertencem, não pelo timestamp que o provedor lhes deu. Um candle diário de cripto abre às 00:00 UTC e um de ações dos EUA no início da sessão de Nova York, e os dois são o mesmo dia. Duas coisas decorrem disso, e o painel diz qual se aplicou:

- Um cesto que mistura um mercado 24/7 com um de horário de bolsa é medido **semanalmente**. Alinhado diariamente, o movimento de fim de semana do ativo contínuo cairia na mesma linha da segunda-feira do outro e subestimaria o quanto eles realmente se movem juntos.
- A anualização é **contada no relógio** em vez de presumida: os mesmos conjuntos de dados diários são 252 períodos por ano em uma bolsa e 365 em um mercado 24/7.

Os conjuntos de dados intradiários são a exceção: barras de 4h ancoradas em uma sessão de trading e barras de 4h ancoradas no relógio ficam 90 minutos distantes, então um cesto intradiário de provedores mistos é recusado em vez de aproximado. Use conjuntos de dados diários, ou um provedor para o cesto inteiro.

### Estratégia

Execuções de backtest salvas. Cada execução é reproduzida no servidor para regenerar seus trades exatos.

- **Monte Carlo**: reamostra os trades de uma execução milhares de vezes (um a um, ou em blocos para manter as sequências juntas).
  - **Bandas de percentis** no caminho do patrimônio, patrimônio final e drawdown máximo.
  - A probabilidade de terminar com prejuízo.
  - Um **risco de ruína**: a parcela de caminhos cujo patrimônio chegou a cair a um limiar que você define.
  - A curva de patrimônio real desenhada por cima.
- **Operações**: quanto os trades valem por unidade de risco.
  - Expectancy em moeda e em **R**, a distribuição de múltiplos de R e **SQN** (em no máximo 100 trades, com a classificação de Van Tharp).
  - A dispersão **MAE/MFE**: quanto calor os ganhadores aguentaram, até onde os perdedores correram antes.
  - 1R é o stop quando a execução tem um stop percentual, caso contrário a perda média, e a página diz qual. Execuções de grade e DCA não registram MAE/MFE, então a dispersão fica de fora para elas.
- **Comparar**: 2 a 20 execuções nas suas datas em comum.
  - Curvas de patrimônio rebaseadas, uma tabela de retorno, volatilidade, Sharpe e drawdown, e a correlação dos seus retornos.
  - O **Sharpe deflacionado** da melhor execução, as outras contando como as tentativas de onde ela foi escolhida.
  - A **probabilidade de overfitting do backtest** (PBO, por validação cruzada combinatorialmente simétrica sobre 8 a 16 blocos). Uma PBO acima de 50% significa que o vencedor in-sample normalmente cai na metade de baixo fora da amostra.

### Dimensionamento

- **Tamanho da posição**: a partir da sua banca, entrada, stop e risco (porcentagem ou fixo), o **tamanho, nocional, margem, exposição e reward:risk**. Ele pode **sugerir stops** a partir de um conjunto de dados (volatilidade, ATR, swing) e preencher a entrada com o último fechamento.
- **Kelly**: a fração de Kelly a partir do win rate e do payoff, com meio e quarto de Kelly. O Kelly cheio maximiza o crescimento de longo prazo mas oscila muito; a maioria dos traders dimensiona em meio ou quarto.
- **Alvo de vol**:
  - Mantenha a volatilidade-alvo ÷ volatilidade estimada do ativo, com a estimativa móvel ou EWMA, limitada a uma alavancagem máxima.
  - Cada barra é dimensionada na estimativa conhecida antes dela, então não há look-ahead.
  - Mostra o peso e as unidades a manter agora para o seu patrimônio, e o histórico escalado contra manter o ativo sem ajuste.
- **Risco de ruína**: a chance de que um win rate, um payoff e um risco por trade alcancem um dado drawdown, com um valor fixo ou uma fração fixa arriscada por trade. Três respostas:
  - As formas fechadas: Vince, para um valor fixo; o limite de Cramér-Lundberg, para qualquer dimensionamento.
  - Uma simulação sobre o número de trades que você definir, com seu erro padrão e a curva de ruína por contagem de trades.

### Calculadoras

- **Opções**: preço e gregas de Black-Scholes-Merton (vega e rho por ponto, theta por dia), uma árvore binomial para exercício americano com o prêmio de exercício antecipado, e a **volatilidade implícita** de um preço cotado.
- **Base de futuros**: a partir de um preço à vista e de um futuro, a base, o carry que ela implica por ano, o repo implícito, o valor justo à sua taxa e yield, e o roll yield até o próximo contrato.
- **Capitalização**:
  - Aonde levam um capital e um retorno por período, com aportes.
  - O retorno necessário para atingir um alvo, e quantos períodos leva.
  - O ganho necessário para subir de volta de um drawdown.
- **Teste de Sharpe**: para um Sharpe citado sem seus dados.
  - Ele é distinguível de zero, ou de um benchmark?
  - De que tamanho de histórico ele precisa?
  - O que sobra dele depois de considerar o número de estratégias tentadas (Sharpe deflacionado, com assimetria e curtose)?

### Derivativos

Estes leem o provedor diretamente em vez de um conjunto de dados armazenado, então precisam de um connector da **Interactive Brokers** ou da **Massive** concedido ao Quant.

Uma execução são dezenas de requisições ao provedor, cadenciadas por ele. A página mostra as requisições feitas sobre as planejadas e o que está sendo buscado. O que foi buscado é mantido por seis horas, então mudar uma taxa ou uma regra de roll recalcula sem perguntar de novo ao provedor.

- **Curva de futuros**: os contratos datados de um produto (`ES@CME` na Interactive Brokers, `ES` na Massive), os expirados incluídos.
  - A **estrutura a termo** na última sessão encerrada.
  - O **roll yield** entre o contrato da frente e o seguinte ao longo do tempo.
  - Uma série contínua de manter o da frente e fazer roll, ajustada retroativamente por razão para terminar no preço de hoje, ao lado da emendada que dá um salto a cada roll.
  - O roll é uma regra de calendário: o da frente é o contrato mais próximo com mais de *N* dias restantes.
  - Com um ticker à vista (por exemplo `SPX` como índice), acrescenta a base, o carry `ln(F/S)` por ano, o repo implícito, e a distorção de preço contra o valor justo à taxa e yield que você informar.
  - As curvas da Massive usam o preço de liquidação de cada sessão.
- **Superfície de VI**: a cadeia de opções de um subjacente.
  - Alguns vencimentos distribuídos entre o mínimo e o máximo de dias que você definir, strikes out-of-the-money de cada lado, cada preço transformado em uma volatilidade implícita Black-Scholes-Merton.
  - Smiles por vencimento, a **estrutura a termo ATM**, **risk reversal** e **butterfly** de 25 delta, e uma verificação de que a variância total ATM nunca cai de um vencimento para o seguinte.
  - A Interactive Brokers precifica cada opção no último ponto médio horário, tomado na mesma hora do subjacente, então nenhuma assinatura de dados de mercado de opções é necessária. A Massive precifica cada uma no fechamento da sessão.
  - A página informa o número de requisições antes de você começar: em uma chave Massive gratuita (5 por minuto) uma cadeia leva vários minutos.
- **Implícita vs realizada** (somente Interactive Brokers): a volatilidade implícita de 30 dias do subjacente, até dez anos atrás, contra a volatilidade close-to-close antes e depois de cada dia.
  - O **prêmio de volatilidade**: VI menos a volatilidade que se seguiu.
  - **IV rank** e **percentil** sobre um lookback que você escolher.
  - Quão bem a VI previu a volatilidade realizada (uma regressão da realizada que se seguiu sobre a VI).
  - A correlação das variações de VI com os movimentos de preço.

## Opções {#options}

*Leia a cadeia de opções de um subjacente, monte uma estratégia, veja o que ela pode render e o que ela imobiliza.* Apenas para análise: o OpenTraderWorld não envia ordens de opções e as recusa em todas as contas. Uma posição de opção aberta ainda pode ser fechada pelo livro da corretora.

### Fontes

As cadeias vêm de um data connector autorizado para Opções: **Interactive Brokers**, **Massive** ou **Alpaca**. Uma chave gratuita da Alpaca lê o feed indicativo: os negócios têm 15 minutos de atraso e o bid e o ask são cotações modificadas, o que a página informa. Defina o Market data feed do connector como `sip` em um plano pago para ter cotações OPRA. A Alpaca não tem opções sobre índices e classifica ETFs como Equity.

### Cadeia

Escolha uma fonte e um subjacente, depois os vencimentos e strikes a carregar. Uma leitura traz no máximo 8 vencimentos e 400 contratos. Clique em um contrato para ver sua cotação, valor, gregas ao lado das do provedor e payoff. **Colunas** (a engrenagem) escolhe e ordena as colunas da cadeia. Ao lado do subjacente, *Abrir no gráfico*, *Adicionar à watchlist* e *Baixar* (o seu histórico, no Historical Data) agem sobre ele sem sair da página.

Opções sobre ações e ETFs são precificadas como **americanas**, com exercício antecipado; opções sobre índices como **europeias**. Uma IV em branco não é dado faltante: a cotação está no valor do exercício imediato ou abaixo dele, então nenhuma volatilidade pode explicá-la.

### Dividendos

A cadeia precifica com os **dividendos em dinheiro** do seu provedor de dividendos em Fundamentals: os anunciados, depois o padrão da ação projetado adiante e marcado como projeção. Desmarque *Precificar com dividendos em dinheiro* para digitar um yield.

### Construtor

Comece por um modelo do manual, pela cadeia ou à mão. **Estratégias salvas** guarda as pernas sob um nome com notas: carregue uma de volta, duplique-a, exclua-a, ou adicione-a à comparação (*Comparar*) para desenhar o seu payoff sobre o atual. O payoff mostra a posição no vencimento, em uma data à sua escolha e ao longo do caminho até o vencimento. Pernas com vencimentos diferentes são lidas no vencimento mais próximo, com as posteriores precificadas pelo modelo, então seus extremos são estimativas.

- **Deslocamento de IV** move a volatilidade de cada perna no mesmo valor.
- **Sticky strike** mantém a volatilidade de cada strike quando o spot se move. **Sticky delta** a move ao longo do smile da cadeia carregada.
- **Poder de compra** é uma estimativa Reg T baseada na estratégia. Sua corretora pode exigir mais, e a margem de portfólio funciona de outra forma.
- **Exercício antecipado**: uma opção americana vendida pode ser exercida contra você em qualquer dia. O Construtor sinaliza uma call vendida cujo valor no tempo está abaixo do próximo dividendo, uma put vendida cujo valor no tempo está abaixo dos juros sobre seu strike, e qualquer posição vendida dentro do dinheiro na última semana. A verificação lê o preço de cada perna, então ausência de aviso não significa ausência de risco.
- **Probabilidade de lucro** é uma estimativa do modelo, não uma chance real. Os resultados reais costumam ser menores.
- **Comissões, taxas e slippage não são contados**: nenhum connector os publica.

### Volatilidade

Os painéis IV surface e IV history do Quant Tools. Eles usam Black-Scholes, então suas IVs podem diferir um pouco das da cadeia.

## Scanner {#scanner}

O Scanner observa uma lista de instrumentos a cada barra fechada e avisa você quando as suas condições são atendidas. Ele nunca envia uma ordem: um acerto leva ao gráfico. Ele exige o Historical Data, lê pelos [data connectors](/pt/config/connectors) concedidos ao Scanner e notifica nos [canais](/pt/config/settings#notifications) concedidos a ele.

### Itens e colmeias

- Um **item** é um instrumento em um connector em um timeframe. Adicione itens pela busca de símbolos, ou importe uma lista de gráficos ou uma watchlist.
- Um símbolo de watchlist só é adicionado com uma correspondência exata em exatamente um connector concedido ao Scanner. Os outros são listados com o motivo, para adicionar pela busca.
- Uma **colmeia** agrupa itens, e um item pode estar em várias. Um item assume a cor da sua primeira colmeia, a menos que tenha a sua própria.
- Uma colmeia comporta até 200 itens por padrão (de 1 a 2000, definido na aba Colmeias). Cada item é lido uma vez por barra, então uma colmeia grande significa muitas leituras.

### Sinais

Um sinal é uma condição reutilizável, montada de uma de quatro formas:

- **Sinal**: condições sobre preços e indicadores, as mesmas que os backtests e os alertas do gráfico usam, plots de Pine Script da sua biblioteca incluídos. Um sinal que lê um script é avaliado sobre as últimas 400 barras fechadas.
- **Evento**: movimento desde a abertura (da sessão, ou do dia em um fuso horário), movimento ao longo de um número de barras, nova máxima, nova mínima, gap, pico de volume, expansão de amplitude. Um limite dispara na barra que o cruza, não em cada barra além dele. Uma janela que começa no meio da sessão não conhece a abertura, então fica em silêncio.
- **Padrão**: engolfo, pin bar, inside bar, outside bar, doji, martelo, estrela cadente, reversão de três barras, rompimento, consolidação, máximas e mínimas ascendentes, máximas e mínimas descendentes. A regra exata de cada um aparece ao lado.
- **Horário**: sessões de mercado, dias da semana, uma janela de/até ou um horário exato, em um fuso horário. Sozinho é uma agenda; com outros sinais, ele os restringe. Uma barra conta no horário em que fechou.

**Testar** roda um sinal nas barras armazenadas de um item e diz em quantas ele foi atendido.

### Alertas

Um alerta varre um item ou uma colmeia com um ou mais sinais, e todos os sinais precisam ser atendidos na mesma barra fechada. Para um OU, crie dois alertas.

- **Notificar**: um resumo por execução, ou uma mensagem por acerto. Um **intervalo mínimo** bloqueia um segundo acerto no mesmo item durante essa quantidade de minutos.
- **Canais**: nenhum escolhido significa todos os canais concedidos ao Scanner. A notificação no app sempre chega.
- **Executar agora** varre na hora a última barra fechada de cada item. Os novos acertos são registrados e enviados aos canais do alerta, mesmo que ele esteja desativado. O intervalo mínimo se aplica, e a varredura agendada não os repete.
- Um acerto é registrado uma vez por alerta, item e barra, mantido por 90 dias e listado em **Acertos** com os seus valores e um link para o gráfico.
- Um problema (colmeia excluída, colmeia acima do limite, um item que não pode ser lido) aparece no alerta e é notificado uma vez, e mais uma vez quando se resolve.

A varredura roda a cada minuto. Um item só é lido quando uma nova barra fechou desde a última vista: do seu conjunto de dados armazenado quando ele está atualizado, senão com uma pequena requisição pelo seu connector.

### Quadro

O **Quadro** reúne quadros nomeados, mostrados como abas, e só o aberto carrega. Um quadro é um conjunto de visões, e uma visão mostra uma colmeia como **grade**, **favo** ou pequenos gráficos de **linhas** (os primeiros 48 itens).

- **Colorir por**: variação na barra, variação desde a abertura, volume comparado à média, quão recente é o último acerto, ou se um sinal está aceso.
- **Ordenar por** ordena os itens, e **Somente acertos** esconde os que não tiveram acerto.
- **Ao vivo** acompanha o preço ao vivo enquanto a página está aberta, até 100 itens por quadro. Acima disso, e para itens cujo connector não transmite ao vivo, os valores ficam na última barra fechada e o quadro avisa.

No [modo demo](/pt/guide/demo), alertas e configurações são somente leitura, o ao vivo fica desligado e os itens se limitam a conjuntos de dados armazenados.

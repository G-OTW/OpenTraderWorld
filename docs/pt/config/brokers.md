# Contas de broker

Uma **conta de broker** é uma chave somente leitura para o lugar onde você realmente opera. Ela responde três perguntas que ninguém deveria redigitar à mão: o que foi executado, o que estou segurando, o que tenho em andamento.

Gerencie-as em **Configurações → Brokers**, ou pelo botão *Brokers* que todo módulo que lê o seu book coloca ao lado do seletor de conta. Os dois mostram a mesma tela.

::: warning Somente leitura, a menos que ative o trading
As contas de broker leem, e só leem, até ativar o **Trading** numa delas. As credenciais pedidas aqui são de somente leitura, por isso forneça exatamente isso: quando um broker pode emitir uma chave só de consulta, o formulário di-lo. A **Interactive Brokers (Gateway)**, todas as exchanges cripto listadas abaixo e a conta **Paper trading** da própria aplicação aceitam ordens, cada uma atrás do seu próprio interruptor e, exceto o paper, do seu próprio pedido de palavra-passe; as permissões da tabela são para leitura, e operar exige uma chave capaz de colocar ordens. Alpaca, OANDA, TradeStation, FOREX.com, Capital.com, NinjaTrader e Interactive Brokers (Flex) só leem. Veja [Operar a partir do gráfico](/pt/config/trading) para a lista e a chave de cada broker, e [Conta de simulação](/pt/config/paper-trading).
:::

Não confunda com os [data connectors](/pt/config/connectors): aqueles leem **preços**, estas leem **a sua conta**. Duas credenciais diferentes, duas listas diferentes, duas concessões diferentes, de propósito.

## O que você precisa para conectar

| Broker | Credenciais | Permissão a conceder | Lê |
|---|---|---|---|
| **Alpaca** | `api_key`, `api_secret` | Chave da Trading API do ambiente escolhido (live *ou* paper, são chaves separadas) | execuções, posições, ordens, holdings |
| **Binance** | `api_key`, `api_secret` | *Enable Reading*, mais *Enable Spot & Margin Trading* somente se o trading estiver ativado. Sem saques | execuções, ordens, holdings |
| **Binance USDⓈ-M Futures** | `api_key`, `api_secret` | *Enable Reading*, mais *Enable Futures* somente se o trading estiver ativado. Sem saques | execuções, posições, ordens, saldos de margem |
| **Bitfinex** | `api_key`, `api_secret` | *Read* em Account, Wallets, Orders, Positions e History. Sem escrita, sem saque | execuções, posições, ordens, holdings |
| **Bitget** | `api_key`, `api_secret`, `api_passphrase` | *Read-only*. Sem trade, sem saque | execuções, posições, ordens, holdings |
| **Bybit** | `api_key`, `api_secret` | Chave *Read-only* de uma conta de trading unificada, HMAC ou RSA. Sem trade, sem saque | execuções, posições, ordens, holdings |
| **Bybit EU** | `api_key`, `api_secret` | Chave *Read-only* criada na bybit.eu, HMAC ou RSA. Sem trade, sem saque | execuções, ordens, holdings |
| **Deribit** | `api_key` (Client Id), `api_secret` (Client Secret) | Somente os scopes `account:read` e `trade:read`. Sem trading, sem saque | execuções, posições, ordens, holdings |
| **Gate.io** | `api_key`, `api_secret` | Chave API v4, *somente leitura* em Spot e Perpetual Futures. Sem leitura-escrita, sem saque | execuções, posições, ordens, holdings |
| **KuCoin** | `api_key`, `api_secret`, `api_passphrase` | Apenas a permissão *General*. Sem Spot, Margin, Futures ou Withdrawal | execuções, ordens, holdings |
| **KuCoin Futures** | `api_key`, `api_secret`, `api_passphrase` | Apenas a permissão *General*. Sem Futures, sem Withdrawal | execuções, posições, ordens |
| **MEXC** | `api_key`, `api_secret` | Leitura de *Account* e *Order* no spot, leitura de *Order* e *Position* nos futuros. Sem trading, sem saque | execuções, posições, ordens, holdings |
| **OKX** | `api_key`, `api_secret`, `api_passphrase` | Somente *Read*. Sem trade, sem saque | execuções, posições, ordens, holdings |
| **OANDA** | `api_token` + o id da conta | Um token de acesso pessoal. **A OANDA não tem token somente leitura**: o mesmo pode operar | execuções, posições, ordens, holdings |
| **Coinbase Advanced Trade** | `api_private_key` + o nome completo da chave | Chave CDP, somente **View**, criada como **Ed25519**. Sem Trade, sem Transfer | execuções, ordens, holdings |
| **TradeStation** | `client_id`, `client_secret`, `refresh_token` + o id da conta | Login OAuth concedendo `ReadAccount`, `MarketData`, `openid`, `offline_access`. **Não `Trade`** | execuções, posições, ordens, holdings |
| **FOREX.com (StoneX)** | `username`, `password`, `app_key` | Seu login mais a AppKey emitida pela StoneX. **Não existe credencial somente leitura** | execuções, posições, ordens, holdings |
| **Capital.com** | `api_key`, `identifier`, `api_password` | Uma chave de API (a autenticação em dois fatores deve estar ligada) e sua senha personalizada. **Sem nível somente leitura** | execuções, posições, ordens, holdings |
| **NinjaTrader** | `username`, `password`, `cid`, `sec` | Login da plataforma mais o par de chaves da API de desenvolvedor. **Sem chave somente leitura** | execuções, posições, ordens, holdings |
| **Kraken** | `api_key`, `api_secret` | *Query Ledger & Trade History* e *Query Open Orders* | execuções, ordens, holdings |
| **Kraken Futures** | `api_key`, `api_secret` | Uma chave criada no site de futuros, *General API: Read Only*, *Withdrawal API: No Access* | execuções, posições, ordens, holdings |
| **Interactive Brokers (Flex)** | `flex_token` + um id de query Flex | Token do Flex Web Service: ele lê extratos, não consegue operar | execuções, posições, holdings |
| **Interactive Brokers (Gateway)** | nenhuma (host e porta do Gateway) | IB Gateway ou TWS conectado, com *Enable ActiveX and Socket Clients* marcado. Deixe *Read-Only API* marcado a menos que o trading esteja ativado | posições, ordens, as execuções dos últimos 7 dias |
| **Paper trading** | nenhuma | Nenhuma: roda dentro do app, veja [Conta de simulação](/pt/config/paper-trading) | execuções, posições, ordens |

Os segredos são somente escrita: o app só sabe *quais* nomes estão definidos. Eles podem ser digitados, ou conectados do [Cofre](/pt/config/settings#vault) para que uma chave sirva a várias contas.

### Notas por broker

- **Alpaca**: a configuração *Environment* é `live` ou `paper`, e tem de ser dita em vez de adivinhada, já que os dois vivem em hosts diferentes com chaves diferentes. A Alpaca não informa comissão em uma execução, então os trades importados não trazem taxas: correto para ações sem comissão, aquém da verdade para cripto e opções, cujas taxas chegam como atividades de conta separadas.
- **Binance**, spot e futuros, responde seu histórico de trades **um instrumento por vez**, então uma consulta precisa nomear os instrumentos (`BTCUSDT`, `ETHEUR`). A KuCoin spot faz o mesmo (`BTC-USDT`), assim como a MEXC nos dois livros. Todos os outros brokers aqui respondem a conta inteira.
- **Três venues de cripto param em 90 dias.** Bitget, OKX e Binance futures servem três meses de execuções pela API e nada além; qualquer coisa mais antiga é um download do site deles. O modal de importação mostra o limite e recusa um período que comece antes dele, em vez de devolver uma meia resposta silenciosa.
- **A Bybit serve dois anos de execuções**, uma semana por chamada. A configuração *Books a ler* (`spot`, `linear`, `inverse`, `option`, todos por padrão) funciona como a da Bitget: vale desligar um book que você não negocia. A configuração *Site* nomeia o site que emitiu a chave (`global`, ou um regional: `tr`, `kz`, `ae`, `jp`, `hk`…, ou `testnet`), pois uma chave só funciona nesse site. Uma chave autogerada (RSA) também funciona: cole a sua chave privada em PEM como secret. *Testar conexão* diz se a chave poderia negociar e recusa uma conta clássica, que a Bybit já não atende.
- **As execuções inversas da Bybit não são importadas.** Um contrato inverso (`BTCUSD`) é contado em USD e paga o lucro na moeda, quantidade × (1/entrada − 1/saída), que o diário não calcula. As suas posições e ordens são lidas, convertidas em moedas. As execuções de opções são importadas, como opções.
- **A Bybit EU é um broker à parte.** A bybit.eu é uma plataforma separada da bybit.com, com o seu próprio book spot e as suas próprias chaves.
- A **Gate.io** lê dois livros com uma só chave, escolhidos em *Livros a ler* (`spot`, `futures`, ambos por padrão): o spot e os perpétuos liquidados em USDT, cujas execuções chegam em contratos valorizados pelo tamanho de contrato que a Gate.io publica. Os saldos de uma conta unificada são lidos da conta unificada. A Gate.io não oferece nenhuma chamada que informe as permissões de uma chave, então *Testar conexão* não distingue uma chave somente leitura de uma que poderia operar. Futuros liquidados em BTC e com vencimento, margem e ordens stop não são lidos.
- **A KuCoin são dois brokers.** Spot e futuros são plataformas separadas, lidas com a mesma chave: *KuCoin* para o spot, *KuCoin Futures* para os contratos com margem em USDT e USDC (os com margem em cripto não são lidos). As execuções spot vêm um par por vez, então uma consulta nomeia os pares (`BTC-USDT`); as execuções de futuros vêm para a conta inteira, contadas em contratos e valorizadas pelo tamanho de contrato que a KuCoin publica. *Testar conexão* diz se a chave poderia operar. Uma conta de margem não é lida.
- A **MEXC** lê dois livros com uma só chave, escolhidos em *Livros a ler* (`spot`, `futures`, ambos por padrão): o spot e os perpétuos liquidados em USDT, USDC ou USD1, cujas execuções chegam em contratos valorizados pelo tamanho de contrato que a MEXC publica. Os dois respondem o histórico de trades um instrumento por vez: nomeie os pares spot como `BTCUSDT` e os contratos como `BTC_USDT`, e cada livro lê os nomes escritos do seu jeito. A MEXC serve **30 dias** de execuções spot pela API; o que for mais antigo é uma exportação do site. Uma chave sem endereço IP vinculado expira após 90 dias. Futuros liquidados em cripto e ordens stop não são lidos.
- A **Bitfinex** lê a conta inteira com uma só chave: as carteiras exchange, margin e funding, pares spot e perpétuos juntos, e todas as execuções numa só lista, sem instrumento a nomear nem limite de histórico. Dê ao OpenTraderWorld uma chave só dele: a Bitfinex recusa uma chave que outro programa usou com um nonce maior. Os instrumentos mantêm a escrita da Bitfinex (`tBTCUSD`, `tBTCF0:USTF0`) e as moedas os seus códigos (`UST` é USDt).
- A **Deribit** lê todos os tipos com uma só chave e guarda as execuções para sempre: opções, futuros liquidados em USDC e spot são importados, por moeda e não por instrumento, então nada precisa ser nomeado. **Execuções inversas não são importadas** (`BTC-PERPETUAL`, `BTC-27DEC26`), pelo mesmo motivo que na Bybit; suas posições e ordens são lidas, convertidas em moedas.
- **A Kraken Futures é um broker à parte.** É uma plataforma separada da Kraken spot, com chaves próprias, criadas no site de futuros. A configuração *Ambiente* é `live` ou `demo`: a demo (`demo-futures.kraken.com`) é outro host com cadastro e chaves próprios, e uma conta demo nunca lê o real. Os contratos multicolateral (`PF_XBTUSD`, `FF_XBTUSD_261225`) são lidos em moedas. Os contratos inversos (`PI_`, `FI_`) aparecem como posições e ordens convertidas em moedas ao seu preço; **as suas execuções não são importadas**, pela mesma razão que na Bybit. A taxa de uma execução é lida sem a sua moeda, que a API não indica. As execuções vêm para a conta inteira, 1000 por página; depois de 100 páginas, a API de histórico faz esperar cerca de 6 segundos por página.
- **Uma conta de derivativos não é uma conta spot.** Bitfinex, Bitget, Bybit, Deribit, Gate.io, Kraken Futures, KuCoin Futures, MEXC, OKX e Binance futures podem ficar short, então *Esta conta pode ficar short* vem marcada por padrão ali. Em uma conta Bitget configurada apenas para o book spot, desmarque: uma venda spot sem nada aberto é a venda de uma moeda comprada antes, não um short.
- **Um contrato é contado em contratos.** A OKX informa execuções de derivativos em contratos e publica quanto vale um (`ctVal × ctMult`), o que é lido da lista de instrumentos e carregado como o valor do ponto do trade. Os contratos Bitget USDT-M, Bybit linear e Binance USDⓈ-M são dimensionados na moeda base, então o deles é um. Contratos Execuções de contratos Coin-M (inversos) não são importadas em lugar nenhum: são dimensionados na moeda de cotação e o PnL não é quantidade vezes preço. As posições e ordens inversas da Bybit são lidas, convertidas em moedas.
- **A TradeStation é a única com OAuth.** Não há chave estática: um login único no navegador produz um refresh token, que o app troca por um token de acesso de 20 minutos conforme avança. Conceda `ReadAccount`, `MarketData`, `openid` e `offline_access` nesse login e deixe `Trade` de fora; um token que pudesse operar seria um risco permanente por nada. A TradeStation serve **90 dias** de ordens fechadas; qualquer coisa mais antiga é um extrato do próprio site dela. Uma execução aqui é uma *perna de ordem*, já que a TradeStation publica ordens fechadas e não execuções, e a identidade pela qual uma nova sincronização deduplica é o id da ordem mais a posição da perna nela.
- **A FOREX.com faz login, não usa chave.** As credenciais são o usuário e a senha da própria conta mais a AppKey que a StoneX emite depois de assinados os termos da API, então o mesmo login pode operar: trate-o como um segredo de acesso total e troque a senha ao remover a conta. Um trade importado dali traz **nenhuma comissão**, porque a StoneX cobra pelo spread; se a sua conta cobra comissão, os números aqui ficarão aquém da verdade. O endpoint de histórico de trades não aceita data final nem cursor, então um período amplo é percorrido para a frente em páginas de 200.
- **A Capital.com responde um dia por vez.** Seu log de atividade limita o intervalo entre duas datas a 24 horas, então um ano de trading custa uma chamada por dia; períodos maiores que 400 dias são recusados pelo nome em vez de deixados correr até o limitador de taxa. Todo instrumento da plataforma é um **CFD**, então um CFD de ação é registrado como derivativo e não como a ação, que é o que um formulário de imposto quer. Um deal id nomeia uma posição e não uma execução, então a identidade pela qual uma nova sincronização deduplica é o deal, seu timestamp e sua direção juntos.
- **A NinjaTrader permite duas sessões por login**, e uma terceira fecha a mais antiga: este connector segura uma, e um aplicativo de trading conectado ao lado segura a outra. Sua API de trading é a plataforma Tradovate que ela adquiriu, e por isso os erros dizem `tradovateapi`. Ela responde as execuções que sua sessão enxerga e não publica limite de profundidade, então confira a linha mais antiga que a primeira consulta retornar antes de depender dela para um ano fiscal. O valor do ponto de um futuro é lido do produto do contrato, nunca presumido a partir da raiz.
- **A OANDA não dá token somente leitura.** O token de acesso pessoal que lê esta conta também pode operá-la, e por isso o formulário avisa: trate-o como uma credencial de acesso total e revogue-o ao remover a conta. Nada no app jamais o usa para escrever.
- **A Interactive Brokers** são dois brokers, nenhum com chave de API. *Interactive Brokers (Flex)* lê um relatório salvo pelo Flex Web Service: a configuração, a regra do período e a configuração de fuso horário têm [sua própria seção abaixo](#interactive-brokers-o-flex-web-service). *Interactive Brokers (Gateway)* se conecta ao IB Gateway ou à TWS que você roda, lê ao vivo as posições, as ordens em andamento e as execuções dos últimos 7 dias, e pode [operar a partir do gráfico](/pt/config/trading). As importações do journal continuam vindo do Flex.
- Os limites de taxa são os do broker, e cada linha mostra o que se aplica. A IBKR é a mais estrita: ela monta o extrato sob demanda e recusa uma segunda requisição enquanto uma ainda está sendo gerada.

## Conecte uma

1. **Adicionar conta**, escolha o broker e dê um nome: o nome é o que os seletores dos módulos mostram, então *Kraken principal* é melhor que *Kraken 2*.
2. Preencha as credenciais, ou escolha-as do Cofre. Uma conta sem alguma delas aparece como *incompleta* e é ignorada por todos os módulos até você defini-la.
3. Preencha as configurações não secretas de que o broker precisa: um ambiente (Alpaca, Binance, Binance futures, OKX, OANDA, TradeStation, Capital.com, NinjaTrader, Kraken Futures, Deribit `live` ou `test`), um id de conta (OANDA, TradeStation, Capital.com, FOREX.com, NinjaTrader), a região da OKX (`global`, `eea` ou `us`), o *Demo trading* da Bitget, o nome da chave Coinbase, o id da query Flex e o fuso horário da IBKR, o host e a porta do IB Gateway, o site da Bybit, da Bybit EU ou da Gate.io (Gate.io: `live` ou `testnet`), ou os books a ler (Bitget, Bybit, Gate.io, MEXC).
4. Escolha os **módulos** que ela atende, ou *todos os módulos*.
5. **Testar conexão** alcança o broker e informa o que respondeu: o número da conta e o status, quantos ativos têm saldo, ou qual extrato o token Flex retornou. Se algo estiver errado, o erro nomeia a configuração a alterar.

As concessões são aplicadas no servidor: um módulo que pede uma conta que nunca recebeu é recusado.

## Trading em segundo plano {#background-trading}

Uma ordem que sai sem ninguém olhando, de um [trade no alerta](/pt/config/trading#trade-on-alert) ou de um [bot de trading](/pt/modules/robots), precisa de uma permissão própria na conta: **Trading em segundo plano**, em **Configurações → Brokers**, numa conta com o trading ativado.

- **Assinar o trading em segundo plano** abre os termos e uma lista de declarações. Marque todas, digite o nome da conta e depois **Assinar**. Quando o [bloqueio de trading](/pt/config/trading#trading-lock) está ligado e a conta não é paper, o código do autenticador também é pedido.
- O que você assinou é guardado com a data, o ambiente (paper, sandbox ou real), o idioma e se um código foi verificado, em **Assinaturas**.
- É assinado uma vez por conta, por você: um AI agent ou um workflow do Automator não pode assiná-lo.
- **Desligar o trading em segundo plano** não pede nada e desarma tudo o que está armado na conta. Ativá-lo de novo pede uma nova assinatura.

## O que ela permite fazer

Vários destinos, um só formato. Seja o que você importar e onde chegar, uma importação de broker roda nos mesmos dois trilhos de uma importação de arquivo:

1. **Puxar, depois olhar.** O app pergunta ao broker, dobra a resposta no que o módulo armazena (posições para o journal, um balanço para a carteira, disposições fechadas para o formulário de imposto) e mostra a você. Nada é gravado nesta etapa, então uma consulta de que você não gostou não custa nada.
2. **Confirmar, e manter o fio.** Tudo o que é gravado carrega o id dessa importação, então continua sendo um só objeto depois: *Reverter* apaga exatamente o que criou e nada mais, *Manter, deixar de rastrear* corta o vínculo e deixa as linhas no lugar. Os dois vivem no histórico de importações do módulo.

Duplicatas são trabalho do trilho, não seu. Cada linha importada recebe uma impressão digital, então puxar de novo um período sobreposto reconhece o que já está arquivado, marca na prévia e grava uma só vez.

### Importar trades para o journal {#import-trades-into-the-journal}

**Journal → Importar → Puxar de um broker**. Escolha a conta, o período e o book onde arquivar, e as execuções voltam dobradas em posições, com prévia antes de qualquer gravação.

1. **A conta.** Só aparecem as concedidas ao journal, e uma incompleta avisa. A última conta e o último período usados para um book são lembrados, então a próxima consulta leva dois cliques.
2. **O período**, por data ou com os chips *7 / 30 / 90 / 365 dias*. Leia-o como a janela em que as *execuções* caem, não a janela em que os trades fecharam: uma posição é dobrada a partir das execuções dentro do período, então comece cedo o bastante para pegar a entrada.
3. **Os instrumentos.** A Binance, a KuCoin spot e a MEXC respondem seu histórico um instrumento por vez, então os símbolos são obrigatórios ali e *Sugerir* oferece o que a conta tem. Em todos os outros lugares o campo é um filtro: deixe vazio para a conta inteira.
4. **Shorts.** Uma conta spot não pode ficar short, então uma venda sem nada aberto é informada como erro de linha nomeando a correção (ampliar o período) em vez de virar um short fantasma. Em uma conta com margem, marque *Esta conta pode ficar short*.
5. **Prévia**, depois importar. Os contadores são execuções, trades, dos quais fechados e abertos, mais o que já está no book e o que não pôde ser montado. Cada linha diz qual é antes de você confirmar.

- Mesmo destino e mesma dobra de uma importação de arquivo, menos o mapeamento: uma API responde campos tipados, então as perguntas que um CSV levanta (qual coluna é a data, o decimal é vírgula) não existem aqui.
- **Rodar de novo é seguro.** A identidade de uma posição é sua execução de *abertura*, então ampliar a janela e puxar de novo atualiza o que fechou desde então e deixa o resto em paz, em vez de registrar o mesmo trade duas vezes.
- **Uma atualização é apenas mecânica.** Preços, quantidades, taxas e datas vêm do broker de novo; suas notas, tags, estratégia e campos de modelo são seus e sobrevivem.

### Alinhar uma carteira com o que a conta tem

**Portfolio → De um broker**. Ele lê um **balanço**, não um histórico de trades: a diferença em relação ao seu ledger é mostrada linha a linha, e você escolhe quais linhas alinhar. Cada uma que você aceita grava a única operação que faz a carteira concordar.

- Um símbolo que a carteira já tem se resolve sozinho; qualquer outro é perguntado, porque "BTC" em uma exchange é uma string e um ativo aqui é uma fonte de preço.
- **O custo base nunca é inventado.** A Interactive Brokers publica um e ele é usado. As exchanges de cripto publicam uma quantidade e nada mais, então essas linhas dizem isso e assumem o preço de hoje, o único preço que ninguém confunde com uma afirmação sobre o passado.
- **Pegue o preço da exchange.** Em uma linha sem custo base, um clique pergunta à venue por quanto o ativo negocia agora e preenche o preço. A linha então nomeia o mercado que respondeu (`BTCUSDT`, `XBT/USD`) e avisa quando esse mercado cota em algo diferente da moeda do próprio ativo: um preço da Binance é em USDT, não em dólares. Um ativo que a venue não cota é deixado em paz em vez de avaliado de outro lugar, e você digita o preço.

Alpaca, Binance (spot e futuros), Bitfinex, Bitget, Bybit, Bybit EU, Coinbase, Deribit, Gate.io, Kraken, KuCoin, MEXC, OKX, OANDA e TradeStation respondem a essa pergunta. A Interactive Brokers Flex não: um extrato não é um feed de cotações, a FOREX.com cota um mercado pelo id numérico e não pelo nome que uma linha da carteira carrega, e a NinjaTrader serve preços por um entitlement de dados de mercado à parte. A Interactive Brokers (Gateway), a KuCoin Futures, a Kraken Futures e as contas paper também não respondem. A Capital.com responde com o meio dos dois lados em que opera.

### Desenhe o seu book no gráfico

**Gráfico → Book do broker**. Sincronize uma conta e suas posições e ordens em andamento são desenhadas como níveis de preço no gráfico do instrumento correspondente, custo médio para uma posição, limit e stop para uma ordem. A correspondência é pelo ticker, ignorando pontuação. Uma posição sem custo médio não recebe linha e é contada como tal.

Com **Entry and exit markers** ativado (Configurações do gráfico → Trading), as execuções da conta no instrumento são desenhadas como marcadores no seu preço e na sua barra, dos últimos 30 dias no máximo e até onde o broker serve execuções.

Uma posição em derivativos mostra também os números de risco que a plataforma informa, nunca calculados:

- **OKX**: preço de liquidação, índice de margem, funding, alavancagem, modo de margem.
- **Binance USDⓈ-M Futures**: preço de liquidação; alavancagem e modo de margem das configurações do símbolo.
- **Bybit**: preço de liquidação, alavancagem.
- **Bitget**: preço de liquidação, alavancagem, modo de margem.
- **KuCoin Futures**: preço de liquidação, alavancagem, modo de margem.
- **Gate.io**: preço de liquidação, funding, modo de margem; alavancagem de uma posição isolada.
- **MEXC**: preço de liquidação, funding, alavancagem, modo de margem.
- **Bitfinex**: preço de liquidação, alavancagem.
- **Kraken Futures**: modo de margem.
- **Capital.com**: alavancagem.

Outros brokers: nenhum.

### Contar uma conta no seu patrimônio líquido

**MyWealth → Vincular uma carteira ou uma conta de corretora → Conta de corretora**. Uma conta concedida ao MyWealth vira um ativo avaliado pelo seu patrimônio tal como o broker o informa, lido no máximo uma vez por hora. Veja [MyWealth](/pt/modules/portfolio#wealth).

### Ler um ano fiscal

**Impostos → De um broker**. Puxa as execuções, dobra-as em posições fechadas e totaliza o que foi realizado dentro do ano fiscal, dividido entre as linhas de capital, derivativos e cripto do formulário. **Não grava nada**: você aplica os números ao formulário e salva o cenário você mesmo.

- **A janela não é o ano fiscal.** O que você vendeu em março foi comprado antes, e sem essa compra não há custo base: recue a data inicial o bastante para cobri-la. Uma disposição cuja compra está faltando é informada, nunca avaliada contra nada.
- Cada posição fechada é convertida à taxa **da sua própria data de saída**. Uma que não tem taxa é listada e deixada fora dos totais em vez de somada na moeda errada.

## Interactive Brokers: o Flex Web Service

O broker *Interactive Brokers (Flex)* é lido pelo **Flex**, o serviço de relatórios do Account Management: você salva uma query descrevendo o que quer em um extrato, e o app busca esse extrato por HTTPS com um token.

### Por que Flex e não TWS

O [connector de dados de mercado](/pt/config/connectors#interactive-brokers) e o broker *Interactive Brokers (Gateway)* falam o socket TWS com um Gateway que você mesmo roda. Esse socket é a ferramenta certa para o presente, e a errada para o histórico: ele responde posições abertas, ordens em andamento e as execuções dos **últimos 7 dias**, então *importar meus trades de março* não tem forma de socket nenhuma. O Flex serve um período, que é exatamente a pergunta que uma importação faz.

A diferença prática:

| | Flex Web Service | Socket TWS / IB Gateway |
|---|---|---|
| **O que você roda** | nada, é uma chamada HTTPS | Gateway ou TWS, conectado, na máquina |
| **Histórico** | o período da query, até um ano atrás | as execuções dos últimos 7 dias |
| **Credencial** | um token que lê relatórios | sua sessão ativa, capaz de operar |
| **Usado aqui para** | importação do journal, holdings da carteira, ano fiscal, posições no gráfico | preços, gráficos, barras ao vivo, posições, ordens em andamento, marcadores de execuções, ordens a partir do gráfico |

### Por que é a entrada segura

- **O token não consegue operar.** Ele é emitido para o Flex Web Service e esse serviço serve extratos. Não há endpoint de ordens por trás dele para esquecer de desativar, nem caixa de permissão para errar. Compare com a chave de API de uma exchange, onde somente leitura é uma caixa que você precisa lembrar de marcar.
- **Nada fica escutando.** Sem Gateway rodando, sem porta de API aberta, sem Trusted IP a declarar, nada esperando na sua máquina enquanto o app está ocioso.
- **Ele expira sozinho.** A IBKR dá um prazo de vida ao token e manda um lembrete por e-mail antes de ele vencer. Um token esquecido deixa de funcionar em vez de continuar válido para sempre.
- **A query é a cerca.** Um token só consegue retornar o que as queries que você salvou descrevem. Mantenha a query em trades e posições abertas e é só isso que o app poderá ver, seja o que for que ele peça.
- Como toda credencial aqui, o token é **somente escrita no app**: pode ser digitado ou conectado do [Cofre](/pt/config/settings#vault), e nunca é mostrado de novo.

### Como uma consulta realmente roda

1. O app chama `SendRequest` com seu token e o id da query. A IBKR responde com um código de referência e começa a **montar** o extrato.
2. Depois consulta `GetStatement` com esse código até o XML chegar, o que normalmente leva alguns segundos e pode demorar mais para uma query ampla. Um extrato ainda sendo gerado é a resposta esperada das primeiras tentativas, não um erro.
3. O extrato é interpretado em execuções (linhas `Trade` em nível de execução) e holdings (`Open Positions`), e o app filtra isso pelo período que você escolheu.

Se a IBKR ainda estiver gerando após um minuto, o app diz isso em vez de travar: reduza o intervalo de datas da query, ou tente de novo em instantes.

### Configure

1. **O token**: Account Management → Settings → **Flex Web Service**. Gere um, copie-o uma vez, anote a data de expiração.
2. **A query**: Account Management → Performance & Reports → **Flex Queries** → nova query de *Activity*. Inclua:
   - **Trades**, nível de detalhe **Execution**, para o journal e o formulário de imposto;
   - **Open Positions**, para o alinhamento da carteira e o overlay do gráfico.

   Salve e anote o **id da query**, o número mostrado ao lado do nome dela.
3. No OpenTraderWorld: adicione a conta, cole o token, preencha **Flex query id** e **Statement time zone**, depois **Testar conexão**. Ele informa o número da conta, o período que o extrato cobre e quantas linhas de trade ele traz, que é o jeito mais rápido de ver que a query está sem uma seção.

::: tip Duas configurações que decidem se a importação está certa
**O período é o da query, não o seu.** Uma query Flex carrega seu próprio intervalo de datas (*Last 365 Calendar Days*, *Year to Date*, uma janela personalizada) e o web service não aceita datas. As datas que você escolhe no app **filtram** o que o extrato retornou, então uma query configurada para *Last 30 days* nunca trará março por mais que você recue, e a IBKR não serve mais que um ano. Configure a query ampla, filtre no app.

**Um extrato Flex nunca nomeia seu fuso horário.** Ele carimba o fuso da própria query e não diz qual, então defina *Statement time zone* para esse fuso pelo nome (`America/New_York`, `Europe/Paris`) ou toda execução cai na hora errada, e trades intradiários caem no dia errado. Um fuso nomeado acompanha o horário de verão; *Statement time offset* (minutos fixos em relação ao UTC, `-300` Nova York no inverno) ainda é lido quando nenhum fuso está definido.
:::

### O que o Flex não faz

- **Sem ordens em andamento**, então numa conta Flex o overlay do gráfico desenha as posições pelo custo médio e nenhum nível de ordem. Uma conta *Interactive Brokers (Gateway)* desenha também as suas ordens.
- **Sem cotações.** Um extrato não é um feed de preços: o botão *pegar o preço da exchange* da carteira é oferecido pelos brokers de API, não aqui. O que a IBKR publica é um **custo base**, que é o número que importa para um ledger.
- **Um extrato por vez.** A IBKR o monta sob demanda e recusa uma segunda requisição enquanto uma está sendo gerada, então consultas em sequência na mesma query esperam uma pela outra.

## Concessões de módulos

| Módulo | O que ele lê |
|---|---|
| **Trading Journal** | as execuções do período, para a importação |
| **Portfolio Tracker** | o que a conta tem |
| **Charts** | posições, ordens em andamento e execuções, para o overlay do gráfico |
| **Trading Bots** | a conta para a qual um [bot](/pt/modules/robots) envia suas ordens, com o trading ativado |
| **MyWealth** | o patrimônio da conta, como ativo do patrimônio líquido |
| **Tax Calculator** | as execuções de um ano fiscal |

Marcar todos os módulos volta ao curinga *todos os módulos*, que também cobre os módulos adicionados em versões futuras.

## Limites

- **Um ticker nunca é adivinhado.** Um símbolo que o app não consegue resolver é um erro que nomeia a correção, não uma correspondência aproximada.
- O que um broker não publica fica vazio em vez de plausível: sem custo base inventado, sem taxa inventada, sem lado inventado.
- Excluir uma conta remove suas credenciais. O que ela já importou permanece.
- As contas de broker são desativadas no [modo demo](/pt/guide/demo).

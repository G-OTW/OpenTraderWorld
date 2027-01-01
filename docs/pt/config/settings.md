# Referência de configurações

Tudo o que está na entrada **Configurações** do seletor de módulos, nos grupos da barra de configurações.

## Geral {#general}

### Conta

Altere seu nome de usuário ou senha. Sua senha atual é exigida para salvar as alterações, e trocar a senha **encerra todas as suas sessões**.

Uma nova senha deve ter pelo menos 12 caracteres e é recusada se aparecer em listas públicas de vazamentos. Veja [Regras de senha](/pt/config/security#password).

**Sair** encerra a sessão deste navegador.

### Padrões

- **Idioma**: aplica-se a todo o app imediatamente (en, fr, de, es, it, pt, zh).
- **Moeda padrão** e **fuso horário**: os valores iniciais que os módulos usam para novos itens e para exibição.
- **Bolsa na barra superior**: mostra o código dessa bolsa na barra superior e se ela está negociando agora. *Nenhuma* não mostra nada.
- **Mostrar o botão flutuante do agente**: o botão do [Agent](/pt/modules/agent#o-assistente-flutuante) no canto de cada página.

### Módulos

Instale e desconecte módulos. Tudo vem com o app: instalar apenas torna um módulo disponível no seletor e no dashboard; nada é baixado. Desconectar o oculta e o torna inacessível; marque *excluir também os dados* para apagar também seus dados armazenados (permanente).

## Segurança e acesso {#security-access}

### Segurança

Autenticação em dois fatores, o bloqueio de trading, o social login, os navegadores atualmente conectados à sua conta e por quanto tempo uma única requisição pode rodar. Detalhado em [Segurança da conta](/pt/config/security).

### Rede

Quem pode acessar o app: localhost, LAN, LAN + HTTPS ou público. Detalhado em [Rede e acesso remoto](/pt/config/network).

### Cofre {#vault}

Um só lugar para as chaves de API e segredos que o app usa em seu nome, em vez de colar a mesma chave em cada módulo que precisa dela.

Um **cofre** representa um serviço externo (por exemplo *Binance*) e guarda **chaves** nomeadas: `apikey`, `secretkey` e assim por diante. Crie quantos cofres e chaves precisar; os módulos então **conectam uma chave por referência** por meio de um seletor compartilhado, onde quer que um segredo seja pedido (connectors de provedores, credenciais de feeds…).

- **Valores somente para escrita.** Um segredo é selado ao salvar e nunca mais pode ser visto, apenas substituído ou excluído. Os *nomes* das chaves continuam visíveis. Tudo é criptografado em repouso com a chave mestra do app.
- **Desconecte antes de excluir.** Excluir um cofre ou uma chave que ainda está conectada a um módulo é bloqueado; remova antes a referência lá. Cada cofre mostra quantas conexões o usam.
- **O acompanhamento de requisições** é opcional e **por cofre, não por chave**: todas as chaves de um cofre contam para o mesmo contador. O limite é apenas informativo (observar e exibir); nada nunca é limitado. Ele alimenta a mesma visão da [Taxa da API](#api-rate).

Os segredos de feeds de notícias também aceitam placeholders inline <code v-pre>{{vault.item}}</code>, resolvidos pelo agendador no momento da consulta. Veja [Notícias](/pt/modules/news-research#news).

## Conexões {#connections}

### Data connectors

A lista compartilhada de contas de provedores de dados de mercado usadas por Historical Data, Charts, Watchlists, Trading Journal, Portfolio Tracker, Quant Tools, Fundamentals, Scanner, Opções e Trading Bots: credenciais, limites de requisições e quais módulos podem usar cada um. Detalhado em [Data connectors](/pt/config/connectors). A mesma tela abre a partir do botão de connectors dentro de cada módulo de dados, e a antiga página **/connectors** agora leva até aqui.

### Brokers {#brokers}

A lista compartilhada de **contas de brokers** usadas pelo Trading Journal, Portfolio Tracker, Charts, Trading Bots, MyWealth e pela Tax Calculator: credenciais, configurações por broker e quais módulos podem usar cada uma. Detalhado em [Contas de brokers](/pt/config/brokers). Uma conta só lê até você ligar a concessão **trading** dela; o gráfico pode então enviar, alterar e cancelar ordens e fechar posições nela. O trading ao vivo, os limites de risco e as [contas de paper trading](/pt/config/paper-trading) também são configurados aqui. Veja [Operar a partir do gráfico](/pt/config/trading).

### Sessões de mercado {#sessions}

Janelas de negociação nomeadas (início, fim, dias) no fuso horário do próprio mercado, para que sigam o horário de verão. Um alerta de gráfico pode disparar uma vez por sessão.

### Bolsas {#exchanges}

O horário regular de cada bolsa no seu próprio fuso horário, pausas de almoço, feriados e meios pregões, e se ela está aberta agora. O calendário é atualizado a partir do projeto uma vez por semana; **Verificar agora** o busca na hora.

### Notificações {#notifications}

A lista compartilhada de **canais de notificação**: para onde o app tem permissão de enviar, criados uma vez e reutilizados por todo módulo que notifica.

Um canal é um destino que **você possui**. Cada um guarda um segredo, digitado aqui ou conectado do [Cofre](#vault), selado ao salvar e nunca mais exibido.

| Canal | O que você traz | Segredo | Outros campos |
|---|---|---|---|
| **Email** | seu próprio servidor SMTP | senha | host, porta (587 STARTTLS, 465 TLS), de, para, usuário |
| **Telegram** | um bot do BotFather | token do bot | chat id |
| **Slack** | um Incoming Webhook | a URL do webhook | nenhum |
| **Discord** | um Webhook de canal | a URL do webhook | nenhum |

Os quatro são gratuitos para o host: você traz a conta, o app não traz nada para você se cadastrar. Alguns campos **não secretos** também aceitam um item do cofre, o **chat id** do Telegram por exemplo, para que um canal possa ser configurado sem esse id ficar em texto claro na configuração.

Os módulos que podem receber a concessão de um canal:

| Módulo | O que ele envia |
|---|---|
| **RemindMe** | um lembrete que disparou |
| **Watchlists** | um alerta de preço, o resumo diário dos maiores movimentos |
| **Mailbox** | uma conta de e-mail que precisa de atenção |
| **Webhooks** | um payload de entrada redirecionado para um módulo |
| **Historical Data** | uma parada longa, o fim de um lote de downloads, um feed ao vivo fora do ar por dois minutos e de volta |
| **Charts** | um alerta de gráfico que disparou, uma conta suspensa no seu limite de perda, uma posição que divergiu ou uma ordem que ficou sem resolução no broker |
| **Journal** | o enriquecimento com dados de mercado de um novo trade, uma sincronização com o broker que trouxe trades, uma sincronização que falhou, uma importação do broker em segundo plano que terminou |
| **Trading Bots** | uma execução ou uma ação de proteção de um bot, ou seu resumo agrupado |
| **Portfolio Tracker** | alertas de desvio, de concentração e de trades planejados, o resumo, uma sincronização com o broker que gravou ou reteve operações, uma sincronização que falhou, uma importação do broker em segundo plano que terminou |
| **Fundamentals** | um novo período para uma série, novos filings de uma empresa |
| **Scanner** | os acertos de um alerta (um resumo por execução, ou um por acerto), um alerta que não consegue rodar |
| **Subscriptions** | uma renovação ou um teste gratuito terminando, uma categoria acima do seu orçamento mensal |
| **MyWealth** | a lista semanal de avaliações a atualizar |
| **Tax Calculator** | uma busca do broker em segundo plano para um ano fiscal que terminou ou falhou |
| **Automator** | o que um bloco `notify` enviar |
| **Segurança (inícios de sessão, tokens, exposição)** | não é um módulo: um login a partir de um novo endereço, senhas ou códigos errados, tokens e gateways de agents, controle externo, exposição de rede, métodos de login, o bloqueio de trading, um backup feito com credenciais. Veja [Segurança da conta](/pt/config/security#sessions) |

- **Concessões, por módulo.** Cada canal nomeia os módulos autorizados a enviar para ele, ou *todos*. A verificação roda no servidor: um módulo que nunca recebeu a concessão de um canal não consegue alcançá-lo, e o segredo daquele canal nem sequer é descriptografado para ele.
- **Um interruptor por canal.** Desativar um canal o silencia em todo lugar sem excluí-lo nem às suas credenciais.
- **Envio de teste** antes de confiar em um.

**Som de alerta.** Escolha um de sete sons curtos (ou *Nenhum*, o padrão) e pressione *Ouvir* para escutá-lo. Ele toca no app aberto quando um alerta de gráfico, de watchlist ou de scanner dispara; alertas que disparam juntos tocam uma vez. O navegador mantém o som bloqueado até o seu primeiro clique ou tecla na aba. A escolha é salva na sua conta, então vai com você para outro navegador.

**Som dos lembretes** funciona do mesmo jeito, para um lembrete do RemindMe que dispara com o app aberto.

A mesma tela abre de dentro de cada módulo que notifica, então um canal pode ser adicionado na hora sem sair da página onde você está. Ela está deliberadamente ausente do catálogo do [MCP](#mcp): nenhum agent pode criar um canal ou ampliar uma concessão.

### MCP {#mcp}

Deixe AI agents usarem o app por um gateway controlado. Detalhado em [AI agents (MCP)](/pt/config/ai-agents).

### Controle externo {#external-control}

Controle o app a partir de um canal de chat (Telegram, Slack, Discord). Detalhado em [Controle externo (chat)](/pt/config/external-control).

## Voz {#voice}

Comandos push-to-talk e ditado. Detalhado em [Controle por voz](/pt/config/voice). O microfone só funciona por HTTPS ou em localhost.

### Voz e atalho

O motor de fala e os dois atalhos.

### Comandos de voz

Seus comandos de voz.

## Dados {#data}

### Gerenciar dados

Uso de armazenamento por módulo (tabelas, linhas, tamanho) com o total do banco, e uma ação **Apagar** para excluir permanentemente os dados de um módulo (digite o nome dele para confirmar). Apagar não pode ser desfeito.

Os módulos que guardam registros datados (e-mails, notícias, eventos de calendário, notificações, eventos de webhook, histórico de execuções, conversas do agent, eventos de bots, acertos do scanner, tarefas de download, documentos de fundamentals) também têm **Limpar**: exclui apenas o que for mais antigo que uma idade escolhida em dias, semanas, meses ou anos. A caixa de diálogo diz o que cada um mantém (e-mails com estrela, lembretes, workflows, candles…). Limpar também não pode ser desfeito.

### Cache dos gráficos {#chart-cache}

As barras que um gráfico carregou ficam neste navegador, então voltar a um símbolo ou recarregar a página redesenha na hora e só busca as barras mais novas. Duas configurações, guardadas por navegador como o próprio cache:

- **Manter as barras carregadas**: até a aba fechar, 1 hora, 6 horas, 1 dia (o padrão), 3 dias ou 7 dias, contados a partir da última vez que um gráfico gravou a série.
- **Limpar ao terminar sessão** (ligado por padrão): sair da conta esvazia o cache neste navegador.

### Versões {#versioning}

Dois interruptores: **Arquivos do editor** e **Estratégias**, cada um com o número de versões armazenadas e seu tamanho. Ligar um avisa que cada versão é uma cópia completa e que o banco cresce a cada uma (imagens e vídeos nunca são duplicados). Desligar um pergunta se você quer manter as versões (ocultas até você ligá-lo de novo) ou excluí-las todas. Com uma área ligada, o versionamento é ativado por arquivo ou por estratégia no menu de histórico dela: veja [Editor](/pt/modules/productivity#editor) e [Backtest](/pt/modules/market-data#strategies-and-custom-indicators).

### Backup e restauração

Duas abas, cada uma com um lado de **Backup** e um de **Restauração**:

- **Completo**: comandos `pg_dump` e `psql` prontos para copiar para a sua implantação, incluindo variantes criptografadas, mais o status do backup automático nas instâncias que têm um.
- **Parcial**: escolha os módulos que quiser, baixe-os em um zip e carregue esse zip de volta aqui ou em outra instância. Os dois lados são contados antes: o que você está levando, por módulo e por tabela, e o que um arquivo que você carrega contém em comparação com o que já existe aqui.

Veja [Backup e restauração](/pt/guide/backup-restore).

## Sistema {#system}

### Atualizar app

Mostra a versão atual, consulta o GitHub por uma mais nova e lista os comandos de atualização a executar no host. Veja [Atualização](/pt/guide/updating).

### Registros

O armazenamento de logs do próprio app, com busca por mensagem/alvo. O **nível de captura** define a severidade mínima gravada no armazenamento (vale imediatamente). Níveis mais baixos capturam mais detalhe e usam mais espaço. Você pode limpar os logs armazenados aqui.

### Taxa da API {#api-rate}

Um dashboard de chamadas de saída para provedores externos de dados (dados de mercado, câmbio, cotações, feeds), contadas por dia UTC: contagem de requisições por provedor, erros, respostas de limite de taxa, limites publicados quando conhecidos e uma lista dos acertos recentes de limite de taxa. Ele existe para você ver o quão perto está dos limites do plano gratuito de um provedor.

**Esta página nunca limita nada**: ela apenas observa. O [limite de requisições do próprio connector](/pt/config/connectors#limites-de-requisicoes) é o único limite que o app respeita, e só em alguns lugares: as buscas sob demanda do gráfico param nele, os downloads do Historical Data ficam estacionados até a sua janela virar, os feeds ao vivo por polling pausam e as atualizações do Fundamentals esperam. Em todos os outros lugares um limite informa e avisa, e quem diz não continua sendo o provedor.

### Créditos

As fontes de dados e os projetos upstream que cada módulo pode usar, incluindo provedores que você não configurou.

### Sobre

Versão, links do projeto e botões de compartilhamento.

## Jurídico e riscos {#legal-risk}

Três páginas de leitura.

### Termos e responsabilidade

Os termos de uso.

### Licença

A licença FSL-1.1-MIT em linguagem simples; o arquivo `LICENSE` é o texto que vale.

### Riscos de trading e de dados

Riscos de trading, de terceiros e cibernéticos.

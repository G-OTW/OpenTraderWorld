# Notas e organização

Os módulos do dia a dia: documentos, tarefas, metas, calendário, lembretes, mais alguns feitos para a disciplina de um trader.

## Editor {#editor}

Um editor de documentos rico no estilo Notion. Os documentos vivem em uma árvore de pastas; digite `/` para o menu de blocos.

- **Blocos**: títulos, listas, listas de tarefas, citações, blocos de código, divisores, links, imagens (enviadas ou por URL), vídeos (link do YouTube ou Vimeo), cor do texto, destaque, tamanho da fonte, largura normal ou total. Salva automaticamente.
- **Bancos de dados**: um tipo de documento com colunas tipadas (texto, seleção, URL…), visualizável como **tabela**, **kanban** (agrupado por uma coluna de seleção) ou **galeria** (com uma coluna de imagem de capa). Arraste para reordenar linhas e colunas.
- **Enviar para publicação**: envie um documento à fila de revisão do [Community Docs](/pt/modules/news-research#community-docs), com a formatação preservada, idioma, categorias e crédito de autor opcional.
- **Versões** (opcional): ligue o versionamento em [Configurações → Versões](/pt/config/settings#versioning), depois por página ou banco de dados no seu menu de histórico. **Salvar versão** armazena um snapshot com sua data e uma nota opcional; abra uma para vê-la somente leitura, restaure-a (o estado restaurado é salvo como uma nova versão, anotada com a data da versão restaurada) ou exclua-a. O histórico abre em uma janela com busca em notas e datas; a versão que corresponde ao arquivo atual é marcada. As notas são limitadas a 500 caracteres. Imagens e vídeos não são copiados: uma versão aponta para os mesmos uploads. Desligar o versionamento de um arquivo pergunta se você quer manter ou excluir suas versões. Excluir um arquivo exclui suas versões também, após uma confirmação. Agents com acesso de escrita ao Editor podem salvar, restaurar e excluir versões por [MCP](/pt/config/ai-agents).

## ToDo {#todos}

Uma lista de tarefas que não atrapalha: tarefas com prazo, hora, categoria e notas. Filtre por pendentes/concluídas/atrasadas ou por categoria, ordene por prazo; as sinalizações de atrasada/hoje/em breve fazem a cobrança. A **Linha do tempo** conta as tarefas com data por ano, mês ou dia: clique num intervalo para ampliar e filtrar a lista por ele, **Reduzir zoom** para voltar. Um widget do dashboard mostra o que está aberto.

## Goals {#goals}

Metas com **métricas mensuráveis**. Dê a cada meta um prazo, uma categoria, uma cor e uma ou mais métricas com valor atual, alvo e pontos. Incremente-as conforme avança, ou marque uma métrica como atingida, e a conclusão da meta segue os pontos. Filtre abertas/atingidas/atrasadas ou por categoria; arraste para ordenar, ou ordene por prazo. **Estatísticas** traz gráficos das suas metas por estado, por prazo, por tempo restante e por métricas atingidas, com o progresso médio e as metas que vencem em uma semana.

## Calendar {#calendar}

Um calendário pessoal (ano/mês/semana/dia) para eventos com categoria, cor, local e notas. O truque dele são as **sobreposições**: ele também pode exibir seus **Reminders**, **ToDos com prazo** e **prazos de Goals**, cada um alternável: um só lugar para ver a semana. Criar um evento também pode criar um lembrete sincronizado na hora de início. Salvar o evento depois repassa só o que mudou no evento, então o que você mudou no lembrete no RemindMe permanece.

## RemindMe {#remindme}

Lembretes, únicos ou recorrentes (com data de início, data de fim ou contagem máxima), que disparam como **notificações no app** com uma caixa de notificações. Lembretes, [rotinas](#routines) e [agendamentos do Automator](/pt/modules/automator#agendamentos) definem a recorrência com o mesmo seletor.

- **Lembretes vinculados**: anexe um lembrete a uma meta ou a um ToDo e ele leva de volta até ele. A maioria dos outros módulos tem um botão *Adicionar lembrete* que cria um lembrete sem sair da página (uma linha de assinatura preenche a próxima data de cobrança), sem link de volta. Esse botão e o widget Reminder do dashboard oferecem os mesmos campos do RemindMe.
- **Canais**: entregue também por **email, Telegram, Slack ou Discord**, escolhidos entre os [canais de notificação](/pt/config/settings#notifications) compartilhados. Um lembrete lista os canais concedidos ao RemindMe; as credenciais e as concessões vivem nas Configurações, uma vez para o app inteiro.

## Webhooks {#webhooks}

Dê a qualquer serviço externo uma URL privada para **enviar alertas por POST ao OpenTraderWorld**: plataformas de gráficos e alertas, notificações de broker, monitores de uptime, scripts, qualquer coisa que dispare uma requisição HTTP. O payload é recebido e roteado para um módulo.

- **URL privada, sem cabeçalhos**: cada endpoint carrega um **token de 256 bits no caminho da URL** (`/api/hooks/<token>`), porque muitos remetentes de alertas não conseguem definir um cabeçalho `Authorization`. Os tokens são armazenados com **hash** e mostrados **uma vez** na criação; buscas falhas são limitadas.
- **Payloads liberais**: envie texto simples ou JSON; o parser aceita nomes de campo soltos, então a maioria dos remetentes funciona sem formatação especial.
- **Roteamento**: cada endpoint redireciona seu payload para um módulo de destino. Três destinos: o **[RemindMe](#remindme)**, onde um payload recebido vira uma notificação no app enviada também aos seus canais ativados (email/Telegram/Slack/Discord); o **[Automator](/pt/modules/automator)**, onde ele inicia uma execução do workflow ao qual o endpoint está vinculado (sem nenhum workflow ainda, dê um nome a um no formulário: ele é criado vazio e selecionado, e você o monta no Automator depois); e o **Historical data**, onde o seu próprio script envia barras ou ticks para uma [fonte push personalizada](/pt/modules/market-data#custom-push).
- **Log de entregas**: as entregas mais recentes por endpoint são mantidas para você confirmar que um remetente está chegando e ver o que ele enviou.

Gerencie os endpoints em **/webhooks**.

::: warning O remetente precisa conseguir alcançar você
Um webhook só é útil se o serviço remetente consegue abrir uma conexão com o seu host. No modo de rede `local` (e LAN simples) nada de fora consegue, e a página avisa quando o modo atual não é acessível pela internet. Mude o modo em [Configurações → Rede](/pt/config/network), ou aponte um túnel (por exemplo Cloudflare Tunnel) para o host e mantenha o app privado no resto.
:::

## Trading Routines {#routines}

**Checklists de sessão** recorrentes: preparação pré-mercado, disciplina durante a sessão, revisão pós-mercado. Cada um vence no calendário que você define: a cada N dias, certos dias da semana a cada N semanas, dias específicos do mês, o n-ésimo dia da semana do mês, ou uma data única. Marque itens por dia e navegue por dias passados. **Marcar dia feito** quando você agiu seguindo a rotina; o calendário de **Consistência** permite marcar qualquer dia à mão, em verde (agiu, rotina seguida) ou em âmbar (agiu, rotina pulada), e o quadro conta os dias feitos na semana, no mês ou no ano. Checklists iniciais estão incluídos.

## Time Tracker {#time}

Projetos com **cronômetros** de iniciar/parar (ou intervalos adicionados manualmente), **orçamentos de tempo** opcionais com avisos de estouro, datas de fim planejadas e um **valor por hora** para dar valor ao tempo. A aba **Resumo** plota as horas registradas por dia/semana/mês, filtrável por projeto e categoria. Se um cronômetro ficou rodando enquanto o app estava fechado, ele pergunta se você quer manter ou reverter esse tempo. **Fixar na barra superior** coloca o cronômetro de um projeto na barra superior, para iniciá-lo ou pausá-lo de qualquer página.

## Mindset {#mindset}

Um **check-in** diário para a psicologia do trader. Responda a alguns prompts antes ou depois da sessão: escalas (foco, disciplina), escolhas (calmo / ansioso / FOMO), texto livre. Os prompts são **totalmente personalizáveis**; um conjunto inicial está incluído.

- **Painel**: cada dia recebe uma pontuação mental de 0 a 100, comparada com o período anterior. Mostra os dias extremos, as respostas invulgares, um mapa de calor de perguntas por dia e o progresso por pergunta. As palavras que se repetem nas suas respostas livres e notas do dia formam uma nuvem de palavras. A nuvem deixa de fora as palavras de trading e conta as formas de uma palavra (plurais incluídos) como uma só; **Palavras ignoradas** edita essa lista, e **Restaurar padrão** repõe a lista de fábrica.
- **Pontuação**: em Modelos, cada pergunta de escala ou de escolha indica se mais alto ou mais baixo é melhor. Etiquetas e texto livre nunca são pontuados.
- **Mentalidade vs trading**: escolha um diário para comparar a sua pontuação, etiquetas e palavras com o P&L diário dele. Um dia só com operações abertas não conta como ganho nem como perda.
- **Histórico**: uma linha por dia, abra um dia para reler as respostas.
- **Dia no diário**, no check-in do dia, abre o relatório desse dia no [Trading Journal](/pt/modules/journal#day-report), que leva de volta para cá.

## Prompt Store {#prompt-store}

Uma biblioteca para os **prompts de IA** que você reutiliza: resumos de mercado, perguntas de journaling, modelos de pesquisa. Os prompts aparecem como uma grade de vinhetas (nome, tags, último salvamento) com busca em nome, tags e corpo.

- **Tags**: adicione tags livres no editor; filtre a grade com a barra de tags.
- **Avaliar e filtrar**: dê a um prompt um polegar para cima ou para baixo e filtre rapidamente por qualquer um.
- **Histórico de versões**: cada salvamento é mantido; abra o **Histórico** de um prompt para visualizar qualquer revisão anterior e **voltar** a ela (a restauração é salva como uma nova versão, então nada se perde).
- **Duplicar**: bifurque um prompt para criar uma variante.

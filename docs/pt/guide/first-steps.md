# Primeiros passos

Você [instalou](/pt/guide/install) o OpenTraderWorld e tem suas credenciais de administrador. Veja como deixá-lo do seu jeito.

## Entrar

Abra o app e faça login em `/login`. Se sua senha foi **gerada pelo instalador**, você será solicitado a **escolher uma nova no primeiro login**, já que a senha gerada só funciona uma vez.

Você pode alterar seu nome de usuário ou senha a qualquer momento em **Configurações → Conta**. Alterar a senha encerra todas as suas sessões. Perdeu o acesso? Não há e-mail de redefinição: recupere pelo shell do host, veja [Esqueci minha senha](/pt/guide/troubleshooting#forgot-password).

Em seguida, em **Configurações → Segurança**: ative a **autenticação em dois fatores** e verifique quais navegadores estão conectados. Faça isso antes de deixar qualquer coisa além desta máquina alcançar o app. Veja [Segurança da conta](/pt/config/security).

## Defina seus padrões

Vá em **Configurações → Padrões** e escolha:

- **Idioma**: aplica-se a todo o app imediatamente (inglês, francês, alemão, espanhol, italiano, português, chinês).
- **Moeda padrão** e **fuso horário**: usados como valores iniciais em todos os módulos.
- **Bolsa na barra superior**: mostra o código e se está negociando agora.
- **Mostrar o botão flutuante do agente**: ligado ou não.

O idioma se aplica sozinho; as outras escolhas valem quando você clica em **Salvar**.

## Instale seus módulos

Abra **Configurações → Módulos**. Todo módulo já vem com o app; instalar um apenas o torna disponível no seletor de módulos e no dashboard, e nada é baixado. A única exceção vem depois: o **FinanceDatabase** oferece, no primeiro uso, baixar o seu catálogo (cerca de 15 MB).

- **Instale** os módulos que você quer. Comece pequeno, você pode adicionar mais a qualquer momento.
- Alguns módulos dependem de outros: **Charts**, **Backtest**, **Scanner** e **Quant Tools** precisam todos de **Historical Data** (eles trabalham sobre seus conjuntos de dados baixados), **Trading Bots** precisa de **Backtest** (um bot roda para a frente uma estratégia do Backtest), e **Webhooks** precisa de **RemindMe** (seus alertas chegam como notificações do RemindMe).
- **Desconectar** oculta um módulo e o torna inacessível; seus dados são mantidos, a menos que você também marque *excluir dados*. Você pode reinstalar a qualquer momento. Abrir a página de um módulo desconectado leva você de volta ao dashboard, com uma nota que nomeia o módulo e um link para instalá-lo de novo.

Não sabe por onde começar? Veja a [visão geral dos módulos](/pt/modules/) para saber o que cada um faz.

## Navegue pelo app

- **Seletor de módulos** (canto superior esquerdo): alterna entre os módulos instalados. Cada módulo tem toda a sua área de trabalho: barra lateral, páginas e conteúdo próprios.
- **Dashboard** (início): um quadro de blocos e widgets dos seus módulos, com quantas páginas você quiser. Numa instalação nova, o cartão **Primeiros passos** guia você para conectar dados, conectar um broker e organizar o dashboard. Veja [Dashboard e navegação](/pt/modules/dashboard).
- **Busca** (barra superior, <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd>, ou <kbd>/</kbd>): encontra módulos e seções de configurações; o botão de camadas a amplia para o seu próprio conteúdo.
- **Sino** (barra superior): um menu suspenso com as últimas notificações, onde chegam lembretes e alertas de webhook. Uma notificação e **Ver tudo** abrem numa nova aba.
- **Configurações**: conta, padrões, rede, módulos, gerenciar dados, backup e restauração, atualizar app, registros, conectores de dados, cofre e mais. Veja a [referência de configurações](/pt/config/settings).

## Próximos passos recomendados

1. **Crie o hábito de fazer backup cedo**: veja [Backup e restauração](/pt/guide/backup-restore).
2. Se outros dispositivos devem acessar o app, leia [Rede e acesso remoto](/pt/config/network) antes de mudar qualquer coisa, e ative primeiro a [autenticação em dois fatores](/pt/config/security#totp).
3. Vai usar provedores externos de dados de mercado? Crie um **[data connector](/pt/config/connectors)** por conta em **Configurações → Data connectors** conforme precisar. O app funciona bem sem nenhum, e vários provedores dispensam chave.

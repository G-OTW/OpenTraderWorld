# Primeros pasos

Has [instalado](/es/guide/install) OpenTraderWorld y tienes tus credenciales de administrador. Así lo haces tuyo.

## Iniciar sesión

Abre la app e inicia sesión en `/login`. Si tu contraseña fue **generada por el instalador**, se te pide **elegir una nueva en el primer sign-in**, ya que la contraseña generada solo sirve una vez.

Puedes cambiar tu usuario o contraseña en cualquier momento en **Ajustes → Cuenta**. Cambiar la contraseña cierra todas tus sesiones. ¿Bloqueado? No hay correo de restablecimiento: se recupera desde la shell del host, consulta [Olvidé mi contraseña](/es/guide/troubleshooting#forgot-password).

Después, en **Ajustes → Seguridad**: activa la **autenticación en dos factores** y revisa qué navegadores tienen la sesión iniciada. Hazlo antes de dejar que algo ajeno a esta máquina alcance la app. Consulta [Seguridad de la cuenta](/es/config/security).

## Define tus valores predeterminados

Ve a **Ajustes → Valores predeterminados** y elige:

- **Idioma**: se aplica a toda la app de inmediato (inglés, francés, alemán, español, italiano, portugués, chino).
- **Divisa predeterminada** y **zona horaria**: se usan como valores iniciales en todos los módulos.
- **Bolsa en la barra superior**: muestra su código y si está cotizando ahora.
- **Mostrar el botón flotante del agente**: activado o no.

El idioma se aplica por sí solo; las demás opciones surten efecto al pulsar **Guardar**.

## Instala tus módulos

Abre **Ajustes → Módulos**. Todos los módulos vienen con la app; instalar uno solo lo hace disponible en el selector de módulos y en el dashboard, y no se descarga nada. La única excepción llega más tarde: **FinanceDatabase** ofrece, en su primer uso, descargar su catálogo (unos 15 MB).

- **Instala** los módulos que quieras. Empieza con pocos, puedes añadir más en cualquier momento.
- Algunos módulos dependen de otros: **Gráficos**, **Backtest**, **Scanner** y **Herramientas Cuant** necesitan **Datos históricos** (trabajan sobre sus datasets descargados), **Bots de trading** necesita **Backtest** (un bot ejecuta hacia delante una estrategia de Backtest), y **Webhooks** necesita **RemindMe** (sus alertas llegan como notificaciones de RemindMe).
- **Desvincular** oculta un módulo y lo hace inaccesible; sus datos se conservan salvo que marques también *eliminar datos*. Puedes reinstalarlo en cualquier momento. Abrir la página de un módulo desvinculado te devuelve al dashboard con una nota que nombra el módulo y un enlace para volver a instalarlo.

¿No sabes por dónde empezar? Consulta el [resumen de módulos](/es/modules/) para ver qué hace cada uno.

## Muévete por la app

- **Selector de módulos** (arriba a la izquierda): salta entre los módulos instalados. Cada módulo tiene todo su área de trabajo: su propia barra lateral, páginas y contenido.
- **Dashboard** (inicio): un tablero de mosaicos y widgets de tus módulos, con tantas páginas como quieras. En una instalación nueva, su tarjeta **Primeros pasos** te guía para conectar datos, conectar un broker y organizar el dashboard. Consulta [Dashboard y navegación](/es/modules/dashboard).
- **Búsqueda** (barra superior, <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd>, o <kbd>/</kbd>): encuentra módulos y secciones de ajustes; el interruptor de capas la amplía a tu propio contenido.
- **Campana** (barra superior): un desplegable con las últimas notificaciones, donde llegan los recordatorios y las alertas de webhooks. Una notificación y **Ver todo** se abren en una pestaña nueva.
- **Ajustes**: cuenta, valores predeterminados, red, módulos, gestionar datos, copia y restauración, actualizar app, registros, conectores de datos, bóveda y más. Consulta la [referencia de ajustes](/es/config/settings).

## Próximos pasos recomendados

1. **Adquiere pronto el hábito de las copias de seguridad**: consulta [Copia y restauración](/es/guide/backup-restore).
2. Si otros dispositivos deben acceder a la app, lee [Red y acceso remoto](/es/config/network) antes de cambiar nada, y activa primero la [autenticación en dos factores](/es/config/security#totp).
3. ¿Usas proveedores externos de datos de mercado? Crea un **[connector de datos](/es/config/connectors)** por cuenta en **Ajustes → Connectors de datos** según los necesites. La app funciona bien sin ninguno, y varios proveedores no requieren clave.

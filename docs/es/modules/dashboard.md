# Dashboard y navegación

La pantalla de inicio de la app, más las dos cosas que están por encima de cada módulo: el cuadro de búsqueda y la bandeja de notificaciones.

La barra superior también tiene el acceso directo al Agente, el micrófono del [control por voz](/es/config/voice), los temporizadores fijados desde el [Control de Tiempo](/es/modules/productivity#time), y un reloj con el estado de tu bolsa de referencia y la hora local.

## Primeros pasos {#get-started}

En una instalación nueva, una tarjeta **Primeros pasos** te guía en tres pasos: **Conectar un conector de datos**, **Conectar un bróker** (una cuenta paper cuenta) y **Personalizar tu panel**. Cada paso se marca solo una vez que está hecho de verdad. Si el diseño que viene de serie te sirve, **Hecho** cierra el último paso sin editar nada. Cuando todos los pasos están hechos, la tarjeta se retira para siempre; **Ocultar esta guía** la descarta antes.

## Páginas del dashboard

El dashboard trae seis páginas predefinidas, una por forma de trabajar: **Investor** (posiciones a largo plazo), **Trader** (ejecución y sesión de mercado), **Quant** (investigación, backtesting y trabajo algorítmico), **Portfolio** (posiciones), **Utilities** (automatización, notas y herramientas) y **Scanner** (colmenas, señales y aciertos). Cada una empieza con un conjunto de widgets listo. Se crean una vez y después son páginas normales: reorganízalas como quieras. Solo se pueden eliminar tus propias páginas.

También creas **tus propias páginas** con **Custom +** en la sección **Espacio de trabajo** de la barra lateral, que lista tus dashboards. Cada una tiene un nombre, una descripción opcional y una breve **etiqueta** que se muestra en la barra de favoritos. La **barra de favoritos** de arriba contiene de una a cinco páginas, que se añaden o quitan con la estrella de al lado; su primera entrada es la página en la que se abre el dashboard. Cuando la barra está llena, una nueva estrella pregunta qué favorito reemplazar.

Úsalas como se divide una jornada de trading: una página *Mañana* con el feed de noticias, el calendario económico y la lista de verificación de la rutina; una página *Posiciones* con el portfolio y la watchlist; una página *Admin* con tareas y temporizadores.

## Editar un diseño

**Personalizar** abre el modo **Editar diseño**. Una página es una cuadrícula libre de 12 columnas: los mosaicos fluyen de izquierda a derecha y pasan a la línea siguiente, y no se guardan filas. En el modo de edición puedes:

- añadir **mosaicos de módulo** (un enlace a un módulo, y el mismo módulo puede aparecer en cualquier número de páginas) o **widgets** con el mosaico **Añadir**; **Añadir widget** en la cabecera también funciona fuera del modo de edición;
- arrastrar un mosaico a cualquier sitio: los mosaicos siguientes se desplazan y la cuadrícula se reordena; **redimensionar** cualquier mosaico por número de columnas;
- definir la altura de una fila (**Compacto**, **Estándar**, **Grande** o **Alto**) y abrir la **configuración** de un widget (el engranaje del mosaico), donde la altura **Título** convierte el widget en una franja de encabezado a todo el ancho, para un título de sección con Texto libre, y **Tema** mantiene la tarjeta en **Claro** u **Oscuro** sea cual sea el tema de la app (**Predeterminado (app)** lo sigue; cambiar de **Widget type** lo conserva);
- insertar un **Espaciador**: un hueco a todo el ancho con altura ajustable.

Los mosaicos son enlaces, no copias: quitar uno de una página nunca toca el módulo ni sus datos.

## Widgets

Un widget es una vista previa viva e interactiva de un módulo: lee y escribe a través de la propia API de ese módulo, así que lo que haces en el widget es real. Los widgets cuyo módulo no está instalado simplemente no se ofrecen.

La mayoría de los widgets vienen en varias **variantes**, cada una una vista distinta de los mismos datos: Patrimonio neto, por ejemplo, ofrece el valor actual, su variación, una tendencia, activos frente a pasivos, un desglose por categoría, activos por revisar y los mayores activos. **Añadir widget** muestra cada variante como una tarjeta propia, y **Widget type** en la configuración del widget la cambia después. La tabla indica lo que cubre cada widget en el conjunto de sus variantes.

| Widget | Qué hace |
|---|---|
| **Texto libre** | Una nota o encabezado que escribes tú, markdown ligero. |
| **Notes** | Los documentos del Editor editados recientemente, cuántos tienes y un creador de notas en una línea. |
| **Feed de noticias** | Últimos elementos de un feed elegido, como lista o cuadrícula. |
| **Buzón** | Los últimos mensajes sin leer, el número de no leídos, el estado de sincronización de las cuentas y los mensajes por remitente. |
| **Control de Tiempo** | Inicia/detén un temporizador de proyecto sin salir de la página, además del tiempo registrado, el valor del tiempo, el uso del presupuesto, los proyectos cerca de su fecha límite, los proyectos principales y las entradas recientes. |
| **Operación rápida** | Elige una categoría + plantilla y abre el formulario de nueva operación. |
| **Journal analytics** | Para una categoría del journal o todas, empezando por la predeterminada: PnL neto, tasa de acierto, profit factor, esperanza, curva de equity, mejor/peor trade, racha de ganancias/pérdidas, trades y PnL por grupo, posiciones abiertas, exposición, aviso de correlación, análisis de comportamiento, un heatmap del PnL diario y los trades recientes. |
| **Objetivos** | Los objetivos abiertos con progreso, añadibles en línea; objetivos por estado y por categoría, progreso medio, próximos a vencer, objetivos vencidos y el progreso de un objetivo. |
| **Tareas** | Próximas tareas, marcables en el sitio; finalización, tramos de vencimiento, tareas vencidas, tareas por categoría y el backlog sin fecha. |
| **Rutina de trading** | La lista de verificación de hoy, marcable en el sitio; racha de constancia, tasa de finalización, plantillas y tareas rápidas. |
| **Mentalidad** | El check-in del día, la racha de check-ins, el historial de entradas y el desglose de respuestas. |
| **Recordatorio** | Un formulario rápido para añadir un recordatorio, con los mismos campos que RemindMe. |
| **Reminder stats** | Notificaciones no leídas, recordatorios próximos, activos o inactivos y vencidos, notificaciones recientes, y el que más se dispara. |
| **Calendario** | Esta semana, los próximos eventos, el recuento de hoy, eventos por categoría, un minimes, y lo que vence pronto entre recordatorios, tareas y objetivos. |
| **Calendario económico** | Próximos eventos macro, comprimidos. |
| **Portfolio** | Un resumen del portfolio con valor en vivo, PnL, efectivo vs invertido, ingresos y próximos ingresos, su evolución, mayores movimientos, mejor y peor posición, asignación por clase de activo, una comparación de varios portfolios y las posiciones. |
| **Suscripciones** | Gasto recurrente mensual y anual, previsión del próximo mes, activas vs inactivas, gasto por categoría, historial y previsión del gasto, próximos cargos y las más caras. |
| **Patrimonio neto** | Patrimonio neto actual, su variación en una ventana que defines, su tendencia, activos vs pasivos, un reparto por categoría, activos por revisar y los mayores activos. |
| **Watchlist** | Cotizaciones en vivo de una lista elegida (precio, variación a 24 h y 7 d), mayores movimientos, mejor/peor del día, la vista de un símbolo, estado de sincronización, alertas de precio cerca de dispararse y símbolos por tipo de activo. |
| **Scanner** | Una colmena como panal coloreado según la medida que elijas (**Hive Honeycomb**), como pequeños gráficos de líneas de los cierres recientes (**Hive Lines**) o como una tabla con las columnas que elijas (**Hive Table**). |
| **Fundamentales** | Series y tableros macro, una instantánea de empresa, una línea de estado financiero por trimestre, año o TTM, empresas ordenables, filings filtrados, próximos resultados y valoración frente a peers almacenados. Se lee de datos almacenados sin gastar cuota del proveedor. |
| **Automator** | Workflows en ejecución, próximas ejecuciones programadas, estado de las ejecuciones, tasa de éxito por workflow, fallos recientes y ejecuciones rápidas favoritas. |
| **Webhooks** | Eventos recibidos, eventos recientes, tasa de error por endpoint y endpoints que se han quedado en silencio. |
| **Historical data** | Datasets almacenados, espacio ocupado, la cola de descargas, incidencias de descarga, huecos de cobertura, frescura y descargas fallidas. |
| **Backtest** | Mejor ejecución guardada, la clasificación, la biblioteca de estrategias y las ejecuciones rápidas favoritas. |
| **Finance database** | Favoritos por clasificación y carpeta, la actualización del catálogo y los favoritos obsoletos. |
| **Charts** | Diseños y listas guardados, alertas de gráfico activas y actividad reciente de alertas. |
| **Managers' portfolios** | Gestores seguidos, las mayores carteras, la deriva de posiciones y las principales posiciones por variación. |
| **Community Docs** | La biblioteca de referencias, referencias guardadas por categoría, añadidos recientes, acceso rápido y la mezcla de referencias. |
| **Quant tools** | Datasets y backtests disponibles, riesgo y drawdown de un solo activo, correlación, estacionalidad, volatilidad realizada frente a su rango histórico y el régimen de mercado estimado. |
| **Tax calculator** | Impuesto estimado del año, el tipo efectivo y una tabla año contra año. |
| **Biblioteca de prompts** | Tus prompts por etiqueta, haz clic en uno para copiarlo; prompts actualizados recientemente y los más iterados. |
| **Recursos** | Marcadores de una categoría elegida, total de recursos, recursos por categoría, añadidos recientes, entradas por enriquecer y dominios más guardados. |
| **Agent** | Pregunta al asistente: elige modelo y herramientas, envía y aterriza en la conversación. |
| **Agent activity** | Conversaciones recientes y consumo de tokens. |

Los widgets de Fundamentales y Cuant se refrescan cada cinco minutos mientras la página es visible. Conservan su resultado anterior durante un refresco y explican una actualización fallida. Fundamentales lee solo instantáneas almacenadas; carga o actualiza los datos que falten en la página del módulo correspondiente.

En los **ajustes del widget**, elige un dataset de Cuant o una cesta de dos a veinte datasets compatibles. Los miembros de la cesta deben compartir timeframe; los miembros intradía también deben compartir proveedor. Riesgo ofrece una confianza de VaR histórico del 90 %, 95 % o 99 %, estacionalidad ofrece rendimientos, volatilidad, volumen o rango de barra, y las tarjetas de volatilidad y régimen exponen su ventana o número de estados. Cada análisis muestra su historial real y el tamaño de muestra.

Los ajustes de Fundamentales te permiten elegir y ordenar las series de un tablero macro, elegir hasta cuatro métricas de empresa o columnas de tabla, seleccionar empresas peer y filtrar filings y resultados a las empresas seguidas. El TTM de estados suma cuatro trimestres consecutivos y está disponible para las líneas de resultados y de flujo de caja; los valores del balance siguen siendo observaciones de fin de periodo. Una comparación interanual requiere el mismo periodo fiscal del año anterior y una base de comparación positiva.

Pasa el cursor, enfoca o toca una celda del heatmap para inspeccionar el valor y su recuento de muestras. Las celdas ausentes aparecen rayadas, distintas de un cero medido. Las tarjetas estrechas muestran resúmenes de estacionalidad mensual o las correlaciones de pares más fuertes. Los enlaces de los widgets abren la pestaña del módulo correspondiente con la serie, dataset o cesta seleccionados.

En pantallas de hasta 767 px de ancho, las tarjetas del dashboard se apilan en una sola columna, y en el modo de edición los botones **Subir** / **Bajar** sustituyen al arrastre. La disposición guardada sigue disponible en pantallas más anchas.

## Búsqueda global

El cuadro de búsqueda de la barra superior, al que se da el foco desde cualquier sitio con <kbd>⌘K</kbd> / <kbd>Ctrl+K</kbd>, o simplemente <kbd>/</kbd> cuando no estás escribiendo en un campo.

Por defecto coincide con **nombres de módulos**, **secciones de Ajustes** y entradas de **Recursos**. El **interruptor de capas** junto al cuadro lo amplía a tu contenido: páginas del Editor, Objetivos, eventos del Calendario, Tareas, Rutinas, Recordatorios, Prompts, asuntos de correo, Docs de la comunidad, y empresas, series y documentos de Fundamentales.

Hay dos cosas que deliberadamente no hace: coincide solo con **títulos y nombres, nunca con cuerpos**, y solo busca en los módulos que tienes instalados. Los resultados vuelven agrupados por tipo, con las coincidencias por prefijo primero; <kbd>↑</kbd>/<kbd>↓</kbd> y <kbd>Enter</kbd> navegan por ellos.

## Notificaciones

La campana de la barra superior lleva un contador de no leídas y abre la **bandeja de notificaciones**, donde llegan los recordatorios de [RemindMe](/es/modules/productivity#remindme) cuando se disparan, junto con las notificaciones de otros módulos: workflows del Automator, [webhooks](/es/modules/productivity#webhooks) entrantes, alertas de watchlist, de gráfico y del Scanner, Bots de trading, el Journal, Portfolio Tracker, Fundamentals, Tax Calculator, Subscriptions y MyWealth, tareas en segundo plano como las consultas del buzón, las descargas de datos y las sincronizaciones del broker, y eventos de seguridad como un inicio de sesión desde una dirección que esta cuenta nunca ha usado. Una notificación que se dispara mientras estás en la app también se desliza como banner.

La entrega por **email, Telegram, Slack o Discord** pasa por los [canales de notificación](/es/config/settings#notifications) compartidos en Ajustes, donde también decides qué módulos pueden enviar a cada uno. La bandeja en sí siempre está activada y no necesita configuración.

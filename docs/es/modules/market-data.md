# Datos de mercado y backtesting

Estos módulos forman una cadena: **Datos históricos** descarga el historial de precios a datasets locales; **Backtest** y **Herramientas Cuant** trabajan sobre esos datasets, **Gráficos** grafica cualquier instrumento que sirva un connector, esté almacenado o no, y **Scanner** escanea instrumentos en los mismos connectors. Los cuatro requieren que Datos históricos esté instalado, ya que es quien posee el catálogo de datasets que leen. **Opciones** lee sus cadenas directamente de un connector y no necesita ningún dataset.

## Datos históricos {#histdata}

Descarga velas OHLCV de proveedores externos a datasets almacenados en tu base de datos, o [importa un archivo](#import) que ya tengas. Una vez almacenados, los datos son tuyos: grafícalos, haz backtest, expórtalos, sin volver a obtenerlos.

### Proveedores y credenciales

Los proveedores se configuran una vez, de forma centralizada, como **[connectors de datos](/es/config/connectors)**: una cuenta de proveedor con nombre, con sus credenciales, un límite de peticiones opcional y los módulos autorizados a usarla. Datos históricos **no tiene ajustes de proveedor propios**: el botón **Connectors** de la cabecera de la página, junto a las pestañas *Descargar* y *Datasets*, abre en una ventana emergente la misma pantalla compartida que encontrarías en Ajustes. Cuando al connector elegido le faltan sus credenciales, el formulario las nombra y ofrece *Abrir Ajustes*, que abre esa ventana emergente.

Algunos proveedores **no requieren clave** (Binance y Binance futures, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, Kraken, Coinbase, Yahoo Finance) y funcionan de inmediato; otros necesitan una clave API, y la mayoría tiene plan gratuito. Un connector al que le faltan sus credenciales muestra *necesita credenciales* y se omite hasta que las definas.

Las llamadas salientes se cuentan en **Ajustes → Tasa de API** para que puedas vigilar el uso de tu plan gratuito.

### Descargar

Elige proveedor, tipo de activo, timeframe, ticker y rango de fechas, y luego **Descargar**. Notas:

- **Los tickers se comprueban primero.** El cuadro de ticker sugiere símbolos del proveedor mientras escribes. Al pulsar **Descargar**, cada ticker debe resolverse en el proveedor antes de encolar nada: uno que no lista se rechaza con las coincidencias más cercanas que sí lista, y no se encola nada. Un proveedor sin búsqueda de símbolos comprueba el ticker con su primera descarga.
- **Los futuros** usan códigos de contrato: base + letra del mes + dígito del año (`F G H J K M N Q U V X Z` = ene…dic), p. ej. `GCJ5` para el oro de abril de 2025.
- **Las opciones** se construyen a partir del subyacente, el vencimiento, call/put y el strike.
- **Límites intradía**: Yahoo Finance solo sirve barras intradía para un retroceso limitado: 30 días en 1m, 60 días en 5m y 15m, 730 días en 1h. El historial más antiguo está disponible en **1d / 1w** sin límite. Con un connector de Yahoo, el formulario te avisa antes de encolar un rango imposible.

::: warning Datasets descargados antes de la v0.0.15
Antes de la v0.0.15, una descarga o actualización que llegaba a la hora actual podía almacenar la vela aún en formación, y las actualizaciones posteriores empezaban después de ella. Un dataset así puede contener **velas incompletas** (máximo, mínimo, cierre y volumen truncados). Descárgalo de nuevo para reemplazarlas. Desde la v0.0.15, una vela solo se almacena cuando su periodo ha terminado.

| Proveedor | Datasets que pueden contener velas incompletas |
|---|---|
| Coinbase, Kraken, Yahoo Finance, Alpaca, Massive, EODHD, Alpha Vantage, Capital.com, Interactive Brokers | descargados o actualizados antes de la v0.0.15 |
| Binance (spot) | descargados o actualizados antes de la v0.0.12 |
| Binance USDⓈ-M, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, OKX, OANDA, TradeStation, FOREX.com | ninguno |
:::

### Varios a la vez

Un solo formulario encola un lote entero: marca **tantos timeframes** como necesites y escribe **varios tickers separados por comas** (`BTCUSDT, ETHUSDT, SOLUSDT`). Se encola una descarga por cada par símbolo × timeframe (3 símbolos × 2 timeframes = 6 descargas), todas sobre el mismo connector y el mismo rango de fechas.

Antes de pulsar Descargar, el formulario **valora el lote**: cuántas descargas son, aproximadamente cuántas peticiones al proveedor cuesta y el tiempo mínimo que tardará (se ejecutan una tras otra para respetar los límites de tasa del proveedor). Cuando el connector lleva un [límite de peticiones](/es/config/connectors#request-limits), un pequeño indicador muestra cuánto de la ventana actual ya está gastado, y la línea te avisa cuando el lote lo supera. No se bloquea: el resto espera a que se restablezca la cuota y se reanuda por sí solo.

### Vigilar los jobs

Las descargas se ejecutan como **jobs** en segundo plano, fragmento a fragmento, con progreso en vivo. Filtra jobs por estado, proveedor, timeframe o ticker; un lote se agrupa bajo una cabecera que muestra cuántas de sus descargas están hechas.

- **Un job que alcanzó un límite está en `waiting`, no fallido.** La fila dice por qué (*cuota alcanzada* o *límite de tasa del proveedor*) y cuenta atrás hasta el momento en que se reanuda solo.
- **Cancelar** detiene cualquier job sin terminar, y un clic cancela **el resto de un lote**. Una cancelación surte efecto en menos de un segundo, incluso a mitad de una petición: el fragmento en curso se descarta y las barras ya escritas se conservan.
- **Reiniciar** en un job fallido, cancelado o parcial lo vuelve a encolar desde donde se detuvo; las barras ya almacenadas se conservan.
- Una pausa larga y el final de un lote generan una notificación, enviada a los [canales](/es/config/settings#notifications) concedidos a Datos históricos.

### Datasets

La pestaña **Datasets** lista todo lo almacenado: número de barras, rango de fechas, tamaño. Filtra la lista por proveedor, timeframe, ticker, etiqueta o un tamaño mínimo (*Min MB*), y ordénala por tamaño de archivo. Cada fila lleva tres botones hacia donde va la serie después: **Gráfico**, **Backtest** y **Quant**, cada uno abriendo el módulo sobre ese dataset. Todo lo que mantiene la serie está en el menú **Más acciones** de la fila:

- **Obtener más recientes**: traer barras más recientes que la última almacenada (completar un dataset).
- **Actualizar**: un [refresco programado](#refresh) de sus últimas barras.
- **Buscar huecos**: encuentra las velas que faltan, distinguidas de festivos y minutos sin operaciones, y obtiene las que elijas tras mostrar la estimación de peticiones.
- **Exportar** como **CSV** o **Parquet**. El CSV se abre en cualquier hoja de cálculo; Parquet son las mismas barras tipadas y comprimidas, aproximadamente una décima parte del tamaño, leído por `pd.read_parquet` sin análisis de fechas ni adivinar dtypes. El archivo Parquet también lleva el instrumento, el timeframe y la fuente en sus propios metadatos, así que al importarlo de vuelta en cualquier parte de la app rellena el formulario solo.
- **Eliminar** un dataset (descarta todas sus barras).

Las descargas de Capital.com, OANDA y FOREX.com también almacenan el **bid y el ask** de cada vela; para los demás proveedores un backtest los obtiene cuando [los necesita](#bid-ask-providers).

Los datasets importados están en la misma lista, con el nombre del lugar de donde vino su archivo y no el de un proveedor. Su menú **Más acciones** no tiene *Obtener más recientes*: no hay proveedor detrás, y la forma de ampliar uno es otro archivo.

#### Refresco programado {#refresh}

**Refresh** en un dataset fija cada cuánto se vuelven a traer sus últimas barras: desactivado, cada minuto, 5 minutos, 15 minutos, hora o día, sobre una ventana de las últimas *N* barras (200 por defecto). Cada pasada va por el connector propio del dataset, un origen custom HTTP incluido, respeta su pausa entre peticiones y se detiene en su cuota declarada; solo se escriben las barras cuyo periodo ha terminado, sobre lo almacenado. La fila muestra cuándo se ejecutó por última vez, o por qué falló.

Un dataset importado se refresca cuando sabe dónde vive su archivo: una **URL** (obtenida bajo la misma protección de direcciones privadas que un origen custom HTTP), o una ruta en la **carpeta de importación** del servidor (`OTW_IMPORT_DIR`, `/data/import` por defecto; descomenta el volumen en `deploy/docker-compose.yml`). El archivo se vuelve a leer con el mapeo de su última importación, y se escriben sus últimas *N* barras. Una ruta que sale de la carpeta, por `..` o por un enlace, se rechaza. Un origen push no tiene nada que obtener, y una importación sin origen no tiene nada que leer: ambos rechazan un refresco y lo dicen.

### Importar tu propio archivo {#import}

**Importar** en la pestaña Datasets lee un historial de precios que ya tengas: un volcado de un exchange, una exportación de broker, una hoja de cálculo, el archivo de un proveedor. CSV, TSV, TXT, JSON o **Parquet**, hasta 20 MB, una fila por barra.

El archivo nunca sale de tu navegador entre pasos y nunca se almacena en el servidor: cada paso lo envía de nuevo, así que no hay una subida a medias que reanudar ni limpiar.

**Las columnas se proponen, tú las confirmas.** Las cabeceras se emparejan con un diccionario multilingüe (seis idiomas) *y* con el aspecto real de los valores, así que `Date;Ouverture;Plus haut;…` y `open_time,open,high,low,close,volume` quedan mapeadas. Un punto junto a cada columna indica lo seguro que está el detector; todo lo que le genera dudas queda para ti. Corregir una columna le enseña: el siguiente archivo con esa cabecera se mapea solo. Las columnas **ajustadas** de apertura, máximo, mínimo y cierre (el `Adj Close` de un proveedor) se mapean a sus propios campos y nunca se leen como el precio.

Un archivo que apila varias tablas (un extracto de broker, con cada fila etiquetada con su sección) recibe un selector **Tabla**: elige la tabla que contiene las barras, o *Todo el archivo, plano* para leerlo como una sola cuadrícula.

Un archivo Parquet se lee en la misma cuadrícula que un CSV, así que la detección de columnas, el paso de mapeo y la vista previa funcionan igual. Se respetan sus tipos: un timestamp INT96 heredado (lo que escriben Spark y pandas antiguos) y un `DATE` se convierten en fechas, un `DECIMAL` conserva su escala, un nulo sigue siendo una celda vacía. El mismo lector sirve a las importaciones del Journal y del Portfolio, así que esas también aceptan Parquet.

Los **timestamps** se leen como fechas o como enteros Unix en segundos, milisegundos, microsegundos o nanosegundos, detectados por columna y modificables. Un timestamp de texto que no lleve zona horaria se lee con el offset que elijas, que decide *a qué periodo* pertenece cada fila, no solo cómo se muestra.

**Lo que falta se rellena, nunca se inventa.** Un archivo con una sola columna de precio es una serie de cierres (un NAV, un nivel de índice): apertura, máximo y mínimo se rellenan con el cierre, formando una barra plana, y el formulario lo dice. Una columna que *sí* mapeaste y está vacía en una fila es un error que nombra su línea, no un cero.

Antes de escribir nada, la vista previa informa sobre todo el archivo: barras, filas, columnas, la primera y la última fecha, el espaciado que tienen realmente tus timestamps (ofrecido como timeframe), periodos que faltan a ese espaciado, filas que comparten un periodo, barras cuyo máximo/mínimo no contienen su apertura/cierre y cada fila que no se pudo leer.

**Lo que el archivo no puede decir, lo dices tú.** Un archivo dice "Close"; no dice que las barras sean AAPL diario. Por eso la importación pide:

- **Ticker**, **tipo de activo** y **timeframe** (el timeframe viene rellenado a partir del propio espaciado del archivo).
- **Fuente**: el broker, plataforma o proveedor de donde vino el archivo, texto libre. Es *parte de la identidad de la serie*, de modo que el mismo instrumento exportado por dos brokers sigue siendo dos datasets en lugar de dos cintas promediadas en una.
- **Nombre** y **etiquetas**: tus propias etiquetas, usadas para encontrar la serie de nuevo en el catálogo y filtrarla.

**Importar dos veces es seguro.** Una reimportación aterriza en el mismo dataset y sobrescribe periodo a periodo: mismo archivo, mismo resultado. Los periodos solapados se cuentan en la vista previa antes de confirmar.

Un archivo Parquet exportado desde aquí se salta la mayor parte de ese formulario: ya conoce su ticker, tipo de activo, timeframe y fuente, y solo rellena las casillas que dejaste vacías, así que lo que escribas sigue prevaleciendo. Exporta, edita en pandas, importa de vuelta.

Una vez importada, la serie es un dataset normal: los backtests, las Herramientas Cuant, el enriquecimiento del journal y los proxies de factores del portfolio la leen como cualquier descargada.

### Un origen custom HTTP {#custom-http}

Un endpoint REST que responde velas en JSON puede ser un connector sin código: **Añadir connector**, elige **Custom HTTP source**, describe el endpoint y luego **Probar conexión**. Cada connector así es su propia fuente, con su propio id de proveedor, de modo que dos de ellos nunca comparten un dataset.

| Campo | Qué dice |
|---|---|
| URL template | El endpoint de barras. `{symbol}` es obligatorio; `{tf}`, `{from}`, `{to}`, `{limit}` y `{asset_type}` se rellenan cuando están presentes. `{from}`/`{to}` siguen la unidad de timestamp; `{from_s}`, `{from_ms}`, `{from_iso}` (y lo mismo para `to`) fuerzan una. |
| Método, cuerpo POST | `GET` o `POST`. Un cuerpo POST es JSON con los mismos placeholders. |
| Timeframes | JSON del timeframe del gráfico al token propio de la fuente, p. ej. `{"1m": "1", "1h": "60", "1d": "D"}`. Solo se ofrecen estos timeframes. |
| Rows path | Ruta con puntos hasta las filas (`data.candles`, `result.0`). Vacía cuando la respuesta son las filas. |
| Columns | JSON que nombra dónde están `ts`, `open`, `high`, `low`, `close` y `volume`. Un número es una posición (cada fila es una lista), un texto es una clave (cada fila es un objeto, o la respuesta es un objeto de listas paralelas). `ts` y `close` son obligatorios; si falta open, high o low se hace una barra plana en el cierre. |
| Timestamp unit | `s`, `ms` o `iso`. Una hora ISO sin offset se lee como UTC. |
| Bar stamp | `open` (por defecto) o `close`. Una marca de cierre se retrasa una barra. |
| Daily time zone | Nombre IANA de dónde empieza el día de la fuente (`America/New_York`). Las barras diarias y semanales se almacenan a la medianoche de ese día. |
| Asset types | Grupos separados por comas bajo los que se archivan las barras. Vacío significa `other`. |
| Bars per request, delay | El máximo de barras que devuelve una petición (`{limit}`), y la pausa entre dos peticiones. |
| Auth header o query parameter | Dónde va la credencial `auth_value`. El valor en sí es una credencial sellada, definida desde la bóveda. |
| Symbols, Symbols URL, path, key | Una lista fija para la búsqueda de símbolos, o un endpoint que responde una. Sin ninguna, escribe el símbolo en el gráfico. |
| Test symbol | Lo que pide **Probar conexión**. La prueba muestra las últimas barras que interpretó, exactamente como las almacenaría una descarga. |
| Allow private hosts | `true` para alcanzar un servidor de tu propia red. Por defecto se rechaza una dirección que resuelve a loopback, link-local o un rango privado, y el error la nombra. |

Una descarga recorre cada ventana: cuando una respuesta cubre solo parte de ella, se vuelve a pedir el resto, y una fuente que sigue corta tras muchas peticiones es un error que nombra *Bars per request*, nunca un hueco silencioso. Una fila que no se puede leer es un error que nombra la fila.

**Presets.** *Export preset* en un connector da sus ajustes como JSON, nunca sus credenciales. Pega uno en *Paste a preset* en el formulario de alta para configurar la misma fuente en otro sitio.

Un origen custom HTTP pasa a vivo por sondeo, como los proveedores REST: consulta [Feed en vivo por sondeo](/es/modules/charts#polled-live). Un script también puede enviarle barras mediante un webhook, como en un origen push más abajo.

### Origen push {#custom-push}

Una fuente que OpenTraderWorld no puede obtener (peticiones firmadas, OAuth, paginación por cursor, protobuf, varios símbolos por respuesta) se alimenta en su lugar con tu propio script: **Añadir connector**, elige **Custom push source**, y luego crea un webhook en [Webhooks](/es/modules/productivity#webhooks) con el destino **Datos históricos** vinculado a él. El script hace POST de JSON a la URL del webhook, en cualquier lenguaje.

| Campo | Qué dice |
|---|---|
| Timeframes | Timeframes separados por comas a los que el script envía barras (`1m, 1d`). Un gráfico en vivo también puede plegar ticks en cualquiera de ellos. |
| Columns, Timestamp unit, Bar stamp, Daily time zone, Asset types | Se leen exactamente como en un origen custom HTTP. |
| Symbols | Una lista fija opcional para la búsqueda de símbolos. |

Dos payloads:

- `{"symbol": "ACME", "timeframe": "1m", "bars": [...]}`: las barras, como lista de listas o lista de objetos según *Columns*. Las barras cuyo periodo ha terminado se escriben en el dataset de `(source, asset type, symbol, timeframe)`, creado en la primera escritura. La barra aún en formación llega a los gráficos que la vigilan pero no se almacena: envíala de nuevo cuando acabe su periodo. Las barras más recientes llegan a los gráficos que las vigilan. La respuesta dice `written`, `first`, `last` y `forming_skipped` (barras en formación omitidas). Una barra que no se puede leer hace fallar todo el payload con el motivo; nada se escribe a medias.
- `{"symbol": "ACME", "tick": {"ts": ..., "price": ..., "size": ...}}`: una operación, `ts` en la unidad de timestamp. Se pliega en la vela en formación de cada timeframe en pantalla. Un tick es solo en vivo: sin ningún gráfico que lo vigile se responde `ignored` y no se almacena en ninguna parte, y un gráfico que graba almacena las velas cerradas que plegó.

Un `asset_type` opcional elige uno de los tipos de activo de la fuente (por defecto: el primero). Un cuerpo pesa como máximo 64 KB, así que envía historiales largos por lotes. Un origen push no descarga nada: el gráfico muestra lo que el script ha enviado. La demo rechaza los push.

### Series de valores {#value-series}

Una fuente puede llevar **un número por periodo** en lugar de velas: IPC, un tipo, un índice de sentimiento, cualquier serie temporal. Define **Shape** como `value` en un origen custom HTTP o push y mapea, en *Columns*, `period_start` y `value` (ambos obligatorios) y opcionalmente `released_at`, el instante en que se publicó el valor. **Frequency** es `1d`, `1W`, `1M`, `1Q`, `1Y` o `irregular` (cada fila va sola: decisiones de tipos, publicaciones), y **Unit** es texto libre. No se piden timeframes. Una fila sin valor (vacío, `null`, `NA`, `N/A`, `NaN`, `.`, `-`) se omite y se cuenta, nunca se almacena como 0 ni como el valor anterior; cualquier otro texto en la columna de valor es un error.

Una fuente de valores no es un mercado: sus series se almacenan en [Fundamentales](/es/modules/fundamentals#macro), no como datasets, y sus símbolos son códigos de serie.

- **HTTP.** `{symbol}` en la URL es el código de la serie. Añade la serie desde Fundamentales (**Añadir serie**, tu fuente en la lista de proveedores): se obtiene una vez para comprobar el código y luego se refresca con las demás series macro.
- **Push.** Haz POST de `{"series": "CPI", "observations": [...]}` (filas según *Columns*, `"title"` opcional) al webhook vinculado a la fuente. La serie se crea en su primer push.
- **Archivo.** La importación almacena de la misma forma un archivo mapeado con `shape: value`, bajo el código de serie que indiques.

Un periodo se almacena una vez: un valor posterior para él sustituye al anterior (gana la última versión; sin historial de revisiones), y una hora de publicación ausente nunca borra una ya almacenada. Una fila que no se puede leer hace fallar el payload con su número de fila.

En el gráfico, una serie se dibuja desde la pestaña **Series de datos** de la hoja de indicadores (consulta [Series de datos en el gráfico](/es/modules/charts#data-series)).

### Mira antes de descargar

No tienes que encolar un job para averiguar si merece la pena almacenar un símbolo. El gráfico obtiene una ventana mediante un connector y **no almacena nada**; cuando la ventana parece correcta, **guárdala** y se encola el job de descarga normal para exactamente ese rango. Guardar sobre barras que ya tienes consolida en lugar de duplicar, así que completar un dataset desde el gráfico es seguro.

## Gráficos {#histviz}

Gráficos tiene su propia página: [Gráficos](/es/modules/charts).

## Backtest {#backtest}

*Combina señales de indicadores, dimensiona con pyramiding, mide el edge.* Elige un dataset o un portfolio entero, define reglas, ejecuta. Sin código.

Un instrumento que aún no has almacenado está a una búsqueda: **Buscar un símbolo en vivo** en el selector de datasets abre la búsqueda de instrumentos del gráfico, y la ventana que elijas se descarga y se almacena en Datos históricos, así que cada ejecución lee las mismas velas y puede reproducirse. Herramientas Cuant tiene el mismo botón.

### Estrategia

- **Reglas de entrada / salida** por lado, construidas a partir de comparaciones entre indicadores, precio y valores fijos. Agrupa reglas con **AND** (todas deben cumplirse) u **OR** (basta una).
- **Dirección**: largo, corto o ambos. Opciones: derivar el lado corto como espejo del largo (operadores inversos, niveles de osciladores reflejados: RSI por debajo de 30 pasa a RSI por encima de 70; los filtros de ADX, ATR y volumen se mantienen tal cual), y **stop & reverse** (invertir la posición cuando se dispara la señal contraria).
- **Stop-loss / take-profit** por lado: cada uno es una casilla que activas o desactivas de forma independiente (porcentaje de la entrada media, o un múltiplo del ATR de la última vela cerrada antes de la entrada). Sin reglas de salida, las salidas se producen mediante SL/TP, el stop dinámico o inversión.
- **Stop dinámico** por lado: un porcentaje del mejor precio desde la entrada o una distancia de precio (*Distancia*), opcionalmente en espera hasta que la operación tenga esa ganancia (*Iniciar en*), con un paso opcional al precio de entrada (*Punto de equilibrio en*). Su nivel se recalcula al cierre de cada vela y nunca retrocede; la salida se activa dentro de la vela, como el stop-loss.

### Sizing, cuenta y costes

- Dimensiona por **porcentaje de equity** o **cantidad/lotes/contratos fijos**, con **apalancamiento** y **capital inicial**. La cantidad fija **escala con el apalancamiento**, siguiendo la convención retail, así que un apalancamiento de 3 sobre un tamaño fijo de 1 abre 3 unidades.
- **Pyramiding**: permite hasta N entradas apiladas cuando la señal de entrada se vuelve a disparar; SL/TP siguen entonces el precio medio de entrada. Una adición se envía en la apertura, antes de probar la vela: una vela que luego toca el stop cierra la posición que hizo la adición, y un stop que la adición movió (breakeven) se prueba en esa misma vela.
- **Costes**: comisión (fija o % del nocional, por operación o por unidad) y **spread %**, para que los resultados no sean fantasía. Una comisión puede ser negativa, para un rebate de maker o un broker que paga por fill. La comisión de entrada sale del efectivo en el fill, como la adeuda un broker, así que el equity, el drawdown y las adiciones de una posición abierta son netos de ella.
- Los ajustes sin sentido (sin capital, un tamaño o apalancamiento de cero o menos, un contrato que no vale nada, una cuadrícula que no se puede operar) se rechazan antes de la ejecución, y también un dataset con una vela que no lo es (un máximo por debajo del mínimo, un precio que no es un número), nombrando esa vela.

### Sizing (avanzado)

Además de porcentaje de equity y cantidad fija:

- **Riesgo por operación**: dimensiona para que un stop-loss tocado cueste un % fijo del equity (necesita un stop en el lado operado).
- **Kelly fraccional**: dimensiona a partir del win rate y el payoff de las últimas *N* operaciones de señal de la estrategia, omitidas incluidas (una operación en breakeven no es ni ganancia ni pérdida), escalado por la fracción que elijas y con tope; se usa un tamaño de calentamiento hasta que se llena la ventana. Una racha perdedora pausa las entradas sin detenerlas para siempre: se reanudan cuando vuelve el edge.
- **Tramos de equity**: una tabla de umbrales; el tramo más alto cuyo nivel es ≤ el equity actual fija el tamaño.

### Portfolio (multiactivo)

Añade varios datasets (hasta 8) y ejecuta una estrategia sobre todos ellos con un **reloj fusionado** (todos fijados al mismo timeframe):

- Una **vista previa de alineación** muestra la longitud del reloj fusionado, la ventana de solapamiento, las barras de calentamiento de indicadores (incluido el retroceso acumulado de un indicador personalizado encadenado) y las barras que faltan por activo, todo antes de simular.
- **Límites del portfolio**: limita el número de posiciones abiertas y la exposición total / por activo. Una posición mantenida en una apertura conserva su plaza allí aunque se cierre más tarde en esa vela.
- **Sesiones**: los activos cuyas velas abren a horas distintas (un día crypto a las 00:00 UTC, uno de Nueva York a las 13:30) actúan en ese orden. Una orden en la apertura más temprana dimensiona y comprueba sus límites sobre el cierre anterior del activo posterior, no sobre una apertura que aún no ha ocurrido.
- Un **desglose por activo** informa de operaciones, PnL neto, comisiones, win rate y exposición de cada instrumento.

### Estrategia de cuadrícula

Una escalera de niveles de precio sobre **un solo** dataset, entre un límite inferior y uno superior; cada celda compra bajo y vende en el siguiente nivel superior, **largo**, **corto** o **neutral**. Dimensiona una cantidad fija por nivel o reparte un presupuesto total entre las celdas, con stops opcionales por encima/debajo de la escalera. Los resultados informan de fills, round trips e inventario final.

- **Neutral** opera ambos lados de la línea central: las celdas por debajo compran y venden un nivel más arriba, las celdas por encima venden en corto y recompran un nivel más abajo. Necesita un número impar de niveles.
- Una compra solo reposa en una línea **por debajo** del último cierre (una venta por encima), y se ejecuta en la línea, o en la apertura cuando la vela abre más allá de ella. Los objetivos se ejecutan igual.
- Un **stop** por debajo o por encima de la escalera se ejecuta en su nivel (en la apertura si hay gap), después de los fills que el precio encontró de camino, y luego detiene la cuadrícula.
- Sin límites, la escalera abarca el rango conocido hasta el momento: el mínimo más bajo y el máximo más alto de las velas anteriores a cada una.
- Fuera de la ventana de trading con *cerrar*, el inventario sale en la apertura, antes que cualquier otra cosa en la vela.

### DCA (plan de ahorro)

Un tercer modo junto a las reglas de señal y la cuadrícula, para la forma en que se invierte realmente la mayor parte del dinero: una **cesta ponderada**, comprada con el tiempo, nunca reequilibrada.

- **Pesos, fijos.** Cada euro desplegado se reparte según los pesos que fijes por ticker. No se reequilibra nada, así que una regla que se dispara en un activo de cinco despliega la parte propia de ese activo.
- **Dinero entrante.** El capital inicial se compra de una vez en la primera barra de cada activo. Todo lo posterior es **dinero nuevo**: una aportación recurrente (por barra, día, semana, mes, trimestre o año, invertida al llegar o mantenida como efectivo), y reglas de compra que aportan un importe cuando se cumple su condición.
- **Reglas de compra**: un importe fijo, un % del efectivo, del portfolio o de la base de coste, con un número máximo de disparos y un cooldown, ejecutadas en la apertura de la siguiente barra.
- **Reglas de venta**: un % de la posición, la posición entera, un número de unidades o un importe, activadas por un **objetivo de ganancia**, una condición, o ambos, con lo obtenido mantenido como efectivo o retirado.
- Las **condiciones** son los grupos de reglas habituales del motor más dos familias escritas para este modo: **métricas de mercado** (caída desde el máximo, subida desde el mínimo, variación en N barras, variación desde el inicio, volumen relativo) y la **posición viva** (P&L %, desviación desde la última compra, coste medio, unidades, valor, peso %, efectivo %, drawdown). Se evalúan sobre un **índice de cesta ponderada** por defecto, o por activo, lo que entonces compra solo los activos que cumplen.
- **Medidas para un plan de ahorro**, no para una estrategia: drawdown y Sharpe sobre la curva **ajustada por aportaciones (ponderada por tiempo)**, para que un ingreso no se lea como un rally; rentabilidad sobre el dinero aportado; **IRR** para la rentabilidad ponderada por dinero; y un benchmark del mismo total aportado desplegado de una sola vez al inicio.

El sizing, el pyramiding y los stops no se aplican aquí: las reglas del propio plan deciden cada fill.

### Ventana de trading

Un paso de **Filtros** decide *cuándo* puede abrir la estrategia, en el reloj que elijas: una zona horaria con nombre (`America/New_York`), que sigue el horario de verano, o un offset UTC fijo, que no:

- **Días de la semana** y **sesiones** (varias por día, un final anterior a su inicio cruza la medianoche).
- **Calendario**: opera solo en fechas dadas, o nunca en ellas. *Nunca* prevalece sobre *solo*.
- Fuera de la ventana, la posición se **mantiene** o se **cierra**, y las adiciones de pyramiding también pueden bloquearse. Se filtran las entradas; las salidas, stops y take-profits siguen ejecutándose en cada barra.

### Costes y realismo de ejecución

- **Slippage**: un número fijo de ticks o un porcentaje del precio, aplicado a cada fill.
- **Funding**: una tasa anual constante sobre el nocional abierto para estimaciones de perpetuos (los largos pagan, los cortos cobran).
- **Circuit breakers**: detener el trading tras una pérdida diaria máxima (para el día) o un drawdown máximo (para la ejecución).
- **Perfil del instrumento**: tick de precio, paso de lote, cantidad mínima y multiplicador de contrato, para que tamaños y precios se ajusten a un contrato realista. Cada fill y cada stop, objetivo, límite y línea de cuadrícula se redondea al tick, en contra del trader: una compra paga el tick superior, el stop de un largo queda un tick más abajo.

### Ejecución de órdenes {#execution}

Cómo se ejecutan siempre los stops y objetivos:

- Una operación se prueba contra su stop y take profit **en la vela en la que se abre**, no desde la siguiente.
- El **take profit es una orden límite**: se ejecuta en el objetivo, sin slippage ni spread cobrado, cuando el lado que opera lo alcanza (el bid para un largo, el ask para un corto), o solo cuando el precio **atraviesa** el objetivo si eliges eso (Avanzado, *Ejecución*). Una vela que **abre más allá del objetivo** lo ejecuta en esa apertura, antes que cualquier otra cosa en la vela.
- El **stop loss es una orden stop**: se ejecuta en el stop, o en la apertura cuando la vela hace gap más allá, y paga spread y slippage.
- Cuando una vela alcanza **tanto** el stop como el objetivo y nada más dice cuál fue primero, gana el stop.
- Una operación cerrada dentro de una vela (stop, objetivo, límite) no se reabre en la apertura de esa vela, un precio anterior a la salida: una nueva entrada espera a la siguiente vela.
- Toda señal decidida en un cierre se ejecuta en la **siguiente apertura**: una entrada, la condición de salida y *salir cuando la entrada deja de cumplirse*. Nada se ejecuta en el cierre que produjo su propia decisión.
- MAE y MFE cuentan solo lo que la operación vivió: desde su fill hasta su salida, nunca el resto de la vela después de que saliera.

Opciones en el paso **Avanzado** (*Ejecución*), todas desactivadas por defecto:

- **Orden de entrada**: mercado, o **límite**. Un límite reposa por debajo de la referencia para comprar y por encima para vender, a un offset (porcentaje, distancia de precio o múltiplo de ATR) del cierre de la vela de señal o de la apertura de la siguiente vela. Sigue siendo válida durante el número de velas que fijes, se ejecuta al tocar o solo cuando el precio la atraviesa, y se ejecuta a su propio precio sin slippage (en la apertura cuando una vela abre más allá). Una señal que sigue cumpliéndose no mueve una orden en reposo. Las adiciones de pyramiding siguen la misma regla.
- **Orden de salida**: la misma elección para las salidas por señal (la condición de salida y *salir cuando la entrada deja de cumplirse*). Un límite de salida que no se ejecuta a tiempo **pasa a mercado** en la siguiente apertura o se **cancela**. Un stop-and-reverse sigue siendo una inversión a mercado.
- **Comprobar timeframe inferior para SL/TP**: cuando una vela alcanza tanto el stop como el objetivo, o un límite se ejecuta a mitad de vela, la ejecución lee un timeframe inferior del mismo instrumento (mismo proveedor) dentro de *esa vela solamente* para ver qué fue primero. Lee primero un dataset almacenado en ese timeframe, luego velas descargadas por una ejecución anterior, que se conservan para ejecuciones posteriores. *Auto* toma el timeframe almacenado más fino, y en su defecto el más fino que el proveedor sirve en una petición por vela. Las velas de timeframe inferior que no coinciden con la vela (extremos distintos) no se usan.
- **Descargar velas de timeframe inferior que faltan**: con esta opción, las velas que una ejecución necesita y no tiene se descargan del proveedor, y solo esas. Tras una ejecución, un aviso indica cuántas velas se resolvieron como stop por falta de ellas, con el coste (peticiones y tiempo) y una casilla para obtenerlas. Una descarga de hasta unos 4 minutos empieza sola en una ventana de progreso; una más larga te espera, con el límite de tasa del proveedor y la cuota restante en su connector, ya que puede fallar cuando no queda suficiente. La ejecución se repite entonces con las velas descargadas. Cuando el proveedor se niega (sin permiso o suscripción para esos datos, una clave, un límite de tasa) o falla tres veces seguidas, la ejecución deja de pedirle y lo dice junto a los resultados. Un [bot](/es/modules/robots) con la opción descarga las velas bajo la vela que acaba de cerrar cuando las necesita, esperando un momento a que el proveedor las publique; sin la opción, o cuando nunca llegan, gana el stop.
- **Usar precios bid/ask**: los fills leen el bid y el ask en lugar del punto medio y el spread (una compra a mercado paga el ask, el stop y el objetivo de un largo se activan con el bid). Se obtienen del proveedor solo para las velas donde puede producirse un fill, de la forma más sencilla que ofrece (ver la tabla de abajo), y se conservan para ejecuciones posteriores. Una obtención corta empieza sola tras la ejecución, una larga pregunta antes, con la misma ventana de progreso que el timeframe inferior. Una vela sin bid/ask usa el spread, y el resultado dice cuántas lo hicieron. Los proveedores sin bid/ask histórico dejan la opción desactivada y dicen por qué.
- **Comisión maker aparte** (en el bloque Costes): los fills límite (límites de entrada y salida, take profit) pagan su propia comisión, negativa para un rebate.
- **Precios en bruto**: las acciones y los ETF se valoran con barras ajustadas por splits y dividendos cuando el proveedor las da (Yahoo, EODHD, Alpaca; las barras de Interactive Brokers vienen ajustadas por splits). Marca esto para ejecutar con los precios tal como se negociaron. Un dataset de acciones sin serie ajustada se marca junto a los resultados.

El resultado muestra las órdenes límite colocadas, ejecutadas y expiradas, cuántas velas tenían a la vez un stop y un objetivo al alcance y cómo se resolvieron (timeframe inferior o peor caso), y cuántos fills se valoraron con bid/ask.

#### Bid/ask y precio en vivo por proveedor {#bid-ask-providers}

| Proveedor | Bid/ask histórico (backtest) | Precio en vivo (stops, objetivos, límites del bot) | Bid/ask en vivo (fills del bot) |
|---|---|---|---|
| Capital.com | Velas bid y ask | Sí | Sí |
| OANDA | Velas bid y ask | No, se comprueba al cierre de la vela | No se usa |
| Interactive Brokers | Series de velas bid y ask | Sí | Sí |
| FOREX.com | Velas bid y ask | No, se comprueba al cierre de la vela | No se usa |
| Alpaca | Cotizaciones en la apertura y el cierre de la vela (acciones, ETF, crypto) | Sí | Sí |
| Massive | Cotizaciones en la apertura y el cierre de la vela (acciones, ETF, opciones, forex) | Sí | Sí |
| Binance, Binance Futures, Kraken, OKX, Bitfinex, Bitget, Bybit, Bybit EU, Deribit, Gate.io, KuCoin, KuCoin Futures, MEXC, Coinbase | Ninguno, se aplica el spread | Sí | Sí |
| TradeStation, Yahoo, EODHD, Alpha Vantage | Ninguno, se aplica el spread | No, se comprueba al cierre de la vela | No se usa |

Con cotizaciones leídas en la apertura y el cierre, el spread dentro de la vela es su media alrededor del propio máximo y mínimo de la vela.

#### Bots sobre el precio en vivo {#paper-live}

Un [bot de trading](/es/modules/robots) (en lo que se convirtieron las sesiones paper) lee sus señales en velas cerradas, en su timeframe, y vigila sus niveles sobre el precio en vivo entretanto:

- El **stop loss, el take profit y las órdenes límite** (de entrada y salida) se activan con el primer precio en vivo que los alcanza, sin esperar al cierre de la vela. El **trailing stop** sigue moviéndose en cada cierre, y el precio en vivo lo activa en el nivel fijado entonces.
- El fill se valora con el bid/ask en vivo cuando la estrategia usa bid/ask, y en caso contrario con el precio en vivo: no se añaden el spread ni el slippage de la estrategia, ya que los costes son los del broker. Se **avisa al instante**, y la siguiente ejecución lo reproduce en su vela tal como ocurrió, sin una segunda alerta.
- Un proveedor sin precio en vivo para el instrumento se nombra en el asistente del bot y en sus ajustes: ahí, los stops, objetivos y límites se comprueban al cierre de la vela. Si el feed en vivo se detiene, o la app está sin conexión, la vela vuelve a tomar el control y el registro del bot lo dice.
- Una entrada se **avisa en el cierre que da su señal**. Una orden a mercado se anuncia al precio de ese cierre, con su tamaño (tomado sobre el equity valorado en ese cierre) y su **importe** de dinero para un broker que acepta una orden nocional en unidades fraccionarias, y luego se ejecuta en la siguiente apertura: con el primer precio en vivo cuando el proveedor emite uno (su stop y objetivo se vigilan entonces en vivo desde ese fill), y en caso contrario en la apertura de esa vela una vez cerrada. El precio se actualiza sin una segunda alerta. Una orden límite se anuncia cuando se coloca (*Triggering limit order*), y su fill se avisa cuando ocurre.
- Una entrada límite ejecutada en vivo recibe su stop y objetivo en la siguiente ejecución; hasta entonces esa posición está protegida al cierre de la vela.

Un bot ejecuta el mismo motor que el backtest, con las señales, el stop, el objetivo y las opciones de ejecución de la estrategia, pero no con sus costes, su ventana de trading, su capital ni su instrumento (consulta [Ejecutar como bot](#run-as-robot)). Con *Descargar velas de timeframe inferior que faltan* o bid/ask activados, una ejecución obtiene lo que necesita la vela que acaba de cerrar, esperando un momento a que el proveedor la publique. El panel del bot lista las órdenes que tiene pendientes.

### Estrategias e indicadores personalizados {#strategies-and-custom-indicators}

- **Estrategias con nombre**: guarda, busca, duplica y edita configuraciones de estrategia completas. La ventana **Estrategias** las busca por nombre o etiqueta, filtra por etiqueta y ordena de más recientes o más antiguas primero; cada fila tiene *Abrir*, *Automatizar* (consulta [Ejecutar como bot](#run-as-robot)), duplicar y eliminar. Al guardar se piden un nombre y etiquetas, y sobre una estrategia guardada se ofrece *Guardar como nueva* o *Sobrescribir*.
- **Versiones de estrategia** (opcional): con el versionado activado en [Ajustes → Versiones](/es/config/settings#versioning), una estrategia guardada puede versionarse desde el menú de historial de la cabecera. Guarda una versión (con fecha y una nota opcional), revisa lo que decía cada paso, restáurala (el estado restaurado se guarda como una versión nueva, anotada con la fecha de la versión restaurada, y conserva su nombre) o elimínala. El historial se abre en una ventana con una búsqueda sobre notas y fechas; la versión que coincide con la estrategia actual está marcada. Las notas están limitadas a 500 caracteres. Las ediciones sin guardar se guardan antes de tomar la versión. Desactivar el versionado de una estrategia pregunta si conservar o eliminar sus versiones. Eliminar una estrategia con versiones pregunta si conservarlas; las conservadas pueden restaurarla desde **Estrategias eliminadas** en la cabecera de la ventana **Estrategias**. Los agents con acceso de escritura a Backtest pueden hacer lo mismo mediante [MCP](/es/config/ai-agents), guardando una versión tras cada actualización como un commit.
- **Indicadores personalizados**: construye los tuyos a partir de pasos con nombre, sin código. Cada paso aplica un indicador integrado a una **fuente** (un campo de precio o la salida de un paso anterior) o calcula una **fórmula** que referencia pasos anteriores por nombre (`@volume / @vol_avg`, con `+ − × ÷`, `min`, `max`, `abs`, `neg`, `clamp`). Esto te permite encadenar indicadores: una Hull MA de un RSI, un MACD de un RSI, un ratio de volumen suavizado, etcétera. Los indicadores que leen velas completas (ATR, Estocástico, ADX, VWAP…) solo se aplican al precio, no a un paso derivado. Los pasos resaltados son la salida. Los indicadores personalizados se convierten en operandos del editor de reglas junto a los integrados, y la biblioteca está **compartida con el gráfico**, que dibuja la misma definición ([Indicadores personalizados en el gráfico](/es/modules/charts#custom-indicators-on-the-chart)).
- **Selector de indicadores con búsqueda**: elige indicadores de una lista agrupada y filtrable al escribir (tanto en el editor de reglas como en el constructor de indicadores personalizados) en lugar de desplazarte por un desplegable larguísimo.

### Ventanas de fechas y barridos de parámetros (API)

**Ventanas de fechas.** El *Periodo del backtest* (*Inicio*, *Fin*) del paso **Datos** restringe el tramo simulado de cada dataset seleccionado, cada uno recortado a las velas que contiene; vacío, la ejecución usa todos los datos. Eso es lo que necesitan la validación walk-forward y el corte por regímenes: ejecuta de 2019 a 2021, luego de 2022 a 2024, y compara. En la API, la misma ventana es `from` / `to` en una ejecución (y en la vista previa de alineación), con `to` incluyendo el día entero.

Los **barridos de parámetros** viven en la API y no en el formulario. Existen para el [asistente](/es/modules/agent) y para quien maneje la app mediante [MCP](/es/config/ai-agents):

- **`POST /api/backtest/sweep`**: ejecuta una cuadrícula de parámetros en el servidor y recibe **cada prueba de vuelta**, junto con el recuento de pruebas. Las rutas de la cuadrícula llegan dentro de arrays (`long.entry.conditions.0.left.period`), así que los periodos de los indicadores son barribles; limitado a 4 ejes y 64 pruebas.

Un barrido también devuelve un **Sharpe deflactado**: el Sharpe que se esperaría que alcanzara la mejor de N estrategias *sin valor*, dada la variación de estas pruebas concretas. Compara al ganador con esa vara, no con cero: en barras diarias reales, la mejor de ocho cruces de medias móviles con 0,59 frente a una vara de selección de 0,70 significa *ninguna evidencia de edge*, algo que el máximo por sí solo habría ocultado.

También devuelve la **probabilidad de overfitting del backtest** (PBO) de la cuadrícula: las curvas de equity de las pruebas se cortan en 16 bloques, cada mitad se usa una vez como conjunto in-sample y una vez como out-of-sample, y la PBO es el porcentaje de divisiones en las que el ganador in-sample queda en la mitad inferior fuera de muestra. La pestaña Comparar de [Herramientas Cuant](#quant) calcula la misma cifra sobre ejecuciones guardadas.

### Optimizer

Toma una ejecución terminada y **varía sus parámetros**: longitudes y umbrales de indicadores por lado, stops (stop dinámico incluido), sizing, costes, límites de portfolio, ajustes de cuadrícula y qué días de la semana excluir (se prueba cada subconjunto). Cada parámetro recibe un desde / hasta / paso, y la cabecera cuenta las variantes a medida que los amplías, con tope para que la cuadrícula siga siendo finita.

- **Antes de empezar**, estima el coste a partir de lo que midieron ejecuciones pasadas en tu máquina: milisegundos por variante, workers, tiempo total. Puedes detenerte en cualquier punto y conservar lo calculado.
- **Ranking** por la métrica que elijas (Sharpe, Sortino, rentabilidad, P&L neto, profit factor, win rate, expectancy, operación media, drawdown máximo, operaciones); cualquier columna reordena después. Con una división out-of-sample, cada cifra clasificada es la **in-sample**, y la rentabilidad out-of-sample se muestra pero nunca se clasifica: un ganador elegido con ella la habría visto.
- **Análisis** muestra la dispersión de la métrica elegida entre todas las variantes: peor, media, mejor y cuántas salieron positivas. Un solo número bueno significa poco si sus vecinos son terribles. Por parámetro, muestra la media de cada uno de sus valores y su mejor resultado: un parámetro cuyas barras tienen todas la misma altura no importaba.
- **Nube 3D** dibuja un punto por variante sobre tres ejes que eliges (una métrica o un parámetro barrido), coloreado como rentable, perdedor o plano. Arrastra para girar, rueda para hacer zoom, acota cada eje con su deslizador y haz clic en un punto para abrir esa variante.
- **Recorte por pruebas múltiples**: medido sobre las velas por año que realmente tienen los datos (un mercado 24/7 tiene unas cinco veces más velas horarias que una acción), el mejor Sharpe se muestra frente a la **vara de selección**, el Sharpe que se esperaría que alcanzara la mejor de tantas estrategias *sin valor*. Por debajo de la vara, probar tantas variantes basta para explicar al ganador.
- Haz clic en una variante para leer su **backtest completo**, reproducido con sus propios ajustes. No se almacena nada hasta que la **conservas** en el historial.

### División out-of-sample

Divide los datos en una cabeza **in-sample** y una cola **out-of-sample**; la estrategia se ejecuta en ambas y los dos bloques de estadísticas (rentabilidad, profit factor, win rate, drawdown máximo, operaciones) se muestran lado a lado. Una gran diferencia entre las columnas es señal de overfitting.

### Ejecutar como bot {#run-as-robot}

*Una ejecución terminada, dejada correr hacia delante.* **Ejecutar como bot** en un resultado, o **Automatizar** en una estrategia guardada de la ventana **Estrategias**, abre el asistente de [Bots de trading](/es/modules/robots), donde se fijan los instrumentos, la cuenta, el capital, las protecciones, la programación y las notificaciones. Las sesiones paper viven ahora allí, con sus datos, concesiones y canales; un enlace paper antiguo abre la página del bot.

Un bot ejecuta el motor de backtest normal, en sus propios términos:

- **Solo se congelan las señales.** Las entradas, salidas, stop y objetivo de la estrategia se conservan tal como se ejecutaron; editar la estrategia después no cambia nada en el bot hasta que lo actualizas. El dinero es del bot: su asignación, su parte en una posición, su apalancamiento y sus entradas por posición (una en una cuenta de broker). Sus exclusiones sustituyen la ventana de trading de la estrategia. Las comisiones, el spread, el slippage y el funding quedan a cargo del broker, y el tick de precio, el valor del punto y el paso de tamaño vienen del venue.
- **Sus propios instrumentos.** El paso *Instrumentos* del asistente elige lo que opera el bot, cada uno con su fuente de datos, que puede cambiarse después.
- **Empieza ahora, no en el pasado.** Un bot de señales solo actúa sobre la última vela cerrada: lo que la ventana muestra antes nunca se registra ni se avisa, y las posiciones que toma se arrastran tal como se ejecutaron. Un bot grid o DCA siembra su libro a partir de la ventana una vez, resumido en un solo evento.
- **En el reloj de la estrategia.** El bot se ejecuta en cada cierre del timeframe de su estrategia y decide sobre la vela que acaba de cerrar. **Descarga la vela que espera**, una vez cerrada; una ejecución que no encuentra vela nueva no cuesta nada. La programación fijada en el asistente planifica un **informe de estado**, no las ejecuciones.
- **Primera ejecución al crearlo.** El bot se ejecuta enseguida, en una ventana que sigue la descarga de su historial (*Ejecutar en segundo plano* para cerrarla). En una cuenta de broker, la misma ventana ofrece después *Armarlo*.
- **Exclusiones**: días completos, rangos de horas y rangos de fechas en la zona horaria del bot, en los que no abre nada y sigue gestionando sus salidas. Con *Salir del mercado*, también cancela sus órdenes y cierra sus posiciones cuando empieza un periodo.
- Sus stops, objetivos y límites se vigilan [sobre el precio en vivo](#paper-live) entre cierres.

### Resultados

- Estadísticas principales: rentabilidad (frente a **buy & hold**), PnL neto y comisiones, win rate, profit factor, expectancy, drawdown máximo, Sharpe/Sortino. En un portfolio, el buy & hold es una cesta equiponderada de sus activos.
- Los **avisos** sobre los resultados dicen lo que ocultan las cifras: ninguna operación abierta (con lo que hay que comprobar), menos de 30 operaciones, operaciones que duran alrededor de una barra, una ejecución sin costes, un tramo out-of-sample sin ninguna operación.
- **Huecos en los datos.** Ninguna operación se arrastra a través de un tramo de velas que faltan: una operación cortada por uno se deja fuera de los resultados, contada y listada (*Mostrar operaciones excluidas*). Cada hueco dice si aún no se ha descargado, si se está descargando o si no hay datos en el proveedor, y *Descargar los datos que faltan* encola las descargas desde el resultado.
- **Curva de equity** superpuesta al precio con marcadores de entrada/salida.
- Un **resumen de rendimiento** completo (beneficio/pérdida bruto, payoff ratio, mayor ganancia/pérdida, máximo de ganancias/pérdidas consecutivas, barras medias en operación…) y la **lista completa de operaciones** con **MAE/MFE** por operación (peor pérdida abierta / mejor beneficio abierto mientras estuvo en la operación), filtrable, y los motivos de salida (señal desvanecida, señal de salida, stop-loss, stop dinámico, take-profit, invertida, reinicio de rejilla, ventana cerrada, fin de datos).
- **Insights** en una ejecución guardada lee sus operaciones en busca de patrones sobre los que vale la pena actuar, ver [Insights](/es/modules/journal#insights).
- **Historial** conserva cada ejecución por sí solo, las últimas 300; una ejecución que destacas, o nombras con *Guardar resultados*, nunca se elimina. La ventana **Historial** busca por símbolo o nombre, muestra *Todo* o *Destacadas* y ofrece por ejecución *Cargar ajustes*, *Informe*, destacar y eliminar, además de *Vaciar historial*. El menú **Informes** de una ejecución terminada la exporta entera, por lado y por activo: un **PDF** con todos los gráficos (*Imprimir / PDF* abre la página del informe para que tu navegador la imprima), o **Markdown** solo con las cifras (*Descargar .md*). Ninguno lleva la lista de operaciones; el archivo se nombra según la estrategia y el momento de la exportación.

## Herramientas Cuant {#quant}

Analítica sobre tus datasets, tus backtests guardados y, para derivados, directamente de un proveedor. Las pestañas se agrupan en seis grupos.

Qué pestañas necesitan qué:

- **Activo** y **Multiactivo** leen datasets almacenados de [Datos históricos](#histdata). **Buscar un símbolo en vivo** en el selector almacena uno en el momento, como en [Backtest](#backtest).
- **Estrategia** lee ejecuciones guardadas de [Backtest](#backtest).
- **Sizing** y **Calculadoras** toman números que escribes (el vol targeting también lee un dataset).
- **Derivados** lee un [connector](/es/config/connectors) de Interactive Brokers o Massive concedido a Cuant.

### Activo

Un dataset y una ventana de tiempo, compartidos por cada pestaña del grupo.

- **Riesgo**: volatilidad histórica anualizada, drawdown máximo, **Value at Risk** y **Conditional VaR** a tu confianza. La cola más allá del VaR se estima de tres maneras (normal, Cornish-Fisher, un ajuste Generalized Pareto de las peores pérdidas). Una tabla lista los peores drawdowns con su profundidad, fechas y las barras que tardó en llegar al fondo y en recuperarse, ya que una sola cifra de drawdown máximo oculta cuánto tardó en llenarse el agujero.
- **Estadísticas**: qué tipo de serie es.
  - Distribución frente a una normal de la misma media y volatilidad: asimetría, curtosis en exceso, un gráfico QQ.
  - Dependencia serial: autocorrelación de los rendimientos y de los rendimientos absolutos, con p-valores de Ljung-Box. Los rendimientos rara vez muestran alguna, los rendimientos absolutos normalmente sí: eso es el volatility clustering.
  - Tendencia o reversión a la media: Hurst (R/S y DFA), ratios de varianza por horizonte y la semivida del precio.
  - Estacionariedad: ADF y KPSS, leídos juntos.
  - Si el ratio de Sharpe se distingue de la suerte: t-stat, Sharpe probabilístico, longitud mínima del historial.
- **Volatilidad**:
  - Cinco estimadores sobre las mismas barras. Close-to-close usa solo los cierres; Parkinson, Garman-Klass, Rogers-Satchell y Yang-Zhang también leen el rango de la barra.
  - Sus trayectorias móviles.
  - Un **cono de volatilidad** que dice si la lectura de hoy es alta o baja para su horizonte.
  - Una previsión **GARCH(1,1)** con su persistencia y semivida del shock.
- **Regímenes**:
  - Un modelo oculto de Markov gaussiano divide los rendimientos en 2 a 4 estados, el más calmado primero, y sombrea el gráfico de precios por el estado más probable.
  - Rendimiento, volatilidad, tiempo pasado y permanencia típica de cada estado.
  - Las probabilidades de transición, y en qué estado es más probable que esté ahora el mercado.
- **Eventos**: elige una condición (gap, cierre grande, cruce de SMA o RSI, nuevo máximo o mínimo de N barras, racha, pico de volumen) y mira qué hizo el mercado después.
  - Rendimientos futuros a varios horizontes frente a la base incondicional sobre las mismas barras, con un p-valor por horizonte.
  - La trayectoria media alrededor del evento.
- **Estacionalidad**:
  - Un heatmap mes × día de la semana del rendimiento medio, la volatilidad, el rango de barra o el volumen, más tiras por mes, día de la semana y (solo intradía) hora.
  - Cada celda muestra su recuento de muestras y win rate. El reloj horario es **UTC**.

### Multiactivo

Dos o más datasets con el mismo timeframe.

- **Portfolio**: matriz de correlación, **frontera eficiente** (una nube de asignaciones aleatorias; haz clic en el punto de máximo Sharpe o mínima volatilidad para leer sus pesos) y **risk parity**.
- **Pares**:
  - Cointegración (Engle-Granger, y Johansen en ambas direcciones) y el spread con su ratio de cobertura, z-score y semivida.
  - Correlación y beta móviles.
  - Correlación lead-lag y causalidad de Granger, para ver si una serie se mueve primero.
- **Cesta**:
  - **PCA**: cuántas apuestas independientes contiene realmente la cesta.
  - Un **dendrograma** de correlación: quién se mueve junto.
  - Una asignación de **hierarchical risk parity**.
  - Una tabla de fuerza relativa a 1, 3, 6 y 12 meses.
  - Un stress test que mantiene una ponderación a través de cada crisis pasada que cubren los datos (2008, 2020, 2022 y otras).
- **Regresión**:
  - Los rendimientos de un activo sobre uno o más datasets de factores (un índice, bonos, oro, un sector).
  - Alfa con su t-stat, la beta de cada factor, R², tracking error e information ratio.
  - Captura al alza/a la baja y una beta móvil.

Mezclar clases de activos está bien, incluso con proveedores distintos: las barras se emparejan por el **periodo** al que pertenecen, no por el timestamp con el que las marcó el proveedor. Una vela diaria crypto abre a las 00:00 UTC y una de acciones de EE. UU. al inicio de la sesión de Nueva York, y ambas son el mismo día. De ahí se siguen dos cosas, y el panel dice cuál se aplicó:

- Una cesta que mezcla un mercado 24/7 con uno de horario bursátil se mide **semanalmente**. Alineado a diario, el movimiento del fin de semana del activo continuo caería en la misma fila que el lunes del otro y subestimaría cuánto se mueven realmente juntos.
- La anualización se **cuenta sobre el reloj** en lugar de asumirse: los mismos datasets diarios son 252 periodos al año en un exchange y 365 en un mercado 24/7.

Los datasets intradía son la excepción: las barras de 4h ancladas a una sesión de trading y las ancladas al reloj están separadas 90 minutos, así que una cesta intradía de proveedores mixtos se rechaza en lugar de aproximarse. Usa datasets diarios, o un solo proveedor para toda la cesta.

### Estrategia

Ejecuciones de backtest guardadas. Cada ejecución se reproduce en el servidor para regenerar sus operaciones exactas.

- **Monte Carlo**: remuestrea las operaciones de una ejecución miles de veces (una a una, o en bloques para mantener juntas las rachas).
  - **Bandas de percentiles** sobre la trayectoria de equity, el equity final y el drawdown máximo.
  - La probabilidad de terminar en pérdida.
  - Un **riesgo de ruina**: el porcentaje de trayectorias cuyo equity llegó alguna vez a un umbral que fijas.
  - La curva de equity real dibujada encima.
- **Operaciones**: lo que valen las operaciones por unidad de riesgo.
  - Expectancy en divisa y en **R**, la distribución de múltiplos R y **SQN** (sobre un máximo de 100 operaciones, con la graduación de Van Tharp).
  - El scatter **MAE/MFE**: cuánto calor soportaron las ganadoras, hasta dónde corrieron antes las perdedoras.
  - 1R es el stop cuando la ejecución tiene un stop porcentual, y en caso contrario la pérdida media, y la página dice cuál. Las ejecuciones de cuadrícula y DCA no registran MAE/MFE, así que el scatter se omite para ellas.
- **Comparar**: de 2 a 20 ejecuciones en sus fechas comunes.
  - Curvas de equity rebasadas, una tabla de rentabilidad, volatilidad, Sharpe y drawdown, y la correlación de sus rendimientos.
  - El **Sharpe deflactado** de la mejor ejecución, contando las demás como las pruebas entre las que fue elegida.
  - La **probabilidad de overfitting del backtest** (PBO, por validación cruzada combinatoriamente simétrica sobre 8 a 16 bloques). Una PBO superior al 50 % significa que el ganador in-sample normalmente cae en la mitad inferior fuera de muestra.

### Sizing

- **Tamaño de posición**: a partir de tu stack, entrada, stop y riesgo (porcentaje o fijo), el **tamaño, nocional, margen, exposición y reward:risk**. Puede **sugerir stops** a partir de un dataset (volatilidad, ATR, swing) y rellenar la entrada con el último cierre.
- **Kelly**: la fracción de Kelly a partir del win rate y el payoff, con medio y cuarto de Kelly. El Kelly completo maximiza el crecimiento a largo plazo pero oscila mucho; la mayoría de traders dimensionan a medio o cuarto.
- **Vol targeting**:
  - Mantén volatilidad objetivo ÷ volatilidad estimada del activo, con la estimación móvil o EWMA, limitada a un apalancamiento máximo.
  - Cada barra se dimensiona con la estimación conocida antes de ella, así que no hay look-ahead.
  - Muestra el peso y las unidades a mantener ahora para tu equity, y el track escalado frente a mantener el activo plano.
- **Riesgo de ruina**: la probabilidad de que un win rate, un payoff y un riesgo por operación alcancen un drawdown dado, con un importe fijo o una fracción fija arriesgada por operación. Tres respuestas:
  - Las formas cerradas: Vince, para un importe fijo; la cota de Cramér-Lundberg, para cualquiera de los dos dimensionamientos.
  - Una simulación sobre el número de operaciones que fijes, con su error estándar y la curva de ruina por número de operaciones.

### Calculadoras

- **Opciones**: precio y greeks de Black-Scholes-Merton (vega y rho por punto, theta por día), un árbol binomial para ejercicio americano con la prima de ejercicio anticipado, y la **volatilidad implícita** de un precio cotizado.
- **Base de futuros**: a partir de un precio spot y uno de futuros, la base, el carry que implica por año, el repo implícito, el valor justo a tu tipo y rendimiento, y el roll yield al siguiente contrato.
- **Capitalización**:
  - A dónde llevan un capital y una rentabilidad por periodo, con aportaciones.
  - La rentabilidad necesaria para alcanzar un objetivo, y cuántos periodos lleva.
  - La ganancia necesaria para remontar un drawdown.
- **Test de Sharpe**: para un Sharpe citado sin sus datos.
  - ¿Se distingue de cero, o de un benchmark?
  - ¿Qué longitud de historial necesita?
  - ¿Qué queda de él una vez contabilizado el número de estrategias probadas (Sharpe deflactado, con asimetría y curtosis)?

### Derivados

Estos leen directamente del proveedor en lugar de un dataset almacenado, así que necesitan un connector de **Interactive Brokers** o **Massive** concedido a Cuant.

Una ejecución son decenas de peticiones al proveedor, marcadas por el ritmo del proveedor. La página muestra las peticiones hechas sobre las planificadas y lo que se está obteniendo. Lo obtenido se conserva seis horas, así que cambiar un tipo o una regla de roll recalcula sin volver a preguntar al proveedor.

- **Curva de futuros**: los contratos con vencimiento de un producto (`ES@CME` en Interactive Brokers, `ES` en Massive), expirados incluidos.
  - La **estructura temporal** en la última sesión terminada.
  - El **roll yield** entre el contrato frontal y el siguiente a lo largo del tiempo.
  - Una serie continua de mantener el frontal y hacer roll, ajustada hacia atrás por ratio para que termine en el precio de hoy, junto a la empalmada que salta en cada roll.
  - El roll es una regla de calendario: el frontal es el contrato más cercano con más de *N* días restantes.
  - Con un ticker spot (por ejemplo `SPX` como índice), añade la base, el carry `ln(F/S)` por año, el repo implícito y el desajuste frente al valor justo al tipo y rendimiento que introduzcas.
  - Las curvas de Massive usan el precio de liquidación de cada sesión.
- **Superficie IV**: la cadena de opciones de un subyacente.
  - Unos cuantos vencimientos repartidos entre los días mínimo y máximo que fijes, strikes out-of-the-money a cada lado, cada precio convertido en una volatilidad implícita de Black-Scholes-Merton.
  - Sonrisas por vencimiento, la **estructura temporal ATM**, **risk reversal** y **butterfly** de 25 delta, y una comprobación de que la varianza total ATM nunca cae de un vencimiento al siguiente.
  - Interactive Brokers valora cada opción en el último punto medio horario, tomado la misma hora que el subyacente, así que no hace falta suscripción de datos de mercado de opciones. Massive valora cada una al cierre de la sesión.
  - La página te dice el número de peticiones antes de empezar: con una clave gratuita de Massive (5 por minuto) una cadena tarda varios minutos.
- **Implícita frente a realizada** (solo Interactive Brokers): la volatilidad implícita a 30 días del subyacente, hasta diez años atrás, frente a la volatilidad close-to-close antes y después de cada día.
  - La **prima de volatilidad**: IV menos la volatilidad que siguió.
  - **IV rank** y **percentil** sobre un lookback que eliges.
  - Lo bien que la IV pronosticó la volatilidad realizada (una regresión de la realizada posterior sobre la IV).
  - La correlación de los cambios de IV con los movimientos de precio.

## Opciones {#options}

*Lea la cadena de opciones de un subyacente, construya una estrategia y vea lo que puede ganar y lo que inmoviliza.* Solo para análisis: OpenTraderWorld no envía órdenes de opciones y las rechaza en todas las cuentas. Una posición abierta en opciones aún puede cerrarse desde el libro del bróker.

### Fuentes

Las cadenas provienen de un conector de datos con acceso concedido a Opciones: **Interactive Brokers**, **Massive** o **Alpaca**. Una clave gratuita de Alpaca lee el feed indicativo: las operaciones llegan con 15 minutos de retraso y bid y ask son cotizaciones modificadas, algo que la página indica. En un plan de pago, fije el Market data feed del conector en `sip` para obtener cotizaciones OPRA. Alpaca no tiene opciones sobre índices y clasifica los ETF como Acciones.

### Cadena

Elija una fuente y un subyacente, y después los vencimientos y strikes que cargar. Una llamada lee como máximo 8 vencimientos y 400 contratos. Haga clic en un contrato para ver su cotización, valor, griegas junto a las del proveedor, y payoff. **Columnas** (el engranaje) elige y ordena las columnas de la cadena. Junto al subyacente, *Abrir en el gráfico*, *Añadir a watchlist* y *Descargar* (su historial, en Datos históricos) actúan sobre él sin salir de la página.

Las opciones sobre acciones y ETF se valoran como **americanas**, con ejercicio anticipado; las opciones sobre índices como **europeas**. Una IV en blanco no es un dato que falta: la cotización está en o por debajo de lo que paga ejercer ahora mismo, así que ninguna volatilidad puede explicarla.

### Dividendos

La cadena se valora con los **dividendos en efectivo** de su proveedor de dividendos de Fundamentals: los anunciados, y después el patrón de la acción proyectado hacia delante y marcado como proyectado. Desmarque *Valorar con dividendos en efectivo* para introducir una rentabilidad.

### Constructor

Parta de una plantilla del manual, de la cadena o a mano. **Estrategias guardadas** conserva las patas con un nombre y notas: vuelva a cargar una, duplíquela, elimínela o añádala a la comparación (*Comparar*) para dibujar su payoff sobre el actual. El payoff muestra la posición al vencimiento, en una fecha que elija y a lo largo del camino hasta el vencimiento. Las patas con distintos vencimientos se leen en el primer vencimiento, y las posteriores se valoran con el modelo, así que sus extremos son estimaciones.

- **Desplazamiento de IV** mueve la volatilidad de todas las patas en la misma cantidad.
- **Sticky strike** mantiene la volatilidad de cada strike cuando se mueve el spot. **Sticky delta** la desplaza a lo largo de la sonrisa de la cadena cargada.
- **Poder de compra** es una estimación Reg T basada en la estrategia. Su bróker puede pedir más, y el margen de cartera funciona de otra forma.
- **Asignación anticipada**: una opción americana vendida puede ser asignada cualquier día. El Constructor señala una Call vendida cuyo valor temporal es inferior al próximo dividendo, una Put vendida cuyo valor temporal es inferior al interés de su strike, y cualquier opción vendida in the money en su última semana. La comprobación lee el precio de cada pata, así que la ausencia de aviso no significa ausencia de riesgo.
- **Probabilidad de ganancia** es una estimación del modelo, no una probabilidad real. Los resultados reales suelen ser peores.
- **No se cuentan comisiones, tasas ni slippage**: ningún conector los publica.

### Volatilidad

Los paneles de superficie de IV e historial de IV de Quant Tools. Usan Black-Scholes, así que sus IV pueden diferir ligeramente de las de la cadena.

## Scanner {#scanner}

El Scanner vigila una lista de instrumentos en cada barra cerrada y te avisa cuando se cumplen tus condiciones. Nunca coloca una orden: una coincidencia enlaza con el gráfico. Requiere Datos históricos, lee a través de los [connectors de datos](/es/config/connectors) concedidos al Scanner y notifica en los [canales](/es/config/settings#notifications) que se le han concedido.

### Elementos y colmenas

- Un **elemento** es un instrumento en un connector con un timeframe. Añade elementos desde la búsqueda de símbolos, o importa una lista de gráficos o una watchlist.
- Un símbolo de watchlist solo se añade si encaja de forma exacta en exactamente un connector concedido al Scanner. Los demás se listan con el motivo, para añadirlos desde la búsqueda.
- Una **colmena** agrupa elementos, y un elemento puede estar en varias. Un elemento toma el color de su primera colmena, salvo que tenga uno propio.
- Una colmena admite hasta 200 elementos por defecto (de 1 a 2000, se ajusta en la pestaña Colmenas). Cada elemento se lee una vez por barra, así que una colmena grande supone muchas lecturas.

### Señales

Una señal es una condición reutilizable, construida de una de cuatro maneras:

- **Señal**: condiciones sobre precios e indicadores, las mismas que usan los backtests y las alertas del gráfico, plots de Pine Script de tu biblioteca incluidos. Una señal que lee un script se evalúa sobre las últimas 400 barras cerradas.
- **Evento**: movimiento desde la apertura (de la sesión, o del día en una zona horaria), movimiento en un número de barras, nuevo máximo, nuevo mínimo, gap, pico de volumen, expansión de rango. Un umbral se dispara en la barra que lo cruza, no en cada barra posterior. Una ventana que empieza a mitad de sesión no conoce la apertura, así que se queda en silencio.
- **Patrón**: envolvente, pin bar, inside bar, outside bar, doji, martillo, estrella fugaz, reversión de tres barras, ruptura, consolidación, máximos y mínimos crecientes, máximos y mínimos decrecientes. La regla exacta de cada uno se muestra a su lado.
- **Hora**: sesiones de mercado, días de la semana, una ventana desde/hasta o una hora exacta, en una zona horaria. Sola es un horario; con otras señales, las condiciona. Una barra cuenta a la hora en que cerró.

**Probar** ejecuta una señal sobre las barras almacenadas de un elemento y dice en cuántas se cumplió.

### Alertas

Una alerta escanea un elemento o una colmena con una o varias señales, y todas las señales deben cumplirse en la misma barra cerrada. Para un O, crea dos alertas.

- **Notificar**: un resumen por ejecución, o un mensaje por coincidencia. Una **espera** bloquea una segunda coincidencia en el mismo elemento durante ese número de minutos.
- **Canales**: si no eliges ninguno, se usan todos los canales concedidos al Scanner. La notificación dentro de la app llega siempre.
- **Ejecutar ahora** escanea de inmediato la última barra cerrada de cada elemento. Las nuevas coincidencias se registran y se envían a los canales de la alerta, aunque esté desactivada. La espera se aplica, y el escaneo programado no las repite.
- Una coincidencia se registra una vez por alerta, elemento y barra, se conserva 90 días y aparece en **Coincidencias** con sus valores y un enlace al gráfico.
- Un problema (colmena eliminada, colmena por encima de su límite, un elemento que no se puede leer) se muestra en la alerta y se notifica una vez, y una vez más cuando se resuelve.

El escaneo se ejecuta cada minuto. Un elemento solo se lee cuando ha cerrado una barra nueva desde la última vista: desde su dataset almacenado cuando está al día, si no con una pequeña petición a través de su connector.

### Tablero

El **Tablero** contiene tableros con nombre, mostrados como pestañas, y solo se carga el abierto. Un tablero es un conjunto de vistas, y una vista muestra una colmena como **cuadrícula**, **panal** o pequeños gráficos de **líneas** (los primeros 48 elementos).

- **Colorear por**: variación en la barra, variación desde la apertura, volumen frente a su media, antigüedad de la última coincidencia, o si una señal está encendida.
- **Ordenar por** ordena los elementos, y **Solo coincidencias** oculta los que no han tenido ninguna.
- **En vivo** sigue el precio en vivo mientras la página está abierta, hasta 100 elementos por tablero. Por encima de eso, y para los elementos cuyo connector no puede emitir en vivo, los valores se quedan en la última barra cerrada y el tablero lo indica.

En [modo demo](/es/guide/demo), las alertas y los ajustes son de solo lectura, el modo en vivo está desactivado y los elementos se limitan a datasets almacenados.

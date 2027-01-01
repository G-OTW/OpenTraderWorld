# Gráficos {#histviz}

Muestra en un gráfico cualquier instrumento que sirvan tus [connectors](/es/config/connectors), descargado o no. Las barras ya guardadas se leen de tu base de datos y solo se obtienen las que faltan. No se guarda nada si no lo pides.

Gráficos requiere que el módulo [Datos históricos](/es/modules/market-data#histdata) esté instalado.

## Encontrar un instrumento

Haz clic en el **símbolo de la esquina superior izquierda de un gráfico**. Una sola búsqueda cubre todos los connectors concedidos a Gráficos, y cada resultado indica el suyo. Puedes filtrar por tipo de activo y marcar o desmarcar connectors en la misma ventana. Sin búsqueda, muestra tus instrumentos recientes y guardados.

- **Abrir un archivo en el gráfico** (el botón de subida) muestra un archivo de barras mediante el formulario de [importación](/es/modules/market-data#import). Dura lo que la sesión, salvo que marques *Guardar en Datos históricos*.
- **Futuros en Interactive Brokers**: la **serie continua** (`MNQ@CME`) aparece antes que los vencimientos con fecha. En un contrato con fecha, las barras anteriores a que fuera el vencimiento principal vienen de la serie continua, desplazadas por la diferencia de precio entre ambos. El gráfico marca dónde terminan (*Continuo*).

## Espacios de trabajo {#workspaces}

Un espacio de trabajo es una cuadrícula de gráficos, de 1x1 a 3x4. Elige filas y columnas en la barra de herramientas, arrastra los separadores para cambiar el tamaño, maximiza un gráfico o usa **Organizar** para intercambiar dos. Cada gráfico tiene su instrumento, timeframe, tipo e indicadores.

- **Guardar** es manual: *Guardar* (<kbd>Ctrl/⌘+S</kbd>), *Guardar como nuevo espacio de trabajo* y *Volver al último guardado*. Se te avisa antes de salir con cambios sin guardar.
- **Sincronizar cruz**: *Desactivado*, *Vertical* (tiempo), *Horizontal* (precio) o *Ambas*.
- **Grupos vinculados**: da el mismo color a varios gráficos con su botón de vínculo y comparten el símbolo y la cruz, y también el periodo visible si están en el mismo timeframe.
- **Relojes**: *Añadir una zona horaria*, desde el reloj de la barra inferior.

## La lista de instrumentos {#rail}

La lista de la izquierda contiene dos tipos de listas. Haz clic en una fila para abrirla en el gráfico activo, o arrástrala a otro.

- **Listas del gráfico**, creadas con `+`, y tus instrumentos **Recientes**.
- **Las listas del módulo Watchlists**, aquí de solo lectura. Al editar una se crea una copia como lista del gráfico. *Copiar esta lista en Listas de seguimiento* hace lo contrario. Una fila cotizada por un connector solo se muestra con ese mismo connector.

## Cargar historial

Un gráfico se abre con las **últimas 1500 barras**. El botón del borde izquierdo carga las anteriores, y no se pide nada más antiguo hasta que haces clic.

- **Timeframes**: el menú lista todos los que sirve el connector. Escribe otro (`7m`, `3D`) para crear uno personalizado. Haz clic derecho en uno, o pulsa <kbd>F</kbd> sobre él, para añadirlo a tus **Favoritos**.
- **Mercado cerrado**: un gráfico intradía muestra la última sesión.
- **Caché**: las barras cargadas se quedan en tu navegador, ver [Caché de gráficos](/es/config/settings#chart-cache).

## Streaming en vivo {#live}

El gráfico pasa a en vivo por sí solo cuando el connector lo permite. El control en vivo muestra el estado de la conexión y el retraso, e inicia o detiene el feed. Las barras en vivo no se guardan, salvo que el instrumento esté guardado: entonces las barras cerradas se añaden a su dataset.

- Los gráficos de una misma cuenta comparten una sola conexión con el proveedor.
- Si un proveedor tiene varios connectors, elige cuál usar en el control en vivo.
- Lo que emite cada proveedor está en [Streaming en vivo](/es/config/connectors#live-streaming).

### Feed en vivo por sondeo {#polled-live}

A los proveedores sin feed en vivo (Yahoo, EODHD, Alpha Vantage, OANDA, TradeStation, FOREX.com, fuentes HTTP personalizadas) se les piden sus últimas barras a intervalos fijos. El control en vivo muestra entonces *consultado cada 15 s*.

El intervalo es el ajuste del connector *Live poll interval (s)*: 15 por defecto, de 5 a 3600. Cada consulta es una petición por instrumento en pantalla y cuenta para el límite de peticiones del connector; agotado ese límite, el sondeo se pausa hasta que se restablece. La clave gratuita de Alpha Vantage permite 25 peticiones al día, así que dura unos minutos.

### Cuando el vivo no arranca

| Mensaje | Causa | Qué hacer |
|---|---|---|
| *Credenciales* / *Plan* | Credenciales incorrectas, o un plan sin datos en vivo (una clave gratuita de Massive solo descarga historial) | Corrige el connector y pulsa *Reintentar* |
| *Suscripción* | Tu cuenta no tiene datos en vivo de este instrumento (Alpaca gratuito cubre IEX, no SIP ni OPRA) | Añade la suscripción en el proveedor, o elige otro instrumento |
| *Símbolo* | El feed en vivo no conoce este símbolo | Comprueba el ticker |
| *Plaza ocupada* | Otro programa usa la única conexión en vivo de la cuenta | Ciérralo; el gráfico reintenta solo |
| *No admitido* | Este timeframe o tipo de activo no se emite | Elige un timeframe de los que lista el control |
| *Conector no autorizado para el gráfico* | Gráficos no puede usar este connector | Concédelo desde el enlace del mensaje |
| *Líneas de datos* casi agotadas | Interactive Brokers limita cuántos símbolos se emiten a la vez | Cierra un gráfico o detén un feed en vivo |
| *Conexión* | Se cortó la conexión | Nada, se reconecta sola |

## Tipos de gráfico y ajustes

- **Tipos**: velas, velas huecas, velas de volumen, barras OHLC, máximo-mínimo, columnas, línea, línea con marcadores, línea escalonada, área, área HLC, línea base, Heikin Ashi, Renko, range, line break, Kagi, point & figure.
- **Indicadores**: sobre el precio o en su propio panel. Oculta, ajusta o quita uno desde su línea en la cabecera del gráfico, que también muestra su valor bajo el cursor.
- **Moverse**: arrastra para desplazar, usa la rueda para el zoom. La barra de periodos bajo el gráfico va de `1D` a `All`.
- **Paneles**: arrastra un borde para cambiar el tamaño, haz doble clic en él para restablecerlo, y reordena con *Subir panel* y *Bajar panel*.
- **Las plantillas de gráfico** guardan indicadores y disposición con un nombre, para aplicarlos a otros gráficos.
- **Los precios muy pequeños** se escriben `0.0₅4549`: la cifra pequeña es el número de ceros.

El engranaje de cada gráfico abre sus ajustes, con *Aplicar a todos los gráficos*:

| Pestaña | Qué ajustas |
|---|---|
| *Símbolo*, *Escalas*, *Lienzo* | Colores, escala lineal o logarítmica, lado de la escala, cuadrícula, separadores de días, cierre anterior, cruz, tooltip, línea y etiqueta del último precio, cuenta atrás hasta el cierre de la barra, líneas bid y ask (gráficos en vivo, si el proveedor las emite) |
| *Trading* | Cómo se dibujan posiciones, órdenes y ejecuciones, ver [En el gráfico](/es/config/trading#en-el-grafico) |
| *Datos* | **Autoguardado de datos**: guarda cada instrumento la primera vez que lo abres. Desactivado por defecto |

## Comparar dos instrumentos

Añade un segundo instrumento a un gráfico y elige cómo leer los dos:

- **Cambio porcentual**: ambos parten de cero a la izquierda de la ventana.
- **Ratio**: el primero dividido entre el segundo, empezando en 100. Sube cuando el primero va mejor.

## Guardar el gráfico

- **Como imagen**: un PNG del gráfico tal como se ve.
- **Como página**: un archivo HTML con la imagen, las barras, el instrumento, el periodo y los indicadores. Se abre sin conexión. No se sube nada.

El tipo, los indicadores y los dibujos se guardan por instrumento en el servidor poco después de cada cambio. Reaparecen en cualquier gráfico, espacio de trabajo o navegador.

## Indicadores personalizados en el gráfico {#custom-indicators-on-the-chart}

La ventana de indicadores tiene cuatro pestañas: **Catálogo**, **Personalizado**, **Pine Script** y **Serie de datos**.

Los indicadores de **Personalizado** comparten biblioteca con [Backtest](/es/modules/market-data#strategies-and-custom-indicators). Crea uno aquí o elige uno existente, y decide si va sobre el precio o en su propio panel. Su fuente puede ser un precio, otro indicador, una fórmula o una [serie de datos](#data-series) (por ejemplo `@close / @cpi`). Para un cambio o una volatilidad calculados sobre una serie de datos, pon **Entre valores** en *Solo valores nuevos*. Eliminar un indicador de la biblioteca lo quita de todos los gráficos y plantillas.

**Pine Script**: pega un indicador v5 o v6.

- Necesita `//@version=5` o `6` e `indicator()`. `strategy()` y `library()` se rechazan.
- No admitido: `request.*`, `input.timeframe`, `input.symbol`, `ticker.*`, `matrix.*`, `map.*`, `strategy.*`. Un trazado que lo necesite es un error; en el resto se omite con un aviso.
- `alert()` y `alertcondition()` se omiten: crea una [alerta](#alerts) sobre el trazado.
- Cualquier trazado puede usarse como condición en un [backtest](/es/modules/market-data#backtest).

**Futuros**: el tamaño del tick, el valor del punto y la divisa se rellenan desde la base de datos de [QuantConnect Lean](https://github.com/QuantConnect/Lean) (Apache 2.0) cuando los dejas vacíos. Si un contrato cotiza en varias bolsas, pon la bolsa en el ticker (`ES@CME`). Los márgenes no se rellenan.

## Series de datos en el gráfico {#data-series}

La pestaña **Serie de datos** lista las series guardadas en [Fundamentales](/es/modules/fundamentals#macro): FRED, el BCE, una [fuente de valores](/es/modules/market-data#value-series) o un archivo importado. Una serie se dibuja en escalones, en su propio panel o sobre las velas: cada valor se mantiene hasta el siguiente.

**Situada en** fija dónde empieza un valor:

- **Publicación** (por defecto): el día en que se publicó, o el final de su periodo si la fuente no da fecha de publicación. El IPC de enero aparece en febrero.
- **Inicio del periodo**: el primer día de su periodo, es decir, antes de conocerse.

## Herramientas de dibujo

El carril a la izquierda del gráfico contiene: línea de tendencia, línea horizontal y vertical, rayo horizontal, canal paralelo, rectángulo, retroceso y extensión de Fibonacci, texto, globo de texto, posición larga y corta (entrada, objetivo, stop y R:R) y una medida (precio, porcentaje, barras, tiempo).

- Arrastra los manejadores para editar. El **imán** los ajusta a la apertura, máximo, mínimo o cierre de una barra.
- **Las plantillas de estilo** guardan un estilo para reutilizarlo. Una puede ser la predeterminada para los dibujos nuevos.
- <kbd>Ctrl/⌘+C</kbd> y <kbd>Ctrl/⌘+V</kbd> copian un dibujo, también a otro instrumento. <kbd>Ctrl/⌘+D</kbd> lo duplica. <kbd>Ctrl/⌘+Z</kbd> deshace el último dibujo u orden del backtest rápido.
- Un dibujo pertenece al instrumento: aparece en todos los timeframes y gráficos de ese símbolo.

### La lista de objetos

Lista todos los dibujos del instrumento, con su precio. Ahí puedes ocultarlos, bloquearlos, eliminarlos o reordenarlos; el orden decide cuál queda encima.

## Atajos IA {#ai-shortcuts}

Un atajo es un prompt que guardas una vez y ejecutas en cualquier gráfico. La respuesta del modelo se dibuja en el gráfico en lugar de escribirse como texto. Necesitas un proveedor configurado en el [módulo Agent](/es/modules/agent#anadir-un-proveedor).

Haz clic en el botón de destellos junto a **Indicadores** en la barra del gráfico, luego **Gestionar…** → **Nuevo atajo**.

| Campo | Qué hace |
|---|---|
| **Prompt** | Qué buscar, p. ej. *los soportes y resistencias clave de las últimas 200 barras*. |
| **Salida** | **Niveles**: precios, como líneas o rayos horizontales. **Puntos**: puntos en un momento y un precio. **Previsión**: velas después de la última barra, que son una suposición del modelo. **Dibujos**: solo las herramientas que marques (línea de tendencia, canal, rectángulo, Fibonacci, texto…). |
| **Barras enviadas** | De 10 a 5000, 200 por defecto. Si el gráfico tiene menos, el conjunto de datos guardado las completa. Más barras cuestan más tokens, y el proveedor devuelve un error si superan el límite del modelo. |
| **Enviar indicadores** | Envía también los valores de los indicadores visibles en el gráfico. Desactivado por defecto. |
| **Proveedor**, **Modelo** | Sin cambios, el proveedor del agente y su modelo por defecto. |
| **Habilidad** | Una de las habilidades del agente, o tu propio texto, añadida a las instrucciones. |
| **Razonamiento**, **Tokens máx.** | Cuánto piensa el modelo y cuánto puede escribir como máximo. El razonamiento cuenta como tokens de salida. |

Para ejecutar un atajo, abre el menú y haz clic en él. El menú muestra el tiempo transcurrido y un botón **Cancelar**; una ejecución se detiene sola a los 10 minutos. Después muestra la duración, los tokens y, si el proveedor lo indica, el coste.

- El resultado son dibujos normales: ocúltalos, bloquéalos o elimínalos uno a uno en la [lista de objetos](#la-lista-de-objetos). **Quitar dibujos IA** elimina los de este instrumento y deja los tuyos.
- Una segunda ejecución se suma a la primera, no la sustituye.
- Una respuesta dibuja como máximo 50 objetos, o 500 velas en una previsión.
- El modelo recibe tu prompt, la habilidad, el instrumento, las barras y los indicadores si los envías. No tiene herramientas, así que no puede leer tus otros módulos ni enviar una orden.
- *Answer cut at max tokens*: sube **Tokens máx.** o baja **Razonamiento**. Los tokens ya usados se facturan igualmente.
- Las llamadas se cuentan en **Ajustes → Tasa de API**, no en el **Consumo** del agente.

## Alertas {#alerts}

Una alerta vigila el instrumento y te avisa cuando se cumple su condición, en la app y en los [canales](/es/config/settings#notifications) que elijas (todos por defecto).

Crea una desde la ventana de alertas, desde una línea horizontal o desde el `+` de la escala de precios. El `+` de la escala de tiempo crea una alerta *a la hora*, que salta una vez a esa hora.

**Condición**: dos valores y cómo se encuentran. Un valor es un precio, volumen, un indicador, un trazado de Pine Script, una métrica o un número fijo.

| Condición | Salta cuando |
|---|---|
| *Cruza hacia arriba*, *cruza hacia abajo*, *cruza* | el primer valor atraviesa el segundo. No salta si ya lo ha superado |
| *Cierra por encima de*, *cierra por debajo de* | una barra cierra más allá del nivel, y de nuevo en cada barra que lo haga |

Ejemplos: *SMA 9 cruza hacia arriba SMA 21*, *cambio en 5 barras por encima del 3 %*, *volumen relativo (20) por encima de 2*.

**Dónde se vigila**:

| Modo | Funciona con la app cerrada | Lee |
|---|---|---|
| *En vivo, app abierta* (por defecto cuando el proveedor emite el instrumento) | No | el feed en vivo |
| *Segundo plano en vivo* | Sí | el feed en vivo. Usa uno de los streams del proveedor |
| *Segundo plano* | Sí | barras cerradas, así que puede saltar hasta una barra tarde |

- Un Pine Script se lee siempre al cierre de la barra. Un trazado que lee más allá de su barra se rechaza.
- Los indicadores se leen en el timeframe del gráfico.
- **Con qué frecuencia**: una vez, cada vez, una vez por cierre de barra, por tiempo de espera o por sesión de mercado. La fecha de caducidad es opcional.

**Todas las alertas** las lista para todos los instrumentos, con la última vez que saltó cada una y el motivo cuando alguna no puede funcionar. Ahí puedes editarlas, pausarlas, rearmarlas o eliminarlas. Las alertas activas también se marcan en las escalas; haz clic en una marca para abrirla.

### Operar desde una alerta {#trade-on-alert}

Marca *Send an order to a broker account when this alert fires* para abrir una posición, o para salir de la que tienes. El tamaño va en *Units*, *Amount* o *Risk*. La entrada, el stop loss y el take profit son distancias: *Amount*, *% of price*, *Ticks* o *ATR 14*.

Revisa la orden con **Preview** y ármala con **Arm**. Se envía una vez y espera a que la armes de nuevo. Los requisitos de la cuenta y los rechazos están en [Operar desde una alerta](/es/config/trading#trade-on-alert).

## Libro del broker {#broker-book}

Sincroniza una [cuenta de broker](/es/config/brokers) y el gráfico muestra una línea por cada posición abierta, a su precio medio, y por cada orden pendiente. Una posición sin precio medio no tiene línea.

Es de solo lectura y se actualiza cuando pulsas *Sincronizar*. Con el trading activado en la cuenta, también puedes mover, cancelar y cerrar desde el gráfico: ver [Operar desde el gráfico](/es/config/trading), que cubre el panel de órdenes, el [interruptor de emergencia](/es/config/trading#risk-limits) y las [guardas](/es/config/trading#guards).

**Marcadores de entrada y salida** (ajustes del gráfico, pestaña *Trading*, desactivado por defecto) muestra tus ejecuciones de los últimos 30 días, 7 en Interactive Brokers.

## Backtest rápido

Opera un gráfico a mano, sin enviar ninguna orden. Actívalo con el botón del rayo y **haz clic en el gráfico para abrir una posición y otra vez para cerrarla**. Mantén pulsado para elegir el lado y el tamaño, y haz clic en la flecha de un marcador para invertirlo.

- La sesión abarca todos los gráficos del espacio de trabajo, y sus cifras son el total.
- El tamaño va en unidades, contratos (por el valor del punto) o nocional.
- La barra bajo el espacio de trabajo muestra el resultado, **Deshacer** y **Reiniciar**. Despliégala para ver las pestañas **Operaciones**, **Estadísticas** y **Rendimiento**.
- R se mide sobre la peor pérdida latente de cada operación, ya que no hay stop.
- La sesión dura hasta que la cierras o sales de la página. Nunca se añade al [Trading Journal](/es/modules/journal).

El botón **Backtest** abre el instrumento en [Backtest](/es/modules/market-data#backtest), y antes lo guarda si hace falta.

## Cuando faltan datos

Un aviso sobre el gráfico indica el motivo. Las barras que llegaron siguen en pantalla.

| Motivo | Qué pasó |
|---|---|
| **auth** | La credencial del connector falta o fue rechazada. |
| **quota** | El connector alcanzó su propio [límite de peticiones](/es/config/connectors#request-limits). |
| **rate_limit** | El proveedor frenó la petición. |
| **symbol** | El proveedor no conoce este ticker. |
| **depth** | El proveedor no sirve historial tan antiguo en este timeframe. |
| **empty** | No hay barras en esta ventana. |
| **history_start** | No hay barras anteriores: el historial del proveedor empieza aquí. |
| **provider** | Cualquier otra respuesta del proveedor. |

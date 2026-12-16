# Trading Journal

Registra cada operación, en cualquier divisa, y obtén estadísticas de rendimiento honestas: curva de equity, win rate, expectancy, profit factor, drawdown, Sharpe y más. El journal está organizado en once pestañas: **Desglose**, **Análisis**, **Calendario PnL**, **Operaciones**, **Laboratorio de escenarios**, **Estrategias y capital**, **Etiquetas**, **Plantillas**, **Comisiones y divisa**, **Importar**, **Tareas pendientes**.

## Categorías

Las operaciones viven en **categorías**: carpetas como *Scalping crypto* o *Acciones a largo plazo*, cada una con su propio color, capital y estadísticas. Créalas con **+** junto a **Categorías** en la barra lateral, visible en Desglose, Análisis, Calendario PnL, Operaciones y What-if lab; arrastra para reordenar. Eliminar una categoría elimina sus operaciones. La categoría **por defecto** no se puede eliminar.

## Configurar el capital

En **Estrategias y capital**, da a cada categoría un **stack inicial** y registra **reposiciones** y **retiradas** a lo largo del tiempo. Es contra esto contra lo que se calculan la rentabilidad, la curva de equity y el drawdown; sin ello sigues obteniendo PnL, pero no rentabilidades.

También puedes nombrar **estrategias** con sus nombres de señal (p. ej. *Breakout, Pullback*). Etiqueta las operaciones con una estrategia/señal y la pestaña Desglose puede filtrar por ellas: así descubres qué setups realmente pagan.

## Plantillas

Las plantillas dirigen el formulario de operación. Existe una **operación estándar** predefinida; crea las tuyas por mercado o estilo:

- Los **campos reservados** (lado, precios, cantidad, comisiones, apalancamiento, multiplicador, divisa, tipo de unidad…) alimentan las estadísticas de rendimiento.
- Los **campos personalizados** (texto, números, listas de opciones…) son libres: nota del setup, condición de mercado, lo que sigas.
- Una plantilla puede definir una **tabla de comisiones predeterminada**, preseleccionada al registrar desde ella (sustituible por operación).

## Registrar operaciones

Desde la pestaña Operaciones, elige una plantilla (o la *Rápida*, que muestra todos los campos) y rellena el formulario. Dos niveles:

- **Simple**: una entrada, una salida (o deja la salida vacía para una posición abierta).
- **Avanzado**: entradas y salidas escalonadas con varios **tramos de entrada y salida** (cada uno con su precio, cantidad, comisiones, señal), más **brackets SL/TP**. Cuando un bracket se activa, márcalo y se pliega en un tramo de salida.

El formulario previsualiza la entrada media, el PnL neto y la cantidad abierta mientras escribes. Puedes adjuntar hasta dos imágenes (capturas de gráficos), elegir apalancamiento y multiplicador de contrato para derivados, y escribir tu propio feedback sobre la operación.

**El PnL se calcula al leer** y maneja posiciones parcialmente abiertas. La base de coste se elige por operación en el formulario Avanzado, **coste medio ponderado** (predeterminado) o **FIFO** (útil para exportación fiscal), y la elección se aplica de verdad, tanto en las estadísticas como en la vista previa del PnL en vivo del formulario.

## Comisiones

En **Comisiones y divisa**, guarda **tablas de comisiones**: fijas o porcentuales, cobradas por lote, unidad, contrato u operación (p. ej. *Acciones IBKR: 0,05 % por operación*). Seleccionar una tabla en una operación calcula la comisión automáticamente; una comisión introducida a mano siempre prevalece.

## Multidivisa y FX

Las operaciones conservan la divisa en la que las introdujiste. El selector **Visualización** de la cabecera de Desglose, Análisis, Calendario PnL, Operaciones y Laboratorio de escenarios elige la divisa a la que se convierten, con un feed FX diario que rellena los tipos automáticamente cada día hábil, arrastrando los tipos durante fines de semana y festivos. **Divisa de visualización** en **Comisiones y divisa** fija la misma elección.

Un tipo se busca en este orden:

1. La fuente en línea (tipos de referencia del BCE, con una fuente de respaldo de los últimos tipos para hoy y ayer), que cubre las divisas principales.
2. Una serie diaria almacenada en [Datos históricos](/es/modules/market-data#histdata), para las divisas que la fuente en línea no cotiza (USDT, USDC). Por defecto se prueban los pares habituales. Cuando fallan, **Nombrar el mercado** en **Tareas pendientes** toma una serie ya descargada, o un connector y el par tal como lo escribe ese venue (Binance: `USDTUSD`), y ese mercado se usa en su lugar en todas las fechas. **Descargar una serie** obtiene una cuando aún no hay nada almacenado.
3. Un tipo que escribes a mano.

Si ninguna fuente puede valorar una fecha, esas operaciones se **excluyen de los totales convertidos** y aparecen en **Tareas pendientes**, donde introduces a mano los tipos basados en USD que faltan (1 USD = … de esa divisa) y las operaciones vuelven a contar. Un tipo escrito a mano siempre prevalece.

**Tareas pendientes** también lista los instrumentos que una [sincronización con el broker](#pull-from-a-broker) retuvo, para que los respondas.

## Desglose (tus estadísticas)

Por categoría o en conjunto, filtrable por rango de fechas, ticker, lado, clase de activo, estrategia, señal y etiqueta. La barra de filtros se comparte con Análisis, así que un ámbito definido en una pantalla es el ámbito de la otra, y la lista de tickers ofrece los símbolos que el journal realmente contiene:

- **Detalles**: en una categoría, un banner plegable en la parte superior contiene una descripción editable (su tesis, sus reglas, su alcance).
- **Curva de equity** en la divisa de visualización o en porcentaje del capital, con botones de periodo **7D**, **1M**, **6M** y **1A** (vuelve a hacer clic en el activo para ver todo el histórico).
- Capital invertido · Equity actual · PnL realizado · Rentabilidad · Win rate · Operaciones (cerradas/abiertas) · Expectancy · Profit factor · Ganancia media / Pérdida media · Mejor / Peor operación · Drawdown máximo · Sharpe y Sortino · Comisiones totales · Margen máximo · Rentabilidad sobre margen.
- **Sharpe y Sortino** se calculan sobre rentabilidades diarias frente al equity arrastrado a cada día, anualizados, con la misma definición que usa Análisis, así que las dos pantallas coinciden.

## Análisis (leer el libro)

Todo el libro en diez pestañas, sobre los mismos filtros que el Desglose:

- **Resumen**: expectancy en **R** y R total (sobre las operaciones que llevan un stop planificado), riesgo por operación, Sharpe con Sortino a su lado, drawdown máximo con los días pasados por debajo del pico, días de trading ganados y perdidos, día medio, racha actual y mejor, y luego la **distribución de R** y el coste de tus errores etiquetados.
- **Distribuciones**: PnL neto por tiempo de tenencia, hora de entrada, día de la semana de entrada y tamaño de posición, y el recuento de operaciones por tramo de beneficio. Qué hora de tu día realmente paga.
- **Comportamiento**: lo que haces alrededor del edge, y lo que cuesta. Concentración del beneficio, tamaño tras una racha de pérdidas, ritmo tras una pérdida, cómo decae el día, y la operación tras una ganancia frente a la operación tras una pérdida. Consulta [Analítica de comportamiento](#behavior).
- **Datos de mercado**: las velas detrás de tus operaciones. MAE y MFE, eficiencia de salida, lo que se dejó sobre la mesa, distancia del stop en ATR, y resultados divididos por régimen de volatilidad y por tendencia en la entrada. Consulta [Enriquecimiento con datos de mercado](#market-data).
- **Riesgo abierto**: la única pestaña sobre el presente. Qué sigue en juego, dónde se concentra ese riesgo, y si cinco líneas abiertas son cinco apuestas o una. Consulta [Riesgo abierto](#open-risk).
- **Dispersión**: dos valores cualesquiera de la operación representados uno contra otro (fecha, número de operación, neto, PnL acumulado, rentabilidad sobre nocional, R, tiempo de tenencia, tamaño...), coloreados por resultado, lado, estrategia, ticker o clase de activo, con línea de tendencia y zoom.
- **Dispersión 3D**: tres valores de la operación en tres ejes, más la sesión de mercado de la entrada, en una caja que giras y amplías a mano. Muestra si dos variables solo importan juntas.
- **Rachas 3D**: cada racha ganadora y perdedora dibujada operación a operación, en dinero o en R, desde cero, para comparar directamente sus formas.
- **Desglose**: rendimiento agrupado por estrategia, símbolo, etiqueta, clase de activo o lado, con operaciones, win rate, neto, expectancy, R medio y profit factor por fila.
- **Comparar**: este día, semana, mes, trimestre, año o un rango personalizado frente al inmediatamente anterior, fila a fila (neto, operaciones, win rate, expectancy, R medio, profit factor, drawdown máximo, comisiones, días de trading), sobre una tira de los últimos doce periodos.

Las operaciones cerradas sin tipo FX para su fecha se cuentan en voz alta en lugar de descartarse en silencio.

## Analítica de comportamiento {#behavior}

Las estadísticas de rendimiento dicen lo que devolvió el libro. **Comportamiento** dice cómo llegaste ahí, y cuáles de tus hábitos lo pagaron. Las mismas operaciones cerradas que el resto de Análisis, la misma barra de filtros, sin configuración adicional y sin datos de mercado: lee las operaciones que ya registraste.

Cinco tarjetas, cada una responde una pregunta.

### De dónde viene el beneficio

El porcentaje del beneficio bruto hecho por tus cinco mejores operaciones, cuántas ganadoras hacen falta para hacer la mitad, y cómo queda la cuenta sin esas cinco. A su lado, un índice de concentración: 0 significa que cada ganadora paga más o menos lo mismo, 1 significa que una sola operación paga el año. La ganancia media frente a la mediana muestra el mismo sesgo desde otro ángulo, y una curva acumulada lo dibuja.

El número que hay que mirar es el neto sin las cinco mejores. Si es negativo, el edge descansa en valores atípicos que no puedes programar.

### Tamaño tras una racha de pérdidas

Nocional de entrada mediano agrupado por lo que vino antes de la operación: tras una ganancia, tras una pérdida, tras dos, tras tres o más. Cada fila lleva su recuento de operaciones, win rate, expectancy, R medio y neto, así que la escalada se valora, no solo se nota.

Subir el tamaño tras dos pérdidas es el hábito más caro que detecta un journal. Una fila plana aquí es la disciplina que la mayoría de libros pierde primero.

### Ritmo tras una pérdida

El intervalo mediano desde una salida hasta la siguiente entrada, comparado tras una ganancia y tras una pérdida. Una operación abierta en mucho menos que **tu propio** intervalo habitual justo después de una pérdida se cuenta como revenge trade, ya que un scalper y un swing trader no comparten reloj. Esas operaciones tienen su propia línea: cuántas, qué hicieron y qué promedian frente a todo lo demás.

También se comparan los días, un día con una pérdida frente a uno limpio, en número de operaciones.

### Cómo va el día

Resultado medio por el orden de la operación dentro de su día local: primera, segunda, tercera, cuarta y siguientes, con R medio por orden y lo que vale cada operación adicional del día. Muchos libros ganan su dinero antes de comer y lo devuelven después. Aquí es donde se ve.

### Tras una ganancia, tras una pérdida

La operación que **sigue** a un resultado, nunca el resultado en sí. Operaciones, win rate, expectancy, R medio, tamaño mediano, riesgo medio, tenencia mediana e intervalo mediano, lado a lado, con las tres diferencias que importan (expectancy, tamaño, tenencia) destacadas debajo.

::: tip Las afirmaciones tienen un umbral mínimo
La frase en la parte superior de una tarjeta solo se escribe por encima de un **umbral de muestra** (veinte operaciones cerradas en el ámbito, ocho a cada lado de una comparación) **y** un umbral de efecto. Por debajo de cualquiera de los dos, las tarjetas se dibujan igualmente y se etiquetan como un primer vistazo. Tres operaciones no pueden mostrar un hábito.
:::

## Enriquecimiento con datos de mercado {#market-data}

El registro de operaciones conoce tu entrada, tu salida y tu stop. No sabe adónde fue el precio mientras estabas dentro, y ahí está la mayoría de las respuestas útiles: si tus stops están dentro del ruido, cuánto de cada movimiento te quedaste realmente y en qué condiciones de mercado funciona la estrategia.

La pestaña **Datos de mercado** carga las velas detrás de tus propias operaciones y las mide.

### Configúralo una vez

Abre **Fuentes** en la pestaña:

- **Tamaño de vela**: *Automático* elige el timeframe más grueso que aún deja unas veinte velas dentro de una posición típica, leído de tu propio tiempo de tenencia mediano. Fija uno si prefieres decidir tú.
- **Obtención**: *Desactivada* mide solo lo ya almacenado, *Bajo demanda* descarga cuando haces clic, *Automática* encola por sí sola la ventana que falta de una operación nueva y te avisa cuando llega.
- **Fuente por tipo de activo**: acciones, ETF, crypto, forex y futuros eligen cada uno un [connector de datos](/es/config/connectors) concedido al journal, o *Automático*, que toma el primer connector concedido que sirva ese tipo.

No se descarga nada a tus espaldas, y las descargas son jobs normales de [Datos históricos](/es/modules/market-data#histdata): misma cola, misma contabilidad de cuota, misma lista de jobs.

### Descubrir, descargar, medir

Tres botones, en ese orden.

- **Descubrir** lee lo que necesitan las operaciones filtradas frente a lo que ya almacenas, y no escribe nada. Por instrumento obtienes las operaciones en el ámbito, las barras almacenadas, las ventanas que faltan y un estado: *listo*, *parcial*, *falta*, *sin fuente*, *no admitido*, *contrato necesario*, *sin fechas*.
- **Descargar lo que falta** encola esas ventanas y sigue el lote. Solo se piden los huecos, y un hueco se pide a partir de las barras en lugar de adivinarlo por un intervalo: una serie diaria de acciones carece de cada fin de semana, una serie crypto 24/7 nunca, así que ningún ancho de hueco sirve para ambas.
- **Medir** recorre cada operación contra sus barras y almacena el resultado.

Medir es **incremental**. Una medición almacenada se rehace cuando se editó la operación, cuando llegaron velas nuevas o cuando cambió el grano. *Volver a medir todo* fuerza todo el ámbito, para cuando cambias el tamaño de vela y quieres todas las operaciones en igualdad de condiciones.

### Nombrar un contrato de futuros

Una acción se llama igual en todas partes. Un contrato de futuros no, y el ticker de tu journal suele nombrar la raíz que operas y no el contrato que sirve tu proveedor de datos.

Por eso el journal pregunta una vez, en lugar de adivinar. Un instrumento que lo necesita muestra *contrato necesario*, y **Nombrar el contrato** toma el símbolo tal como lo escribe tu fuente: `MNQU6` (lo que muestra TWS y lo que copias), o la raíz con su mes de contrato, `MNQ.202609`, o `MNQ.202609@CME` cuando la raíz cotiza en varios exchanges. Todo lo posterior usa ese símbolo.

Las opciones se informan como **no admitidas** en lugar de emparejarse con su subyacente. Medir una operación de opciones contra las velas de la acción produciría números que parecen correctos y no significan nada.

### Qué obtienes

- **Excursiones**: MAE y MFE medios, en dinero y en unidades del riesgo planificado, con el tiempo mediano desde la entrada hasta cada uno.
- **Eficiencia de salida**: el porcentaje del mejor movimiento que realmente conservaste, y lo que se dejó sobre la mesa en todas las operaciones medidas.
- **¿Son los stops demasiado ajustados?**: distancia mediana del stop en ATR en la entrada, cuántos stops están por debajo de un ATR, y cuántas *ganadoras* pasaron antes del 80 % de su riesgo. Un stop dentro del ruido es un stop que el mercado se lleva de camino a tu objetivo.
- **¿Están los objetivos demasiado cerca?**: ganadoras que conservaron menos de la mitad del movimiento ofrecido, y lo que se mostraba en el mejor punto frente a lo que llegó a casa.
- **Cuánto hay que aguantar antes de que funcione**: el peor punto de cada operación agrupado en R, de 0 a 0,25R hasta más de 1,5R. Esto te dice dónde corresponde un stop.
- **Por régimen de volatilidad** y **por tendencia en la entrada**: las mismas estadísticas divididas en calma / normal / volátil, y al alza / plana / a la baja.

Los regímenes son **terciles de tu propio libro**, no umbrales absolutos. Un umbral absoluto llamaría volátil a toda operación crypto y no te diría nada sobre cuándo funciona tu estrategia. Con menos de doce operaciones medidas no se etiqueta ningún régimen.

La pestaña Dispersión también lee esto: MAE frente a R, eficiencia frente a tiempo de tenencia, la nube coloreada por régimen.

## Riesgo abierto {#open-risk}

Todas las demás pestañas miden el pasado. **Riesgo abierto** mide lo que sigue en juego ahora mismo.

Una posición está abierta cuando queda cantidad, y se cuenta por ese **remanente**: una operación recortada en tres cuartos lleva un cuarto del riesgo, no el riesgo con el que se abrió.

### El titular

- **Exposición bruta y neta**, en dinero y como porcentaje de la cuenta, largos y cortos sumados y luego compensados.
- **En juego**: lo que pierdes si se activan todos los stops planificados. Las posiciones sin stop registrado se cuentan aparte y se nombran, ya que lo que arriesgan es desconocido, no cero.
- **Resultado abierto**, valorado al último cierre almacenado, indicando cuántas posiciones se pudieron realmente valorar.
- **Apuestas efectivas**: a cuántas posiciones independientes equivalen tus líneas, por tamaño, y de nuevo con sus correlaciones medidas.

La tabla de posiciones las lista de mayor a menor, con lado, tamaño abierto, entrada, stop, último precio, valor, lo que está en juego, su porcentaje del total, resultado abierto y días de tenencia.

### Dónde está el riesgo

Concentración por instrumento, clase de activo, lado o estrategia, calculada sobre el **riesgo** cuando hay stops registrados y recurriendo al tamaño cuando no (el panel dice cuál). Un instrumento que lleva la mitad de lo que está en juego es un hecho sobre tu libro que ninguna curva de equity muestra.

### ¿Son apuestas separadas?

Cinco líneas que se mueven juntas son una posición con cinco veces el tamaño. Para responderlo, la pestaña mide la correlación sobre **velas diarias ya almacenadas**, sea cual sea el grano que usó el enriquecimiento, y nunca obtiene nada.

Tres números, y solo el tercero describe tu libro:

- **Sumado**: todos los stops activados a la vez, sumados.
- **Si fueran independientes**: cuál sería el riesgo si nada se moviera junto.
- **Con estas correlaciones**: lo que el libro realmente arriesga.

Su cociente es el factor de **apilamiento**: 1,0 significa apuestas genuinamente separadas, más alto significa la misma apuesta varias veces. Los instrumentos sin velas almacenadas se nombran y se dejan fuera de la matriz en lugar de asumirse.

Los avisos se leen como frases: un par moviéndose a 0,9, un solo instrumento con demasiado peso, posiciones sin stop, un libro más delgado de lo que parece. Cuando no hay nada mal, también se dice.

## Laboratorio de escenarios {#lab}

El **Laboratorio de escenarios** vuelve a reproducir las operaciones cerradas de la categoría abierta con un único cambio y pone el resultado junto a lo que hiciste realmente: las mismas cifras antes y después (operaciones, neto, comisiones, win rate, por operación, profit factor, drawdown máximo, peor día), las dos curvas acumuladas en un mismo eje, y cada operación con su cambio. Donde el cambio descarta una operación, la curva se queda plana.

Una pestaña por cambio:

- **Salidas**: otros stops, objetivos y señales de salida, ver [más abajo](#exit-lab).
- **Tamaño**: cada operación a entre 0,5 y 3 veces su tamaño, con las comisiones escaladas en proporción. Un **límite de pérdida diaria** opcional bloquea nuevas entradas durante el resto del día en cuanto la pérdida realizada lo alcanza.
- **Filtro**: conservar o descartar las operaciones abiertas en una ventana horaria de entrada (horas, días de la semana), y conservar solo aquellas en las que una condición de indicador se cumplía en la última vela cerrada en la entrada. Solo indicadores integrados, con los mismos cálculos que los backtests y las alertas del gráfico.
- **Invertir**: las mismas entradas y salidas con el lado invertido, en cada operación o solo en las que cumplen un filtro. Las comisiones quedan como se pagaron.
- **Comisiones**: las comisiones que pagaste frente a una de tus propias [tablas de comisiones](#comisiones), cobradas como las cobra el formulario de operación. Con una familia de contratos (futuros micro y estándar), las operaciones pasan al otro contrato, y los contratos que no completan uno entero conservan sus propias comisiones.

Nada se adivina. Una operación sin tipo de cambio, sin hora de entrada para una ventana o sin vela almacenada para una condición aparece como **no medida**, con el motivo, y queda fuera de ambos lados. El veredicto de una frase aparece a partir de 20 operaciones cerradas. Por debajo, lee las cifras como un esbozo.

### Salidas {#exit-lab}

La pestaña **Salidas**, que también se abre desde **Señales SL/TP** en la pestaña Operaciones, vuelve a reproducir tus operaciones cerradas con reglas simples de stop, objetivo y salida (stops en porcentaje, en ATR y dinámicos, objetivos en R, salidas por RSI, Bollinger, media móvil y MACD, salidas por tiempo...). La entrada, el tamaño y las comisiones siguen siendo los tuyos, solo se mueve la salida, así que cada cifra es el precio de la salida. Lee las velas almacenadas por la pestaña [Datos de mercado](#market-data), con un máximo de 500 operaciones por análisis.

- **Qué se prueba**: todas las reglas predefinidas del catálogo en una sola ejecución (28), más cualquier señal traída con **Abrir en el laboratorio**.
- **Cómo se aplica una señal**: *Se añade a mi salida* solo deja que una señal cierre una operación antes de tu salida real. *Sustituye mi salida* convierte la señal en la salida, y **Barras tras la salida** fija sobre cuántas velas posteriores a tu salida real puede aún cerrar la operación (20 por defecto, 500 como máximo).
- Las señales se clasifican por PnL neto, menor drawdown, tasa de acierto, R medio o profit factor frente a **Mis salidas reales**, con el mejor stop, el mejor objetivo y el mejor stop + objetivo destacados, curvas acumuladas y las operaciones detrás de cada fila.

### Informe de estrategia

**Informe**, en una estrategia de **Estrategias y capital**, resume las operaciones cerradas que la llevan: operaciones, neto, por operación, win rate, R medio, profit factor y drawdown máximo, y luego la distribución de R y el resultado por hora de entrada, día de la semana, régimen de volatilidad e instrumento.

Debajo, cuatro escenarios estándar se ejecutan sobre las mismas operaciones: un stop en el movimiento adverso mediano de las ganadoras, un objetivo en el percentil 75 del movimiento favorable, la peor hora de entrada eliminada, y 1,5 veces el tamaño, bajo el límite de pérdida diaria que escribes en el informe (ninguno por defecto). El stop y el objetivo necesitan las excursiones medidas por [Datos de mercado](#market-data). **Abrir en el laboratorio** abre cualquiera de ellos en el laboratorio con sus ajustes rellenados.

## Insights {#insights}

El botón **Insights**, en la cabecera del journal, en una ejecución de backtest guardada y en el panel de un [bot de trading](/es/modules/robots), abre una página donde un conjunto fijo de investigadores lee las operaciones cerradas. Cada hallazgo es una frase, con su evidencia: cuántas operaciones, y qué cambia en el resultado, el drawdown o el riesgo por operación.

Lo que buscan:

- **Horas y días de la semana**: la peor hora o el peor día de entrada, y el mejor, con 1,5 veces el tamaño.
- **Tiempo de tenencia**: perdedoras mantenidas más tiempo que las ganadoras, o ganadoras a las que se deja correr.
- **Colocación del stop**: stops más ajustados de lo que piden los movimientos adversos de las ganadoras, o más amplios de lo necesario.
- **Concentración**: un ticker o una clase de activo que lastra el libro o concentra la mayoría de las operaciones. El sector solo se usa cuando hay un código de industria SEC almacenado para la empresa.
- **Comisiones**: lo que habría cobrado una de tus tablas de comisiones, también en el otro contrato de una familia. Sin tabla, la página lo dice y enlaza a Comisiones.
- **Tamaño tras pérdidas** (solo ejecuciones de backtest y bots, la [analítica de comportamiento](#behavior) del journal ya lo cubre): el tamaño de posición tras dos pérdidas seguidas frente al tamaño tras una ganancia.
- **Largo frente a corto**: un lado pierde mientras el otro gana.

Hasta dónde fiarse:

- No se afirma nada por debajo de 20 operaciones cerradas. Por debajo de eso, la página propone el siguiente paso: importar o registrar operaciones, ejecutar un backtest más largo o dejar que el bot opere más tiempo. Un hallazgo también tiene que mover al menos el 5 % del volumen (la suma de los resultados netos en valor absoluto), con suficientes operaciones a cada lado de la comparación. *No destaca nada* es una respuesta real.
- En el journal, las afirmaciones de comportamiento y de riesgo abierto se listan junto a los hallazgos, sin cambios.
- **Abrir en el laboratorio** abre el laboratorio de escenarios del journal con el cambio rellenado, para que compruebes la afirmación operación por operación. En una ejecución o un bot, un hallazgo sobre una hora o un día de la semana ofrece **Añadir como filtro**: la estrategia se abre con esa ventana de trading como borrador sin guardar. Solo estrecha la ventana, nunca la amplía.
- En una ejecución o un bot, los importes están en la divisa de su cuenta, y las tablas de comisiones de importe fijo no se valoran.
- Una ejecución de backtest debe guardarse primero. La fuente journal necesita el módulo Trading Journal, las ejecuciones necesitan Backtest y los bots necesitan Bots de trading.

## Etiquetas de disciplina

Una **etiqueta** es una regla que rompiste o respetaste: *moví mi stop*, *sin setup*, *subí tamaño tras una pérdida*. Márcalas en las operaciones donde aplican y Análisis las valora: cuántas operaciones cerradas rompieron una regla, cuánto promedian frente a las limpias, y la diferencia entre ambas. Ese es el **coste de los errores**, en dinero.

## Calendario PnL

Una cuadrícula mensual del PnL realizado diario, verde para días al alza y rojo para días a la baja, escalada al mayor día del mes, con totales semanales al lado. El selector de unidad lo muestra en la divisa de visualización o en porcentaje del capital, cada día leído frente al capital que llega a él (capital invertido más lo realizado antes). Haz clic en un día para abrir su [informe del día](#day-report).

También lee tus **rutinas de trading**. Adjunta las rutinas que sigue una categoría, durante un periodo, y cada día operado lleva un punto: verde cuando se marcó toda rutina que tocaba ese día, rojo cuando no se marcó ninguna, ámbar en medio. Un día que no operaste queda gris digan lo que digan las rutinas, y un día sin ninguna rutina pendiente no recibe punto alguno. Al pasar el cursor, cada rutina aparece con su propia marca.

Las rutinas en sí viven en [Rutinas de trading](/es/modules/productivity#routines) y se marcan allí: el journal solo registra cuáles sigue un libro, así que el mismo hábito nunca se escribe ni se marca dos veces.

Lee tus check-ins de [Mentalidad](/es/modules/productivity#mindset) de la misma forma. **Mindset**, en el calendario de una categoría, elige los check-ins que sigue ese libro. Cada día lleva entonces su puntuación, y un día operado en el que no se completó ninguno se marca como **omitido**. Un check-in saltado un día en que no operaste no es una omisión. Haz clic en la insignia para abrir el check-in de ese día en Mentalidad.

Las rutinas y Mentalidad también están a un clic en la barra lateral del journal.

### Informe del día {#day-report}

Un día del calendario abre su informe, con flechas hacia el día de trading anterior y el siguiente:

- **Indicadores**: P&L neto con bruto y comisiones, tasa de acierto, profit factor y esperanza, ratio de pago, drawdown intradía, R total y duración media.
- **P&L intradía**: el resultado realizado del día, operación tras operación, con cada operación al pasar el cursor.
- **Detalles del día**: mejor y peor operación, ejecuciones, posiciones aún abiertas, primera a última ejecución y operaciones marcadas como error, y luego el día por instrumento.
- **Posiciones** del día y las **Órdenes ejecutadas** en él.
- **Rutina** y **Mindset**: las rutinas pendientes ese día y los check-ins completados, cada uno abriendo su propia ficha.

**Editar en la lista de operaciones** abre las operaciones del día para editarlas. La página del check-in de Mentalidad enlaza de vuelta aquí con **Día en el diario**.

## Importar un libro de operaciones {#import-a-trade-book}

La vista **Importar** toma un libro de operaciones que llevas en otro sitio (una exportación de broker, otro journal, una hoja de cálculo) y lo convierte en operaciones del journal. Sin parser por broker: CSV, TSV, JSON y Parquet pasan por la misma detección.

**Cómo funciona.** Suelta el archivo, el servidor propone un mapeo, lo compruebas contra una vista previa de operaciones reales y luego importas.

- La **detección** lee las cabeceras (en, fr, es, de, it, pt, más la redacción habitual de brokers) *y* los propios valores. El delimitador, el separador decimal y las fechas día-primero frente a mes-primero se deciden por columna. Una columna que no puede identificar con confianza queda **sin mapear** en lugar de adivinarse, y la asignas tú.
- **Zona horaria.** **Las horas están en** elige la zona en la que se escribieron las horas del archivo: una zona con nombre que sigue el horario de verano, o un desfase fijo. Por defecto es la zona de tu navegador.
- **Vista previa antes de escribir.** El paso de análisis no escribe nada: devuelve las operaciones construidas, los totales y los errores por fila, y se vuelve a ejecutar en cada edición del mapeo, así que lo que ves es exactamente lo que se guardará. El P&L del propio archivo se contrasta con el calculado.
- **Forma de fila.** Una fila es un **round trip** (una fila = una operación) o una **ejecución** (una fila = un fill). Las ejecuciones se agrupan por instrumento en posiciones con tramos de entrada y salida; lo que siga abierto al final se importa como operación abierta.
- **Extractos apilados.** Una exportación que empaqueta varias tablas en un archivo (al estilo IBKR) se lee sección a sección, con un selector para cambiar de tabla o leer el archivo plano.
- **Valor del punto.** Ninguna exportación indica cuánto vale un punto de un instrumento. Marca **Definir un valor del punto por ticker** para introducirlo para cada ticker encontrado en el archivo (futuros, CFD); desactivado, cada ticker cuenta 1, que es lo correcto para acciones y crypto. Se guarda con el mapeo.
- **Mapeos.** Guarda un mapeo y el siguiente archivo de la misma fuente se reconoce por la huella de su cabecera y se mapea solo. Las columnas que corriges a mano también se recuerdan.

::: tip Un mapeo no es una plantilla
Una **plantilla** del journal es el formulario con el que registras una operación a mano. Un **mapeo** de importación dice qué columna de un archivo ajeno es qué campo de la operación. Se listan por separado y nunca se mezclan.
:::

### Consultar desde un broker {#pull-from-a-broker}

Con una [cuenta de broker](/es/config/brokers) concedida al journal, **Consultar desde un broker** hace la misma importación sin archivo: elige la cuenta y un periodo, y los fills vuelven plegados en posiciones, con vista previa antes de escribir nada. No hay mapeo que comprobar, una API responde campos tipados. Volver a ejecutar un periodo más amplio actualiza las posiciones ya importadas en lugar de duplicarlas. Marca **Sincronizar automáticamente** y la sincronización se repite sola con la frecuencia elegida, desde donde se quedó la última; la programación se pausa, se reprograma o se elimina en **Automator → Tareas**. **Programar sincronización** en la pestaña Operaciones abre el mismo panel.

- **En** elige la categoría en la que caen las operaciones. El periodo se escribe, o se fija con un clic: **7 días**, **30 días**, **90 días**, **1 año**.
- **Instrumentos** es opcional para la mayoría de brokers (vacío toma todos los instrumentos del periodo) y obligatorio para un broker que responde un instrumento cada vez. **Sugerir desde la cuenta** lo rellena.
- **Esta cuenta puede ponerse corta**: marcada por defecto salvo si la cuenta es solo spot. Desactivado, una venta sin nada abierto se lee como un instrumento comprado antes del periodo, no como un corto que nunca abriste.
- **Instrumentos retenidos.** Un fill dice compra o venta, nunca apertura o cierre. Un instrumento cuyos fills no cuadran se retiene mientras todo lo demás se importa, y se lista en el diálogo y en **Tareas pendientes**. Respóndelo con el precio de apertura de una posición abierta antes del periodo, toma los fills tal como están, o deja fuera el instrumento. Tus respuestas se repiten en cada sincronización posterior.

**Deshacer una importación.** Cada importación es un **lote**, listado con su fecha, archivo y número de operaciones. *Revertir* elimina exactamente las operaciones que creó. Las importaciones también se deduplican **por categoría**, así que reimportar el mismo archivo no cambia nada (el mismo extracto aún puede alimentar dos categorías, ya que una categoría es un libro). *Conservar, desvincular* un lote elimina esa protección y vuelve ordinarias sus operaciones.

## Exportación e informes

**Exportar**, en la cabecera de Desglose, Análisis, Calendario PnL (y su informe del día) y Operaciones, exporta tus datos o genera un informe de rendimiento. El **Ámbito** es la categoría abierta en la página, o **Todas las categorías**. El **Periodo** es **Semanal** o **Mensual**, con flechas para pasar al periodo anterior o siguiente:

- **CSV de operaciones**: las operaciones en bruto, para hojas de cálculo o software fiscal. También ofrece **Todo el histórico**.
- **Informe de rendimiento**: win rate, expectancy, comisiones, desglose por estrategia y categoría, curva de equity, generado en **Markdown o PDF**.

## Funciona con

- **Calculadora de Impuestos**: carga el PnL realizado de tu journal para un año fiscal, dividido en ganancias de capital / derivados / crypto.
- **Gráficos**: el selector **Journal** del ticket de órdenes del gráfico vincula el instrumento a una categoría del journal, o crea una con **Nuevo journal**. En cada conciliación de la cuenta de trading, los fills del broker sobre ese instrumento se registran en ella como posiciones, quienquiera que enviara la salida. Una posición se queda en el journal en el que se abrió, y lo que la cuenta tenía antes del vínculo nunca se registra.
- **Datos históricos**: las pestañas Datos de mercado y Riesgo abierto leen velas mediante los [connectors de datos](/es/config/connectors) concedidos al journal, y descargan lo que les falta como jobs normales.
- **Rutinas de trading**: el calendario PnL muestra, por día operado, si se marcaron las rutinas que sigue la categoría.
- **Mentalidad**: el calendario PnL muestra la puntuación del check-in de cada día y marca los días operados a los que les falta uno.
- **Dashboard**: un widget de operación rápida registra una operación desde la página de inicio, y los widgets **Journal analytics**, sobre una categoría o todas, muestran PnL neto, tasa de acierto, curva de equity, posiciones abiertas, observaciones de comportamiento y más.
- **RemindMe**: añade un recordatorio desde la página del journal (p. ej. revisión semanal).

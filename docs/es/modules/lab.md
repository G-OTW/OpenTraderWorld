# Lab

Un **banco de trabajo de investigación**. Un estudio contiene una pregunta, los activos sobre los que se plantea, cada ejecución lanzada para responderla, las tablas, los archivos descargados y el informe. Lanzas los análisis tú mismo, o confías un objetivo a un agente que usa los mismos.

El Lab no añade un motor propio para lo que la app ya hace: las estadísticas vienen de Herramientas Cuant, las señales del Scanner, las estrategias de Backtest, los datos de empresas de Fundamentales, las tablas del Editor. Necesita que **Datos históricos** y el **Editor** estén instalados.

El Lab sirve para investigar. No envía ninguna orden y no toca los bots de trading.

## Estudios

**Lab → Nuevo estudio** parte de un estudio en blanco o de una plantilla:

| Plantilla | Pide | Pregunta que plantea |
|---|---|---|
| Probar una idea | un dataset | ¿Se sostuvo este patrón o esta regla en la historia del activo? |
| Descubrir un activo | un dataset | ¿Cuáles son las características de este activo? |
| Encontrar activos que se comportan igual | un dataset | ¿Qué activos se mueven con él o comparten su perfil? |
| Investigación fundamental | una empresa | ¿Qué dicen sus ratios, sus ingresos, sus márgenes y su crecimiento? |
| Escanear un conjunto de activos | un universo | ¿Qué activos del conjunto destacan? |

Una plantilla rellena la pregunta, adjunta los activos, coloca sus acciones sugeridas al principio del catálogo y redacta un objetivo de agente que puedes editar. Nada empieza solo.

Los estudios se guardan en **carpetas** (anidadas), llevan **etiquetas** y se pueden buscar, mover, duplicar y archivar. Un estudio archivado es de solo lectura. Eliminar un estudio elimina sus ejecuciones, piezas y notas; dos casillas deciden si sus tablas (su carpeta del Editor) y sus objetos temporales en otros módulos se eliminan con él.

## Universos

Un **universo** es una lista con nombre de instrumentos (símbolo, proveedor, temporalidad) con un rango de fechas. La biblioteca (**Lab → Universos**) es compartida: un universo puede adjuntarse a varios estudios, y un estudio puede contener varios.

**Añadir instrumentos** abre el mismo selector que Gráficos: busca en todas las fuentes desde las que Datos históricos puede descargar, o toma un instrumento reciente, favorito o almacenado, y marca una o varias temporalidades para cada uno. Las filas se pueden reordenar o quitar, y **Duplicar** copia un universo.

**Inicio** y **Fin** fijan el rango más amplio que contiene el universo; un fin vacío significa hasta ahora. Sin fecha de inicio no se descarga nada, y las ejecuciones leen lo que ya está almacenado.

La tabla muestra, para cada instrumento, el rango y el número de velas almacenadas, y su estado: listo, por descargar, descargando, o descarga fallida con el motivo.

No hace falta preparar los datos antes: una ejecución lanzada desde el Lab descarga las velas que faltan mediante Datos históricos, las espera y luego empieza. **Descargar** lo hace por adelantado. Solo se obtiene la parte del rango que no está almacenada. Eliminar un universo conserva las velas en Datos históricos.

El Lab no lee ningún archivo por su cuenta. Importa primero un CSV en Datos históricos y luego elígelo en **Almacenados**.

### Alcance de las ejecuciones

En la parte inferior de la pestaña **Universo** de un estudio, **Alcance de las ejecuciones** limita todas las ejecuciones de ese estudio, lanzadas a mano o por el agente:

- un rango de fechas dentro del rango del universo. Una fecha vacía toma la del universo;
- días de la semana y sesiones intradía. Las sesiones no se aplican a velas de un día o más;
- fechas que conservar en exclusiva, o que excluir.

Un backtest solo abre operaciones dentro del alcance. Cualquier otra acción solo lee las velas dentro de él. El resultado de una ejecución indica el alcance que usó.

## Acciones

La pestaña **Acciones** lista el catálogo. Elige una acción, marca los datasets, rellena el formulario, ejecuta.

| Familia | Acciones |
|---|---|
| Descubrir | Perfil del activo (rentabilidad, riesgo, distribución, régimen de volatilidad, tendencia, estacionalidad, liquidez), Activos similares |
| Quant y estadística | Riesgo, Estadística, Volatilidad, Regímenes, Pares, Cesta, Cartera, Regresión, Objetivo de vol |
| Probabilidades y eventos | Eventos (lo que siguió a una condición), Kelly, Riesgo de ruina |
| Señales | Escaneo de señal: dónde se cumplió una señal del Scanner en la historia de cada activo, y lo que siguió |
| Ideas | Backtest: una estrategia sobre cada activo |
| Fundamentales | Fundamentales de una empresa, Empresas lado a lado, Serie macro |
| Código | Script de Python, consulta [Sandbox de código](#code-sandbox) |

Los campos de porcentaje esperan porcentajes: escribe `2` para un 2 %, `95` para una confianza del 95 %.

### Señales y estrategias sin salir del formulario

**Escaneo de señal** toma una señal guardada en el Scanner, o una construida en el formulario: un evento (movimiento, gap, nuevo máximo o mínimo, pico de volumen, expansión de rango), un patrón de velas (envolvente, pin bar, inside bar, ruptura, consolidación y otros) o un momento del día o de la semana. **Crearlo también en el Scanner** crea una colmena con estos activos y una alerta activada, que luego notifica en cada coincidencia.

**Backtest** toma una estrategia guardada en el módulo Backtest, ejecutada por su motor, o una regla construida en el formulario: entrar cuando se dispara una condición, mantener N velas, con un stop y un objetivo opcionales. Esa regla se ejecuta en el Lab sobre las velas almacenadas. La condición se evalúa al cierre de una vela, la entrada se hace en la apertura de la siguiente, y el resultado indica los supuestos de costes que usó.

### Leer un resultado

Un resultado empieza por sus cifras clave, luego gráficos y tablas. Eventos, Escaneo de señal, Backtest, Pares y Activos similares añaden **una frase de veredicto** frente a una referencia (una vela cualquiera, buy and hold, un test de cointegración), con la regla que lo produjo. Con muy pocos casos, el veredicto lo dice en lugar de concluir.

Los activos que no cotizan con el mismo calendario se comparan con un reloj más amplio, y el resultado lo nombra.

### Todos los activos a la vez

Una acción que toma un dataset puede ejecutarse sobre **cada activo** de un universo, hasta 100. La comparación alinea los activos en una tabla: ordénala, elige las columnas, expórtala como CSV o guárdala como tabla del estudio. Un activo que falla aparece con su motivo y no detiene a los demás.

Desde una clasificación de Activos similares, marca filas para emparejar una con el activo objetivo, perfilarlas o guardarlas como un universo nuevo.

## Tablas

Una tabla de un estudio es una **base de datos del Editor**, guardada en la carpeta del Editor `Lab/<estudio>`. La pestaña Tablas las lista y **Abrir en el Editor** da las vistas, ordenaciones y filtros del Editor. Solo hay una copia, así que una edición en un lado es la misma edición en el otro.

## Piezas y enlaces

Las **piezas** son los archivos de un estudio: archivos subidos, páginas obtenidas desde una URL, exportaciones, scripts y lo que produjeron. El visor muestra PDF, HTML, Markdown, CSV, JSON, imágenes y texto. Una página HTML obtenida se muestra sin scripts y sin acceso a la red. Marca varias piezas para eliminarlas de una vez.

Los **objetos enlazados** son objetos de otros módulos en los que se apoya el estudio: un documento, un dataset, un backtest guardado, una estrategia, un indicador, una señal, alerta o colmena del Scanner, una lista de gráficos. Desenlazar nunca elimina el objeto. Un objeto eliminado en su propio módulo aparece como «no encontrado».

Los **objetos temporales** son los que una ejecución creó en otro módulo para este estudio. Allí se llaman `lab:<código del estudio>/...`, para poder distinguirlos. **Conservar** hace uno permanente y quita el prefijo. Se pueden eliminar uno a uno, por ejecución o todos a la vez; nada se elimina sin una petición.

## Agente {#agent}

La pestaña **Agente** recibe un objetivo de investigación. La ejecución trabaja en el servidor: cierra la página y vuelve, el hilo se reproduce desde el principio. Puedes enviar una instrucción mientras trabaja (se lee al final de la ronda en curso), pausar, reanudar, detener y continuar una ejecución terminada con un seguimiento. Una ejecución interrumpida por un reinicio del servidor se puede reanudar.

El agente usa los proveedores, modelos, personas, memoria y servidores MCP externos del [módulo Agent](/es/modules/agent). No hay ningún proveedor preseleccionado, y el Lab no funciona como agente hasta que haya uno configurado allí. La parte manual del Lab no necesita ninguno.

Lo que hace en una ejecución:

- ejecuta las acciones del catálogo, una a una o en lote, y lee sus resultados;
- crea y rellena tablas;
- obtiene páginas web como piezas y las lee;
- ejecuta Python en el sandbox cuando está iniciado;
- mantiene una página **Plan y notas** en la carpeta del Editor del estudio (objetivo, plan, decisiones, avance, hallazgos, preguntas abiertas), que relee en cada reanudación;
- lanza **subagentes** para tareas acotadas. Cada uno trabaja en su propio contexto y devuelve un resultado breve;
- redacta el informe, con una fuente para cada cifra.

Un resultado de herramienta demasiado largo para el contexto se guarda como pieza y se lee por partes. Las ejecuciones largas se compactan en un resumen.

### Acceso

**Acceso más allá del Lab** define lo que una ejecución puede alcanzar fuera del estudio:

- **Investigación Lab** (predeterminado): lee todos los módulos salvo los de trading (brókers, órdenes, bots), crea en Lab, Editor, Scanner, Backtest, Gráficos, Herramientas Cuant, Fundamentales y Datos históricos, no elimina nada fuera del estudio. Sus niveles se cambian en **Ajustes → MCP**, en el token llamado «Lab research».
- **Uno de mis tokens**: los módulos y niveles de un token MCP que eliges.
- **Solo Lab**: el estudio, sus acciones, tablas, piezas y notas.

**Modo automático** desactivado: toda escritura fuera del estudio te pregunta antes, permita lo que permita la persona. Activado: las creaciones pasan. Un borrado pregunta en ambos casos.

### Ajustes de ejecución

Por estudio: el modelo del agente principal, de los subagentes y de los resúmenes, el nivel de razonamiento, la ventana de contexto y el umbral de compactación, los tokens de salida máximos, las rondas de herramientas por ejecución y por subagente, los subagentes a la vez, la caché del prompt y un límite por ejecución en tokens de salida o en dólares. **Consumo del agente** muestra tokens, lecturas y escrituras de caché, peticiones y coste por ejecución, por rol y por modelo.

## Grafo

La pestaña **Grafo** dibuja el recorrido de un estudio en carriles: entradas (datasets, fuentes web), ejecuciones, lo que lanzaron los agentes, salidas (tablas, piezas, objetos en otros módulos), informe. Se construye a partir de las ejecuciones y los enlaces, y se actualiza mientras una ejecución trabaja. Haz clic en un nodo para abrir la ejecución, la tabla, la pieza o el objeto en su módulo.

## Informe

La pestaña **Informe** contiene un informe Markdown por estudio. Hay tres formas de rellenarlo, y se combinan:

- **Escribir con IA** inicia el agente del estudio. Lee el informe actual, las notas y todos los resultados, y luego escribe el informe completo, o completa el que ya existe. La página muestra el texto a medida que se escribe. Necesita un agente configurado, consulta [Agente](#agent).
- **Insertar resultados en bruto** hace un borrador a partir de las ejecuciones, tablas y piezas. Pide confirmación antes de reemplazar un informe que tiene contenido.
- Edítalo a mano.

Una fuente se cita con `[run:<id>]`, `[group:<id>]` (un lote), `[piece:<id>]` o `[table:<id>]` y se lee como un enlace numerado hacia ella. Exportación en Markdown, texto o PDF.

### Gráficos en un informe

Un bloque de código delimitado de lenguaje `chart` dibuja un gráfico. Nombra una fuente del estudio, nunca las cifras, así que un gráfico siempre muestra lo que contiene su fuente:

````md
```chart
{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"], "title": "Sharpe by asset"}
```
````

| Fuente | Bloque |
|---|---|
| Un gráfico de una ejecución | `{"run": "<id>", "chart": "equity"}` |
| Una cifra clave de un lote, una barra por activo | `{"group": "<id>", "y": "max_drawdown"}` |
| Columnas de una tabla | `{"table": "<id>", "kind": "bar", "x": "Asset", "y": ["Sharpe"]}` |
| Columnas de una pieza CSV | `{"piece": "<id>", "kind": "line", "x": "time", "y": ["rsi"]}` |
| Una imagen, por ejemplo hecha por un script | `{"piece": "<id>"}` |

El agente escribe estos bloques por sí mismo. Los gráficos se muestran en la página y en el PDF; uno que no se puede dibujar dice por qué.

## Sandbox de código {#code-sandbox}

Para lo que el catálogo no cubre, un estudio puede ejecutar un **script de Python**. El sandbox es un contenedor opcional y separado. Sin él, el resto del Lab funciona.

Inícialo en el host (el comando también aparece en **Ajustes del Lab**, con un botón para copiarlo):

```bash
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab build lab-sandbox
docker compose -f deploy/docker-compose.yml --env-file deploy/.env --env-file deploy/network.env --profile lab up -d lab-sandbox core
```

- El script recibe los datasets, tablas y piezas que marcas, en `data/`, `tables/` y `pieces/`, listados en `inputs.json`. Escribe en `out/`. Los archivos escritos allí se convierten en piezas, y los archivos CSV pueden convertirse en tablas.
- El contenedor no tiene red, ni acceso a la base de datos, ni ningún secreto. Tampoco puede llamar a la app.
- Límite de tiempo por ejecución: 120 s por defecto, 1800 s como máximo. La memoria y la CPU están limitadas por `OTW_LAB_SANDBOX_MEM` (2 GB) y `OTW_LAB_SANDBOX_CPUS` (2).
- Instalados: pandas, numpy, scipy, statsmodels, scikit-learn, matplotlib, pyarrow. Añade paquetes en **Ajustes del Lab → Paquetes adicionales** y vuelve a ejecutar el comando para reconstruir la imagen. La red solo se usa durante la construcción.

El script y su salida se conservan como piezas de la ejecución, así que un cálculo se puede releer y volver a ejecutar.

El código solo se inicia desde la app: la ejecución de scripts no está en el catálogo MCP.

## Desde un agente externo

Los estudios, universos, acciones, ejecuciones, tablas, piezas, enlaces, grafo e informe del Lab están en el [catálogo MCP](/es/config/ai-agents), bajo el módulo `lab` de un token. Un agente externo puede dirigir un estudio como lo hace el integrado. La ejecución de código y la descarga de archivos binarios quedan fuera.

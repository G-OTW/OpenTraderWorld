# Referencia de ajustes

Todo lo que hay bajo la entrada **Ajustes** del selector de módulos, en los grupos de la barra de ajustes.

## General {#general}

### Cuenta

Cambia tu usuario o contraseña. Se requiere tu contraseña actual para guardar los cambios, y cambiar la contraseña **cierra todas tus sesiones**.

Una contraseña nueva debe tener al menos 12 caracteres y se rechaza si aparece en listas públicas de filtraciones. Consulta [Reglas de contraseña](/es/config/security#password).

**Cerrar sesión** cierra la sesión de este navegador.

### Valores predeterminados

- **Idioma**: se aplica a toda la app de inmediato (en, fr, de, es, it, pt, zh).
- **Divisa predeterminada** y **zona horaria**: los valores iniciales que usan los módulos para nuevos elementos y para mostrar datos.
- **Bolsa en la barra superior**: muestra el código de esa bolsa en la barra superior y si está cotizando ahora. *Ninguna* no muestra nada.
- **Mostrar el botón flotante del agente**: el botón del [Agent](/es/modules/agent#the-floating-assistant) en la esquina de cada página.

### Módulos

Instala y desvincula módulos. Todo viene con la app: instalar solo hace que un módulo esté disponible en el selector y en el dashboard; no se descarga nada. Desvincular lo oculta y lo hace inaccesible; marca *eliminar también los datos* para borrar también sus datos almacenados (permanente).

## Seguridad y acceso {#security-access}

### Seguridad

Autenticación en dos factores, el bloqueo de trading, el social login, los navegadores con sesión iniciada en tu cuenta y cuánto tiempo puede ejecutarse una sola petición. Se cubre en detalle en [Seguridad de la cuenta](/es/config/security).

### Red {#network}

Quién puede acceder a la app: localhost, LAN, LAN + HTTPS o público. Se cubre en detalle en [Red y acceso remoto](/es/config/network).

### Bóveda {#vault}

Un único lugar para las claves API y secretos que la app usa en tu nombre, en lugar de pegar la misma clave en cada módulo que la necesite.

Una **bóveda** representa un servicio externo (p. ej. *Binance*) y guarda **claves** con nombre: `apikey`, `secretkey`, etcétera. Crea tantas bóvedas y claves como necesites; los módulos **enchufan una clave por referencia** mediante un selector compartido, donde sea que se pida un secreto (connectors de proveedores, credenciales de feeds…).

- **Valores de solo escritura.** Un secreto se sella al guardar y nunca puede volver a verse, solo reemplazarse o eliminarse. Los *nombres* de las claves siguen visibles. Todo se cifra en reposo con la clave maestra de la app.
- **Desenchufa antes de eliminar.** Se bloquea eliminar una bóveda o una clave que siga enchufada a un módulo; quita antes la referencia allí. Cada bóveda muestra cuántas conexiones la usan.
- El **seguimiento de peticiones** es opcional y **por bóveda, no por clave**: todas las claves de una bóveda cuentan para el mismo contador. El límite es solo informativo (observar y mostrar); nunca se limita nada. Alimenta la misma vista que [Tasa de API](#api-rate).

Los secretos de los feeds de noticias también aceptan marcadores inline <code v-pre>{{vault.item}}</code>, resueltos por el planificador en el momento de la consulta. Consulta [Noticias](/es/modules/news-research#news).

## Conexiones {#connections}

### Connectors de datos

La lista compartida de cuentas de proveedores de datos de mercado usadas por Datos históricos, Gráficos, Watchlists, el Trading Journal, Seguimiento de Portfolio, Quant Tools, Fundamentales, Scanner, Options y Bots de trading: credenciales, límites de peticiones y qué módulos pueden usar cada una. Se cubre en [Connectors de datos](/es/config/connectors). La misma pantalla se abre desde el botón de connectors dentro de cada módulo de datos, y la antigua página **/connectors** lleva ahora aquí.

### Brokers {#brokers}

La lista compartida de **cuentas de broker** usadas por el Trading Journal, Seguimiento de Portfolio, Gráficos, Bots de trading, MyWealth y la Calculadora de Impuestos: credenciales, ajustes por broker y qué módulos pueden usar cada una. Se cubre en [Cuentas de broker](/es/config/brokers). Una cuenta solo lee hasta que activas su concesión de **trading**; entonces el gráfico puede colocar, modificar y cancelar órdenes y cerrar posiciones en ella. El trading real, los límites de riesgo y las [cuentas de simulación](/es/config/paper-trading) también se configuran aquí. Consulta [Operar desde el gráfico](/es/config/trading).

### Sesiones de mercado {#sessions}

Ventanas de negociación con nombre (inicio, fin, días) en la zona horaria propia de un mercado, de modo que siguen el horario de verano. Una alerta de gráfico puede dispararse una vez por sesión.

### Bolsas {#exchanges}

El horario regular de cada bolsa en su propia zona horaria, las pausas del mediodía, los festivos y las medias jornadas, y si está abierta ahora. El calendario se actualiza desde el proyecto una vez por semana; **Comprobar ahora** lo obtiene en el momento.

### Notificaciones {#notifications}

La lista compartida de **canales de notificación**: adónde puede enviar la app, creados una vez y reutilizados por todos los módulos que notifican.

Un canal es un destino **que te pertenece**. Cada uno guarda un secreto, escrito aquí o enchufado desde la [Bóveda](#vault), sellado al guardar y nunca mostrado de nuevo.

| Canal | Qué aportas | Secreto | Otros campos |
|---|---|---|---|
| **Correo** | tu propio servidor SMTP | contraseña | host, puerto (587 STARTTLS, 465 TLS), remitente, destinatario, usuario |
| **Telegram** | un bot de BotFather | token del bot | id del chat |
| **Slack** | un Incoming Webhook | la URL del webhook | ninguno |
| **Discord** | un Webhook de canal | la URL del webhook | ninguno |

Los cuatro son gratuitos para el host: tú aportas la cuenta, la app no aporta nada a lo que registrarse. Algunos campos **no secretos** también aceptan un elemento de la bóveda, el **id del chat** de Telegram por ejemplo, para que un canal pueda configurarse sin que ese id quede en claro en la configuración.

Los módulos a los que se puede conceder un canal:

| Módulo | Qué envía |
|---|---|
| **RemindMe** | un recordatorio que se disparó |
| **Watchlists** | una alerta de precio, el resumen diario de los mayores movimientos |
| **Buzón** | una cuenta de correo que necesita atención |
| **Webhooks** | un payload entrante redirigido a un módulo |
| **Datos históricos** | una pausa larga, el final de un lote de descargas, un feed en vivo caído durante dos minutos y su vuelta |
| **Gráficos** | una alerta de gráfico que se disparó, una cuenta detenida en su límite de pérdida, una posición que se desvió o una orden sin resolver en el broker |
| **Journal** | el enriquecimiento con datos de mercado de una nueva operación, una sincronización con el broker que trajo operaciones, una sincronización fallida, una descarga del broker en segundo plano que terminó |
| **Bots de trading** | un fill o una acción de protección de un bot, o su resumen agrupado |
| **Seguimiento de Portfolio** | alertas de desviación, de concentración y de operaciones planificadas, el resumen, una sincronización con el broker que escribió o retuvo operaciones, una sincronización fallida, una descarga del broker en segundo plano que terminó |
| **Fundamentales** | un nuevo periodo de una serie, nuevas presentaciones de una empresa |
| **Scanner** | los aciertos de una alerta (un resumen por ejecución, o uno por acierto), una alerta que no puede ejecutarse |
| **Suscripciones** | una renovación o el fin de una prueba, una categoría por encima de su presupuesto mensual |
| **MyWealth** | la lista semanal de valoraciones que actualizar |
| **Calculadora de Impuestos** | una descarga del broker en segundo plano para un año fiscal que terminó o falló |
| **Automator** | lo que envíe un bloque `notify` |
| **Seguridad (inicios de sesión, tokens, exposición)** | no es un módulo: un inicio de sesión desde una dirección nueva, contraseñas o códigos erróneos, tokens y pasarelas de agents, control externo, exposición de red, métodos de inicio de sesión, el bloqueo de trading, una copia tomada con credenciales. Consulta [Seguridad de la cuenta](/es/config/security#sessions) |

- **Concesiones, por módulo.** Cada canal nombra los módulos autorizados a enviarle, o *todos*. La comprobación se hace en el servidor: un módulo al que nunca se concedió un canal no puede alcanzarlo, y el secreto de ese canal ni siquiera se descifra para él.
- **Un interruptor por canal.** Desactivar un canal lo silencia en todas partes sin eliminarlo ni borrar sus credenciales.
- **Envío de prueba** antes de depender de uno.

**Sonido de alerta.** Elige uno de siete sonidos cortos (o *Ninguno*, el valor por defecto) y pulsa *Escuchar* para oírlo. Suena en la app abierta cuando se dispara una alerta de gráfico, watchlist o scanner; las alertas que se disparan juntas suenan una sola vez. El navegador mantiene el sonido bloqueado hasta tu primer clic o pulsación de tecla en la pestaña. La elección se guarda en tu cuenta, así que te sigue a otro navegador.

**Sonido de recordatorio** funciona igual, para un recordatorio de RemindMe que se activa con la app abierta.

La misma pantalla se abre desde dentro de cada módulo que notifica, de modo que un canal puede añadirse en el momento sin salir de la página en la que estás. Está ausente a propósito del catálogo [MCP](#mcp): ningún agent puede crear un canal ni ampliar una concesión.

### MCP {#mcp}

Permite que AI agents usen la app mediante una pasarela controlada. Se cubre en [AI agents (MCP)](/es/config/ai-agents).

### Control externo {#external-control}

Maneja la app desde un canal de chat (Telegram, Slack, Discord). Se cubre en [Control externo (chat)](/es/config/external-control).

## Voz {#voice}

Comandos de pulsar para hablar y dictado. Se cubre en [Control por voz](/es/config/voice). El micrófono solo funciona por HTTPS o en localhost.

### Voz y atajo

El motor de voz y los dos atajos.

### Comandos de voz

Tus comandos de voz.

## Datos {#data}

### Gestionar datos

Uso de almacenamiento por módulo (tablas, filas, tamaño) con el total de la base de datos, y una acción **Borrar** para eliminar de forma permanente los datos de un módulo (escribe su nombre para confirmar). Borrar no se puede deshacer.

Los módulos que guardan registros con fecha (correo, noticias, eventos del calendario, notificaciones, eventos de webhooks, historial de ejecuciones, chats del agente, eventos de bots, señales del scanner, tareas de descarga, documentos de fundamentales) tienen también **Limpiar**: elimina solo lo que es más antiguo que una edad que eliges en días, semanas, meses o años. El diálogo indica lo que conserva cada uno (correo destacado, recordatorios, workflows, velas…). Limpiar tampoco se puede deshacer.

### Caché de gráficos {#chart-cache}

Las velas que ha cargado un gráfico se quedan en este navegador, así que volver a un símbolo o recargar la página lo redibuja al instante y solo pide las velas más recientes. Dos ajustes, guardados por navegador como la propia caché:

- **Conservar las velas cargadas**: hasta cerrar la pestaña, 1 hora, 6 horas, 1 día (por defecto), 3 días o 7 días, contados desde la última vez que un gráfico escribió la serie.
- **Vaciar al cerrar sesión** (activado por defecto): cerrar sesión vacía la caché en este navegador.

### Versiones {#versioning}

Dos interruptores: **Archivos del editor** y **Estrategias**, cada uno con el número de versiones almacenadas y su tamaño. Al activar uno se avisa de que cada versión es una copia completa y la base de datos crece con cada una (las imágenes y vídeos nunca se duplican). Al desactivar uno se pregunta si conservar las versiones (ocultas hasta que lo vuelvas a activar) o eliminarlas todas. Una vez activada un área, el versionado se activa por archivo o por estrategia desde su menú de historial: consulta [Editor](/es/modules/productivity#editor) y [Backtest](/es/modules/market-data#strategies-and-custom-indicators).

### Copia y restauración

Dos pestañas, cada una con un lado de **Copia** y otro de **Restauración**:

- **Completa**: comandos `pg_dump` y `psql` listos para copiar para tu despliegue, incluidas variantes cifradas, más el estado de la copia automática en las instancias que ejecutan una.
- **Parcial**: elige los módulos que quieras, descárgalos como un solo zip y cárgalo de nuevo aquí o en otra instancia. Ambos lados se cuentan primero: lo que vas a tomar, por módulo y por tabla, y lo que contiene un archivo que cargas frente a lo que ya hay aquí.

Consulta [Copia y restauración](/es/guide/backup-restore).

## Sistema {#system}

### Actualizar app

Muestra la versión actual, consulta GitHub por una más nueva y lista los comandos de actualización que ejecutar en el host. Consulta [Actualización](/es/guide/updating).

### Registros

El almacén de registros propio de la app, con búsqueda por mensaje/destino. El **nivel de captura** define la gravedad mínima que se escribe en el almacenamiento (efecto inmediato). Los niveles inferiores capturan más detalle y usan más espacio. Aquí puedes borrar los registros almacenados.

### Tasa de API {#api-rate}

Un dashboard de las llamadas salientes a proveedores de datos externos (datos de mercado, FX, cotizaciones, feeds), contadas por día UTC: número de peticiones por proveedor, errores, respuestas de límite de tasa, límites publicados cuando se conocen y una lista de los límites alcanzados recientemente. Existe para que veas lo cerca que estás de los límites del plan gratuito de un proveedor.

**Esta página nunca limita nada**: solo observa. El [límite de peticiones propio de un connector](/es/config/connectors#request-limits) es el único límite que la app respeta, y solo en unos pocos sitios: las consultas bajo demanda del gráfico se detienen en él, las descargas de Datos históricos quedan aparcadas hasta que su ventana se renueva, los feeds en vivo por sondeo se pausan y las actualizaciones de Fundamentales esperan. En todos los demás sitios un límite informa y avisa, y el proveedor sigue siendo quien dice que no.

### Créditos

Las fuentes de datos y proyectos originales que cada módulo puede usar, incluidos los proveedores que no has configurado.

### Acerca de

Versión, enlaces del proyecto y botones para compartir.

## Legal y riesgos {#legal-risk}

Tres páginas de lectura.

### Condiciones y responsabilidad

Las condiciones de uso.

### Licencia

La licencia FSL-1.1-MIT en lenguaje claro; el archivo `LICENSE` es el texto que hace fe.

### Riesgos de trading y de datos

Riesgos de trading, de terceros y cibernéticos.

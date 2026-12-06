# Notas y organización

Los módulos del día a día: documentos, tareas, objetivos, calendario, recordatorios, más unos cuantos pensados para la disciplina del trader.

## Editor {#editor}

Un editor de documentos enriquecido al estilo Notion. Los documentos viven en un árbol de carpetas; escribe `/` para el menú de bloques.

- **Bloques**: encabezados, listas, listas de tareas, citas, bloques de código, separadores, enlaces, imágenes (subidas o por URL), vídeos (enlace de YouTube o Vimeo), color de texto, resaltado, tamaño de fuente, ancho normal o completo. Se guarda automáticamente.
- **Bases de datos**: un tipo de documento con columnas tipadas (texto, selección, URL…), visible como **tabla**, **kanban** (agrupado por una columna de selección) o **galería** (con una columna de imagen de portada). Arrastra para reordenar filas y columnas.
- **Enviar para publicación**: envía un documento a la cola de revisión de [Docs de la comunidad](/es/modules/news-research#community-docs), con el formato conservado, con idioma, categorías y crédito de autor opcional.
- **Versiones** (opcional): activa el versionado en [Ajustes → Versiones](/es/config/settings#versioning), y luego por página o base de datos desde su menú de historial. **Guardar versión** almacena una instantánea con su fecha y una nota opcional; abre una para verla en solo lectura, restaurarla (el estado restaurado se guarda como una versión nueva, anotada con la fecha de la versión restaurada) o eliminarla. El historial se abre en una ventana con una búsqueda sobre notas y fechas; la versión que coincide con el archivo actual está marcada. Las notas están limitadas a 500 caracteres. Las imágenes y vídeos no se copian: una versión apunta a las mismas subidas. Desactivar el versionado de un archivo pregunta si conservar o eliminar sus versiones. Eliminar un archivo elimina también sus versiones, tras una confirmación. Los agents con acceso de escritura al Editor pueden guardar, restaurar y eliminar versiones mediante [MCP](/es/config/ai-agents).

## Tareas {#todos}

Una lista de tareas que no estorba: tareas con fecha límite, hora, categoría y notas. Filtra por pendientes/hechas/vencidas o por categoría, ordena por fecha límite; las marcas de vencida/hoy/pronto se encargan de insistir. La **Línea de tiempo** cuenta las tareas con fecha por año, mes o día: haz clic en un tramo para acercarte y filtrar la lista a él, y en **Alejar** para volver atrás. Un widget del dashboard muestra lo que está abierto.

## Objetivos {#goals}

Objetivos con **métricas medibles**. Da a cada objetivo una fecha límite, una categoría, un color y una o más métricas con un valor actual, un objetivo y puntos. Increméntalas a medida que avanzas, o marca una métrica como alcanzada, y la finalización del objetivo sigue a los puntos. Filtra abiertos/alcanzados/vencidos o por categoría; arrastra para ordenar, u ordena por fecha límite. **Estadísticas** representa tus objetivos por estado, por fecha límite, por tiempo restante y por métricas alcanzadas, con el progreso medio y los objetivos que vencen en una semana.

## Calendario {#calendar}

Un calendario personal (año/mes/semana/día) para eventos con categoría, color, ubicación y notas. Su truco son las **superposiciones**: también puede mostrar tus **Recordatorios**, **Tareas con fecha límite** y **fechas límite de Objetivos**, cada uno activable: un solo lugar para ver la semana. Crear un evento también puede crear un recordatorio sincronizado a la hora de inicio. Guardar el evento después solo transmite lo que cambió en el evento, así que lo que cambiaste en el recordatorio en RemindMe se mantiene.

## RemindMe {#remindme}

Recordatorios, puntuales o recurrentes (con fecha de inicio, fecha de fin o número máximo), que se disparan como **notificaciones en la app** con una bandeja de notificaciones. Los recordatorios, las [rutinas](#routines) y las [programaciones del Automator](/es/modules/automator#schedules) fijan su recurrencia con el mismo selector.

- **Recordatorios vinculados**: adjunta un recordatorio a un objetivo o a una tarea y enlaza de vuelta a él. La mayoría de los demás módulos tienen un botón *Añadir recordatorio* que crea un recordatorio sin salir de la página (una fila de suscripción rellena su próxima fecha de facturación), sin enlace de vuelta. Ese botón y el widget Recordatorio del dashboard ofrecen los mismos campos que RemindMe.
- **Canales**: entrega también por **email, Telegram, Slack o Discord**, elegidos de los [canales de notificación](/es/config/settings#notifications) compartidos. Un recordatorio lista los canales concedidos a RemindMe; las credenciales y las concesiones viven en Ajustes, una vez para toda la app.

## Webhooks {#webhooks}

Da a cualquier servicio externo una URL privada para **hacer POST de alertas en OpenTraderWorld**: plataformas de gráficos y alertas, notificaciones de brokers, monitores de disponibilidad, scripts, cualquier cosa que pueda lanzar una petición HTTP. El payload se recibe y se enruta a un módulo.

- **URL privada, sin cabeceras**: cada endpoint lleva un **token de 256 bits en la ruta de la URL** (`/api/hooks/<token>`), porque muchos emisores de alertas no pueden poner una cabecera `Authorization`. Los tokens se almacenan **con hash** y se muestran **una vez** al crearlos; las búsquedas fallidas se limitan.
- **Payloads liberales**: envía texto plano o JSON; el parser acepta nombres de campo laxos, así que la mayoría de emisores funcionan sin formato especial.
- **Enrutamiento**: cada endpoint redirige su payload a un módulo de destino. Tres destinos: **[RemindMe](#remindme)**, donde un payload entrante se convierte en una notificación en la app enviada además a tus canales activados (email/Telegram/Slack/Discord); el **[Automator](/es/modules/automator)**, donde lanza una ejecución del workflow al que está vinculado el endpoint (sin ningún workflow todavía, nombra uno en el formulario: se crea vacío y queda seleccionado, y lo construyes después en el Automator); y **Datos históricos**, donde tu propio script envía barras o ticks a un [origen push](/es/modules/market-data#custom-push).
- **Registro de entregas**: se conservan las entregas más recientes por endpoint para que confirmes que un emisor te llega y veas lo que envió.

Gestiona los endpoints en **/webhooks**.

::: warning El emisor tiene que poder alcanzarte
Un webhook solo es útil si el servicio emisor puede abrir una conexión a tu host. En el modo de red `local` (y LAN plana) nada del exterior puede, y la página te avisa cuando el modo actual no es accesible desde internet. Cambia el modo en [Ajustes → Red](/es/config/network), o apunta un túnel (p. ej. Cloudflare Tunnel) al host y mantén el resto de la app privada.
:::

## Rutinas de trading {#routines}

**Listas de verificación de sesión** recurrentes: preparación previa al mercado, disciplina durante la sesión, revisión posterior al mercado. Cada una vence según el calendario que fijes: cada N días, ciertos días de la semana cada N semanas, días concretos del mes, el n-ésimo día de la semana del mes, o una fecha única. Marca elementos por día y explora días pasados. **Marcar día hecho** cuando actuaste siguiendo la rutina; el calendario de **Constancia** permite marcar cualquier día a mano, en verde (actuaste, rutina seguida) o en ámbar (actuaste, rutina saltada), y el tablero cuenta los días hechos en la semana, el mes o el año. Se incluyen listas iniciales.

## Control de Tiempo {#time}

Proyectos con **temporizadores** de inicio/parada (o rangos añadidos manualmente), **presupuestos de tiempo** opcionales con avisos de exceso, fechas de fin previstas y una **tarifa horaria** para valorar el tiempo. La pestaña **Desglose** grafica las horas registradas por día/semana/mes, filtrable por proyecto y categoría. Si un temporizador se quedó en marcha mientras la app estaba cerrada, pregunta si conservar o revertir ese tiempo. **Fijar en la barra superior** pone el temporizador de un proyecto en la barra superior, para iniciarlo o pausarlo desde cualquier página.

## Mentalidad {#mindset}

Un **check-in** diario para la psicología del trader. Responde unas preguntas antes o después de la sesión: escalas (foco, disciplina), opciones (calma / ansiedad / FOMO), texto libre. Las preguntas son **totalmente personalizables**; se incluye un conjunto inicial.

- **Panel**: cada día recibe una puntuación mental de 0 a 100, comparada con el periodo anterior. Muestra los días extremos, las respuestas inusuales, un mapa de calor de preguntas por día y el progreso por pregunta. Las palabras que se repiten en tus respuestas libres y notas del día forman una nube de palabras. La nube deja fuera las palabras de trading y cuenta las formas de una palabra (plurales incluidos) como una sola; **Palabras ignoradas** edita esa lista, y **Restaurar valores por defecto** vuelve a poner la de serie.
- **Puntuación**: en Plantillas, cada pregunta de escala o de opción indica si más alto o más bajo es mejor. Las etiquetas y el texto libre nunca se puntúan.
- **Mentalidad vs trading**: elige un diario para comparar tu puntuación, etiquetas y palabras con su P&L diario. Un día con solo operaciones abiertas no cuenta ni como ganancia ni como pérdida.
- **Historial**: una fila por día, despliega un día para releer sus respuestas.
- **Día en el diario**, en el check-in del día, abre el informe de ese día en el [Trading Journal](/es/modules/journal#day-report), que enlaza de vuelta aquí.

## Biblioteca de prompts {#prompt-store}

Una biblioteca para los **prompts de IA** que reutilizas: resúmenes de mercado, preguntas de journaling, plantillas de investigación. Los prompts se muestran como una cuadrícula de viñetas (nombre, etiquetas, último guardado) con una búsqueda sobre nombre, etiquetas y cuerpo.

- **Etiquetas**: añade etiquetas libres en el editor; filtra la cuadrícula con la barra de etiquetas.
- **Valorar y filtrar**: da a un prompt un pulgar arriba o abajo y filtra rápidamente por cualquiera de los dos.
- **Historial de versiones**: se conserva cada guardado; abre el **Historial** de un prompt para previsualizar cualquier revisión anterior y **volver** a ella (la restauración se guarda como una versión nueva, así que no se pierde nada).
- **Duplicar**: bifurca un prompt para crear una variante.

# Modo demo

Hay un sandbox público en **[demo.opentraderworld.com](https://demo.opentraderworld.com)**: la app real, con datos de ejemplo, compartida por todos y restablecida cada **15 minutos**. Nada que instalar, nada para registrarse; entras con la sesión iniciada como `demo`.

Esta página explica qué es ese modo, para que sepas qué estás viendo, y para que puedas ejecutar uno tú mismo si quieres enseñar la app a alguien.

## Qué es

El modo demo es una postura que adopta el backend cuando arranca con `OTW_DEMO=1`. **Nunca se activa de forma implícita**: una instalación normal no se ve afectada por nada de lo que sigue.

- **La base de datos se restablece cada cuarto de hora.** La semilla se restaura desde una plantilla, así que todo lo que cambies desaparece en el minuto :00, :15, :30 o :45. El banner de la app cuenta atrás hasta el siguiente.
- **Entras automáticamente** con la cuenta `demo`. No hay contraseña que adivinar ni cuenta que crear.
- **Todos comparten una base de datos.** Las operaciones, notas y conversaciones de otros visitantes son visibles, y las tuyas son visibles para ellos. No escribas nada que no publicarías.

## Qué está bloqueado

La puerta es de **denegación por defecto**: una petición debe coincidir con una lista de permitidos explícita o se rechaza con `demo_disabled`. Una ruta en la que nadie pensó queda cerrada, no abierta, la misma regla que sigue el [catálogo MCP](/es/config/ai-agents).

A grandes rasgos (ejemplos, no la lista completa):

| Bloqueado | Solo lectura | Completo |
|---|---|---|
| Configuración inicial, cierre de sesión, cuenta y contraseña, red, copia de seguridad, actualización, borrado de datos, instalar/desvincular módulos, **la bóveda**, brokers, paper trading, control externo, webhooks entrantes (`/api/hooks`), el propio endpoint MCP, canales de notificación, instalación de FinanceDatabase, descargas de proveedores | **El Automator**, **Bots de trading**, el módulo Webhooks, connectors de datos, feeds, archivos, carteras de gestores, ajustes y tokens MCP, tasa de API, datasets almacenados, proveedores del agent, memorias y skills | Journal, backtest, cuant, portfolios, calendario, tareas, objetivos, editor y bases de datos, prompts, recursos, suscripciones, taxcalc, control de tiempo, dashboard, búsqueda, chat del agent |

Así que puedes registrar una operación, ejecutar un backtest y hablar con el asistente; no puedes cambiar el modo de red, generar un token, volcar la base de datos ni hacer que la máquina consulte a un proveedor de pago en tu nombre.

Tres de ellos merecen una palabra:

- **La bóveda** está cerrada del todo. Es el único almacén cuyo propósito entero es guardar credenciales, y esta base de datos es compartida y pública.
- **El Automator** es de solo lectura: el grafo, sus revisiones guardadas y su historial de ejecuciones se pueden consultar, pero guardar, probar, ejecutar o programar un workflow responde `demo_disabled`. Un workflow llega a todo lo que su token concede y puede llamar a cualquier URL, justo lo que un sandbox público no debe ofrecer.
- **Bots de trading** es de solo lectura: dos bots de ejemplo en una cuenta paper de demo, uno reducido por su protección y otro pausado por la suya, muestran la página de un bot. Ninguno está armado ni se ejecuta, y crear, ejecutar o armar un bot responde `demo_disabled`.

Los mensajes de chat también están limitados a 2000 caracteres.

## Cuotas por visitante

Los endpoints costosos cuestan dinero real, así que cada uno lleva **dos** presupuestos: una porción por visitante y un techo global encima. Solo por IP no limitaría el gasto; solo global permitiría que un visitante con un script bloqueara a todos los demás.

| | Por visitante | En toda la demo | Ventana |
|---|---|---|---|
| **Ejecuciones del agent** | 3 | 8 | 10 minutos |
| **Ejecuciones del agent** | 10 | 40 | 24 horas |
| **Backtests y barridos** | 10 | 30 | 10 minutos |
| **Lecturas de series de gráficos** | 120 | 600 | 10 minutos |

El asistente se ejecuta con una **clave compartida fijada a un modelo gratuito**, resuelto al arrancar; la memoria a largo plazo y los servidores MCP externos están desactivados.

## Ejecutar la tuya

La demo tiene su propio stack en `deploy/demo/`, separado de una instalación normal. Se construye desde el código fuente, así que necesita un clon completo del repositorio. Tras la copia, rellena `POSTGRES_PASSWORD` (`openssl rand -hex 24`) y `OTW_SECRET_KEY` (`openssl rand -hex 32`) en `.env`: sin ellos compose se niega a arrancar.

```bash
cd deploy/demo
cp .env.example .env                              # throwaway values only
docker compose -f docker-compose.demo.yml up -d --build
./reset.sh --init                                 # build the seed template once, then reset
```

Después, restablécela cada 15 minutos desde el crontab del host, en cada cuarto de hora, para que coincida con la cuenta atrás que muestra la app:

```
*/15 * * * * /path/to/deploy/demo/reset.sh
```

Reconstruye también la plantilla de la semilla una vez por semana. Los precios, las velas, las noticias y las fechas relativas son los del día en que se construyó, y el restablecimiento de cada cuarto de hora solo la restaura:

```
7 4 * * 0 /path/to/deploy/demo/reset.sh --init
```

Ese stack ejecuta core con `OTW_DEMO=1`. Dos claves opcionales van en `deploy/demo/.env`: `OTW_DEMO_LLM_KEY`, la clave compartida de OpenRouter con la que funciona el asistente, y `OTW_DEMO_AV_KEY`, una clave de Alpha Vantage que activa el feed de sentimiento de noticias (se lee al construir la semilla). Sin la primera el asistente no puede responder; sin la segunda ese feed sigue desactivado.

Por defecto, Caddy publica los puertos 80 y 443 en todas las interfaces (`0.0.0.0`). Para una prueba local, define `OTW_DEMO_BIND=127.0.0.1` y otros puertos con `OTW_DEMO_PORT` y `OTW_DEMO_HTTPS_PORT`. Para alojarla en público, `OTW_DOMAIN` es el nombre de host público (Caddy obtiene entonces un certificado de Let's Encrypt) y `OTW_IMAGE_TAG` fija una etiqueta de imagen publicada en lugar de `latest`. `deploy/demo/.env.example` describe cada línea.

Fuera de ese stack, las mismas piezas son:

```bash
OTW_DEMO=1        # in the core service's environment
otw-core --seed-demo   # once, against a scratch database
```

La semilla es pública: viene en el repositorio, no contiene secretos y se interrumpe si ya existe un usuario `demo`. El restablecimiento es una restauración con `CREATE DATABASE … TEMPLATE` dirigida desde el host, no por la app.

::: warning No apuntes el modo demo a tus datos
La semilla escribe en lo que nombre `DATABASE_URL`, y el restablecimiento restaura por encima. Usa una base de datos de pruebas.
:::

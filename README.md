# BCV API

API dedicada para consultar las tasas de cambio publicadas por el Banco Central de Venezuela (BCV). Incluye:

- Tasas de **USD, EUR, CNY, TRY y RUB**.
- Histórico por moneda.
- Actualización programada del BCV.
- API keys administradas desde un panel web.
- Scopes `rates:read` y `rates:refresh`.
- Panel con dashboard y estado de las consultas al BCV.

## Stack

- Rust 1.99 + Laravel Rust 0.1
- PostgreSQL 19
- Valkey 9 (sesiones, caché, locks y cola)
- MiniJinja + Tailwind CSS 4 + Vite
- Nginx
- Docker Compose (desarrollo local)

## Requisitos

- Docker y Docker Compose
- Make (opcional)

No necesitas Rust ni Node en el host: todo corre en contenedores.

## Arranque

```bash
cp .env.example .env
make build
make key
make up
make migrate
```

Abrir:

- Panel: <http://localhost:8030/admin>
- API: <http://localhost:8030/api/v1/rates>
- OrbStack: <https://web.bcv-api.orb.local>
- Vite: <http://localhost:5174>
- PostgreSQL: `127.0.0.1:5434`
- Valkey: `127.0.0.1:6381`

Crea el administrador y la primera API key:

```bash
make admin
make key-create ARGS='--name=monaca-web --scopes=rates:read'
```

`make key-create` imprime la key una sola vez. Guárdala; no se vuelve a mostrar.

## Comandos

| Comando | Descripción |
|---|---|
| `make up` | Levanta app, Vite, PostgreSQL, Valkey, worker, Nginx y scheduler |
| `make build` | Construye las imágenes |
| `make down` | Detiene el stack |
| `make restart` | Reinicia app, Nginx, scheduler y worker |
| `make ps` | Estado de los contenedores |
| `make logs` | Logs de app, Nginx, scheduler y worker |
| `make shell` | Shell dentro de la app |
| `make db-shell` | `psql` contra la base |
| `make valkey-shell` | `valkey-cli` contra Valkey |
| `make worker-logs` | Logs del worker de la cola |
| `make key` | Genera `APP_KEY` |
| `make migrate` | Aplica migraciones |
| `make fresh` | Reconstruye la base |
| `make admin` | Crea o actualiza el administrador |
| `make key-create ARGS='...'` | Crea una API key desde CLI |
| `make fetch` | Consulta el BCV manualmente |
| `make fetch ARGS='--queued'` | Encola la consulta al BCV |
| `make schedule` | Levanta el contenedor del scheduler |
| `make test` | Pruebas de Rust |
| `make fmt` | Formatea Rust |
| `make clippy` | Linter de Rust |
| `make check` | Typecheck de TypeScript |
| `make assets` | Compila los assets de producción |
| `make clean-dry-run` | Muestra qué limpiaría Cargo |
| `make clean` | Limpia los artefactos del workspace |
| `make clean-cache` | Borra las cachés de Cargo y reinicia |

Valkey usa AOF y el volumen `bcv-api_valkey-data`. `make down` conserva PostgreSQL y Valkey; `docker compose down -v` borra ambos. `make fresh` reconstruye solo PostgreSQL: no limpia sesiones, caché ni cola de Valkey.

`make up` sustituye a `laravel dev` en este stack Docker. La app y el worker usan `cargo watch`, así que se reconstruyen y reinician al cambiar el código. El scheduler no vigila cambios: reinícialo con `make restart` si modificas su configuración.

## API

Todas las rutas de `/api/v1` requieren `X-API-Key` o `Authorization: Bearer <key>`.

| Método | Ruta | Scope | Descripción |
|---|---|---|---|
| `GET` | `/api/v1/rates` | `rates:read` | Última tasa de las 5 monedas |
| `GET` | `/api/v1/rates/{currency}` | `rates:read` | Última tasa de una moneda |
| `GET` | `/api/v1/rates/{currency}/history` | `rates:read` | Histórico con `from`, `to`, `page`, `per_page` |
| `POST` | `/api/v1/rates/refresh` | `rates:refresh` | Fuerza una consulta al BCV |
| `GET` | `/api/v1/status` | `rates:read` | Último fetch y estado de frescura |
| `GET` | `/up` | — | Health check |

Ejemplo:

```bash
curl -H "X-API-Key: bcv_..." http://localhost:8030/api/v1/rates
```

Respuesta:

```json
{
  "data": [
    {
      "currency_code": "USD",
      "rate": "936.96040000",
      "rate_date": "2026-12-08",
      "fetched_at": "2026-12-08T15:00:00Z",
      "is_stale": false
    }
  ],
  "meta": {
    "source": "bcv",
    "source_url": "https://www.bcv.org.ve/",
    "stale_after_hours": 72,
    "generated_at": "2026-12-08T15:01:00Z"
  }
}
```

## Panel

- `/admin/login`: acceso con email y contraseña.
- `/admin`: dashboard con estado del BCV y keys recientes.
- `/admin/api-keys`: listar, crear, rotar, revocar y eliminar keys.
- `/admin/status`: tasas actuales, último fetch, historial y botón "Actualizar ahora".
- `/admin/activity`: registro de actividad con usuario, entidad y cambios.
- `/admin/users`: listar, buscar, crear, editar, activar/desactivar y eliminar usuarios.
- `/admin/profile`: editar los datos del usuario autenticado y cambiar su contraseña.

El avatar del topbar abre el menú de usuario con “Mi perfil” y “Cerrar sesión”.

El panel usa el logo de Monaca en el sidebar, login y home. El favicon usa solo la espiga que forma la M.

La key completa solo se muestra una vez al crearla o al rotarla. Se guarda únicamente su hash SHA-256.

## Usuarios

Todos los usuarios activos son administradores del panel. La columna `active` permite deshabilitar el acceso sin eliminar la cuenta.

- Un usuario inactivo no puede iniciar sesión.
- Si se desactiva un usuario con sesión abierta, se cierra su sesión en la siguiente petición.
- No puedes desactivar ni eliminar tu propia cuenta.
- Debe quedar al menos un usuario activo.
- Al eliminar o desactivar un usuario, sus sesiones dejan de ser válidas.
- La contraseña es opcional al editar: si se deja vacía, se conserva la actual.
- En `Mi perfil`, cambiar la contraseña exige la contraseña actual e invalida las sesiones en otros dispositivos.

Las sesiones, la caché y la cola se guardan en Valkey. Las tablas `sessions`, `cache` y `jobs` de PostgreSQL quedan sin uso, pero se conservan por las migraciones por defecto de Laravel Rust. `failed_jobs` sigue activa para los jobs que fallan.

## Scopes

| Scope | Permite |
|---|---|
| `rates:read` | Consultar tasas, histórico y estado |
| `rates:refresh` | Forzar actualización del BCV |

Una key puede tener uno o ambos.

## Actualización del BCV

El comando `bcv:fetch` consulta `https://www.bcv.org.ve/`, valida la fecha y las tasas, y hace upsert en `exchange_rates`.

El scheduler corre cada 6 horas de lunes a viernes (`00:00`, `06:00`, `12:00` y `18:00` UTC). Cada ejecución encola el job `bcv.fetch`; el worker lo procesa en segundo plano con hasta 3 intentos. El lock `bcv-sync` en Valkey evita que el scheduler, el worker y el panel consulten el BCV al mismo tiempo.

También puedes ejecutar `make fetch` o usar el botón del panel. Esas dos acciones siguen siendo síncronas para mostrar el resultado de inmediato. Si prefieres encolarla, usa `make fetch ARGS='--queued'`.

Si el BCV no responde o cambia su HTML, se registra el fallo en `exchange_rate_fetches` y se conserva la última tasa disponible.

La cadena TLS del BCV no siempre valida con `rustls` (el servidor no envía el intermedio correcto). El cliente intenta primero con verificación y, si falla por certificado, reintenta únicamente esa petición sin verificación, dejando un warning. `BCV_TLS_INSECURE=true` fuerza ese modo desde el inicio.

## Variables de entorno

```dotenv
APP_NAME="BCV API"
APP_ENV=local
APP_KEY=
APP_DEBUG=true
APP_URL=http://localhost:8030

DB_CONNECTION=postgres
DATABASE_URL=postgres://monaca:MonacaDev2026!@db:5432/bcv_api

SESSION_DRIVER=redis
SESSION_LIFETIME=120
SESSION_SECURE_COOKIE=false

CACHE_STORE=redis
QUEUE_CONNECTION=redis

REDIS_URL=redis://valkey:6379
REDIS_CACHE_DB=1
REDIS_QUEUE_CONNECTION=default
REDIS_QUEUE=default

BCV_URL=https://www.bcv.org.ve/
BCV_TIMEOUT=10
BCV_RETRY_TIMES=2
BCV_STALE_AFTER_HOURS=72
BCV_TLS_INSECURE=false

APP_PORT=8030
DB_FORWARD_PORT=5434
VALKEY_FORWARD_PORT=6381
VITE_PORT=5174
TZ=America/Caracas
```

Si usas OrbStack, define `APP_URL` con el dominio de OrbStack, por ejemplo `https://web.bcv-api.orb.local`. Vite permite como orígenes `localhost`, `127.0.0.1` y `*.orb.local` para cargar los assets en desarrollo.

Docker está configurado solo para desarrollo local. Para desplegar en producción, compila el binario con `cargo build --release`, genera los assets con `npm run build` y sirve la aplicación con el mecanismo que uses (por ejemplo, un servicio del sistema detrás de Nginx).

En un entorno real ajusta:

- `APP_ENV=production`
- `APP_DEBUG=false`
- `SESSION_SECURE_COOKIE=true`
- `APP_URL` con el dominio real.

El scheduler se ejecuta con `schedule:work`. Si prefieres cron del host:

```cron
* * * * * cd /app && ./bcv-api schedule:run >> /dev/null 2>&1
```

## Seguridad

- Las API keys se guardan como hash SHA-256; nunca en texto plano.
- La key completa se muestra una sola vez.
- Revocar una key es inmediato: el middleware consulta la base en cada request.
- El panel usa sesión, CSRF y rate limit de login.
- Las rutas del panel llevan `noindex`.
- Valkey no se publica fuera de `127.0.0.1` y no tiene contraseña en desarrollo.
- `BCV_TLS_INSECURE` solo debe usarse si el BCV vuelve a romper su cadena TLS.

## Pruebas

```bash
make test
```

Las pruebas usan `refresh_database` de Laravel Rust: cada test recibe una copia aislada de PostgreSQL. Además, `src/testing.rs` fuerza `SESSION_DRIVER=memory`, `CACHE_STORE=memory` y `QUEUE_CONNECTION=sync`, así que las pruebas no necesitan Valkey.

## Agentes de IA

El proyecto incluye:

- `AGENTS.md`: contexto, comandos y convenciones para agentes.
- `CLAUDE.md`: importa `AGENTS.md`.
- `.agents/skills/`: skills para modelos, validación, autenticación, colas, pruebas y actualizaciones.

La documentación del framework instalado se localiza con:

```bash
./.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh
```

# iFreeSftp

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Русский](README.ru.md) | Español | [日本語](README.ja.md) | [Deutsch](README.de.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Português (Brasil)](README.pt-BR.md)

Cliente SFTP de escritorio para Windows y Linux — dos paneles, múltiples pestañas, rápido, seguro y totalmente gratis. Implementación nativa en Rust + egui, un solo archivo, sin runtimes incluidos.

![Version](https://img.shields.io/badge/version-0.9.4-4C8BF5) ![License](https://img.shields.io/badge/license-AGPL--3.0-4C8BF5) ![Platform](https://img.shields.io/badge/platform-Windows_%7C_Linux-4C8BF5)

Sitio web <https://ifrees.top> · Descargas <https://github.com/iFreeshine/iFreeSftp/releases> · Obtener un código de registro <https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115>

> **Gratis para siempre**: todas las funciones son y seguirán siendo gratuitas para todos los usuarios. La insignia de colaborador es solo una marca honorífica voluntaria: no desbloquea ni restringe nada.
>
> **Licencia**: publicado bajo [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html). Este repositorio es una **instantánea pública del código fuente**: el código de módulos privados (registro, actualizaciones, etc.) se excluye deliberadamente. Compilar desde este código funciona sin pasos extra (sin entrada de activación; véase «Compilar»). La instantánea se publica para mostrar y bifurcar, y **no se garantiza que coincida con la aplicación publicada**.

---

## Capturas de pantalla

| | |
|---|---|
| ![Dos paneles, tema oscuro](docs/screenshots/1.png) | ![Dos paneles, tema claro](docs/screenshots/2.png) |
| ![Importación de sesiones](docs/screenshots/3.png) | ![Sumas de comprobación](docs/screenshots/4.png) |

## Por qué iFreeSftp

- **Transferencias ultrarrápidas de carpetas completas** — los directorios que superan el umbral se empaquetan en el servidor como un único flujo tar y se desempaquetan al llegar: un árbol de 10 000 archivos viaja en un solo viaje en lugar de negociar archivo por archivo; subidas, descargas y remoto→remoto en el mismo host reciben el mismo tratamiento, con retorno automático a archivo por archivo, reanudación por bytes y verificación hash opcional tras la transferencia (SHA-256/512/SM3, calculada localmente y en el servidor) para detectar corrupción a tiempo
- **Decisiones de conflicto archivo a archivo** — el diálogo de sobrescritura es una lista de verificación: marca exactamente qué archivos sobrescribir y deja el resto desmarcado, con selección total para el lote; los elementos cuyo destino es más nuevo que el origen empiezan desmarcados, así que un solo archivo cambiado nunca te obliga a elegir todo o nada
- **Dos paneles, pestañas múltiples estilo IDE** — ambas ventanas de carpetas alojan pestañas independientes (locales o remotas): trabaja con varios hosts a la vez sin saltar entre ventanas
- **Servidor MCP integrado** — conecta tu asistente de IA a tus servidores: clientes MCP como Claude Desktop y Cursor navegan directorios remotos y mueven archivos a través de tus hosts ya configurados, con lista blanca de rutas, confirmación de borrado en dos fases y un registro de auditoría completo (véase [docs/mcp.md](docs/mcp.md), en inglés)
- **Importación de hosts en un clic** — ¿vienes de WinSCP, FileZilla, PuTTY o del config de OpenSSH? Tus hosts vienen contigo: primero el consentimiento, luego un escaneo local, previsualización con detección de duplicados y marca lo que importar; solo viajan los datos de conexión, las contraseñas nunca se leen
- **Seguro por defecto** — la huella del host se confirma en la primera conexión (SHA256) y queda fijada; un cambio de clave del servidor se rechaza de inmediato para frenar ataques de intermediario; las contraseñas se guardan cifradas; todo enlace enviado desde el servidor (avisos, actualización, compra) pasa por un estricto guardián http(s) antes de abrirse
- **Editor integrado con edición remota y guardado de vuelta** — descarga una copia temporal, edita, guarda y se sube sola; la detección de conflicto mtime te avisa si el archivo cambió mientras tanto
- **Ergonomía de gestor de archivos real** — transferencia por arrastrar y soltar, selección con lasso, comparación de archivos en navegación sincronizada, cola de transferencias con progreso por archivo y reintentos
- **Herramientas de servidor a mano** — rejilla chmod con lectura en vivo, sumas de comprobación en el servidor, consola de comandos del host con registro completo de sesión; para borrar directorios se prefiere `rm -rf` en el servidor (con retorno a recursión SFTP)
- **Gestión de conexión cuidadosa** — tiempos límite de conexión y operación, reintentos con retardo, keep-alive; los errores aparecen en la barra de estado y en el panel de registro, sin bloqueos eternos
- **Un solo archivo, sin instalación** — un archivo portátil sin runtime: un exe de Windows cuya tabla de importación solo contiene DLL del sistema, o un tar.gz de Linux; temas claro/oscuro, interfaz multilingüe conmutable en ejecución

## Comparación con alternativas

Cómo se mide iFreeSftp frente a los clientes SFTP más usados de Windows (elaborada con la documentación pública de cada fabricante, octubre de 2026 — correcciones bienvenidas vía issue):

| | iFreeSftp | WinSCP | FileZilla | MobaXterm |
|---|---|---|---|---|
| Licencia | AGPL-3.0, gratis | GPL, gratis | GPL, gratis | Freemium (Home limitada, Pro de pago) |
| Dos paneles, pestañas independientes en **ambos** lados | ✓ | pestañas solo de sesiones, paneles fijos | paneles fijos, sin pestañas | pestañas de terminal + navegador SFTP lateral |
| Remoto→remoto directo en el servidor | △ planificado — las copias en el mismo host pasan hoy por tu máquina como un único flujo empaquetado (tar) | retransfiere archivo por archivo a través de tu PC | ✗ no soportado | ✗ no soportado |
| Edición remota con subida automática | ✓ | ✓ | △ pregunta al guardar | △ vía navegador SFTP |
| Comparación de dos carpetas con navegación sincronizada | ✓ | ✓ (synchronize) | ✗ | ✗ |
| Sumas de comprobación en el servidor (SHA-256/512, SM3) | ✓ (SM3 solo vía openssl del servidor) | ✓ | ✗ | ✗ |
| Exe único portable, sin instalación | ✓ | ✓ | △ | ✓ |
| Servidor MCP integrado (integración con IA) | ✓ | ✗ no integrado | ✗ | ✗ |

## Descarga

Consigue el último `iFreeSftp-vX.Y.Z-win-x64.zip` en la página de [GitHub Releases](https://github.com/iFreeshine/iFreeSftp/releases) o en [ifrees.top](https://ifrees.top):

```
ifreeSftp.exe           # un solo exe — eso es todo (sin runtime, sin DLL que incluir)
```

Descomprime en cualquier carpeta y ejecuta `ifreeSftp.exe`. O compila desde el código fuente (abajo).

> Descarga solo desde los enlaces anteriores; las copias reempaquetadas por terceros no garantizan integridad.

## Capturas de pantalla

<!-- TODO: capturas pendientes de la interfaz Rust — ver MIGRATION.md §7. No reutilizar las capturas de C#/WinUI 3. -->

## Compilar desde el código fuente

Requisitos: Windows y [Rust](https://rustup.rs) (toolchain fijado por `rust-toolchain.toml`).

```powershell
.\build.ps1 build      # Compilación Debug (compila sin pasos extra)
.\build.ps1 test       # cargo test
.\build.ps1 run        # Compilar y ejecutar
.\build.ps1 release    # Compilación Release de verificación -> release\ifreeSftp-<ver>-win64.exe (ejeca comprobaciones de versión antes; NO es un artefacto de publicación — los builds de lanzamiento salen del repositorio privado)
.\build.ps1 clean      # Limpiar
```

Nota: la verificación de códigos de registro sin conexión requiere un módulo cerrado que **no está en este repositorio**; una compilación hecha desde este código simplemente no tiene entrada de activación. **La aplicación publicada (Windows 64 bits, Microsoft Store, Linux) se compila desde el repositorio privado de desarrollo e incluye siempre el registro** — esta instantánea pública no tiene por qué coincidir.

## Estructura del repositorio

```
ifreeSftp/                     # Workspace de Rust (src/ + build.rs + Cargo.toml + toolchain fijado)
tools/
└── check-version.ps1          # Control de coherencia de versiones (Cargo.toml <-> insignia README <-> CHANGELOG)
.github/workflows/build.yml    # CI: compilación + pruebas en push/PR
docs/screenshots/              # Capturas de pantalla
build.ps1                      # Script de compilación
MIGRATION.md                   # Reglas de actualización y publicación de este repositorio (leer antes de cambiar)
```

## Funciones

| Módulo | Lo esencial |
|---|---|
| Ventana principal | **Dos paneles + pestañas múltiples**: cada lado aloja pestañas independientes (barra estilo IDE); por pestaña, navegación local o conexión remota; cola de transferencias, panel de comandos/registro del host |
| Conexión | russh (backend ring), autenticación por contraseña o clave privada (OpenSSH/PEM), keep-alive |
| Gestor de hosts | Tarjetas de host: añadir/editar/duplicar/eliminar, clic para conectar, resaltado del activo |
| Importación de sesiones | Importa en un clic desde WinSCP (INI/registro), el gestor de sitios de FileZilla, PuTTY, `~/.ssh/config` de OpenSSH y el archivo propio de iFreeSftp; asistente que pide consentimiento primero, previsualiza y detecta duplicados; contraseñas y comandos post-login nunca se importan — solo los datos de conexión |
| Seguridad de conexión | Confirmación de huella del host (SHA256) en la primera conexión, recordada después; un cambio de clave del servidor se rechaza al instante (protección MITM) |
| Tiempos límite y reintentos | Tiempo límite de conexión, por operación (errores visibles en la barra de estado y el registro), máximo de reintentos, retardo entre ellos, intervalo keep-alive |
| Transferencia | Arrastrar y soltar y menú contextual; los directorios que superan el umbral se empaquetan en un flujo tar (con retorno por archivo); transferencias reanudables; cola con pestañas de espera/fallos y reejecución completa; protección contra bucles y 128 niveles de profundidad |
| Verificación tras transferir | Hash opcional en ambos lados (SHA-256/512/SM3): siempre local, y en el servidor por el canal exec cuando esté disponible; los archivos con discrepancia se marcan como fallidos; si un lado no puede calcular el hash, se omite la verificación de ese archivo (ver matriz de capacidades) |
| Ajustes | Categorías (apariencia/conexión/editor/transferencia/registro), aplicación en vivo, persistidos como JSON en `%LOCALAPPDATA%\iFreeSftp\` |
| Insignia de colaborador | Activación con código en la versión publicada desde ifrees.top (verificación ECDsa P-256 sin conexión), insignia dorada «Supporter», avisos remotos (la activación no está en compilaciones desde este repositorio); el registro no cambia ninguna función |
| Localización | 繁體中文/简体中文/English/日本語/Русский/Español conmutable en ejecución, más paquetes de idioma comunitarios vía `locales\*.toml` junto al exe; todas las cadenas traducidas |
| Temas | Oscuro / claro |
| Edición de archivos | Editor integrado: menú «Editar» que detecta el contenido (sondeo de los primeros 8 KB, no listas de extensiones), números de línea, búsqueda, deshacer; editor externo soportado |
| Edición remota | Descarga de copia temporal + subida automática al guardar; detección de conflicto mtime con diálogo de confirmación; limpieza temporal por host |
| Menús contextuales | Menú local completo (transferir al otro lado, editar, renombrar, eliminar, nueva carpeta/archivo, actualizar); el menú remoto añade rejilla chmod con lectura en vivo y sumas SHA-256/SHA-512/SM3 |
| Comparación de archivos | Con navegación sincronizada activa; alinea ambas listas por nombre y resalta las filas presentes solo en un lado (precaución) y las que difieren en tamaño/mtime (crítico) |
| Selección con lasso | Selección arrastrando en ambas listas, Ctrl para añadir |
| Servidor MCP | Servidor MCP (Model Context Protocol) integrado en las versiones publicadas: 18 herramientas que cubren sesiones, navegación, transferencia y borrado; lista blanca de rutas (`allow_roots`), límites de frecuencia, borrado en dos fases con token de confirmación, registro de auditoría — véase [docs/mcp.md](docs/mcp.md) (inglés) |

## Arquitectura

Aplicación de escritorio sin backend en servidor; un crate de workspace:

- **UI**: egui 0.37 / eframe — `src/ui/` (paneles, diálogos, panel de hosts, ajustes, ventana del editor, asistente de importación)
- **SSH/SFTP**: russh 0.65 (backend ring) + russh-sftp 3.0; un hilo de trabajo dedicado ejecuta un runtime tokio de hilo único, y el hilo de la UI intercambia comandos/eventos por canales sin bloquear jamás el fotograma
- **Transferencia**: trabajador de cola con modo de directorio acelerado por tar, reanudación, verificación posterior, recorrido de directorios con pila explícita y guardas de bucle/profundidad
- **Registro**: la verificación ECDsa P-256 sin conexión vive en un módulo cerrado ajeno a este repositorio (ver nota de capacidades)
- **Runtime**: Rust `x86_64-pc-windows-gnu`, enlazado CRT autosuficiente — la tabla de importación solo contiene DLL del sistema de Windows

## Matriz de capacidades (redacción pública)

Donde el comportamiento difiere de la edición C# o de expectativas simples, manda esta tabla:

| Capacidad | Estado | Notas |
|---|---|---|
| Conservación del mtime por archivo | **Soportada** | Las subidas fijan el mtime remoto (SFTP SETSTAT); las descargas restauran el mtime local; las transferencias tar llevan mtime de forma nativa; interruptor en Ajustes de transferencia («Conservar la fecha de modificación tras transferir») |
| Conservación del mtime en transferencias tar | Soportada | los archivos tar llevan mtime/permisos de forma nativa, en ambas direcciones |
| Decisiones de conflicto de transferencia | Por elemento | El diálogo de sobrescritura es una lista por archivo: marca para sobrescribir, desmarca para omitir, con selección total; los elementos con destino más nuevo van desmarcados por defecto; cancelar descarta todo el lote pendiente |
| Estructura de la verificación tras transferir | Doble lado | El lado local se calcula siempre (M-11, incluido SM3); el lado del servidor depende del canal exec — si uno no puede producir hash, se omite la verificación de ese archivo |
| SM3 | **Soportado localmente** | Implementación de streaming de GB/T 32905-2016 incluida (`src/sm3.rs`, cero dependencias nuevas, vectores del apéndice A del estándar); el SM3 en servidor funciona vía `openssl dgst -sm3` cuando existe |
| Hash en servidores Windows | No soportado | Shell no POSIX; el menú de sumas de comprobación queda desactivado |
| Claves privadas `.ppk` | No soportado | russh solo lee claves OpenSSH/PEM |
| hosts.json dañado | Copia con marca de tiempo | El archivo ilegible se copia tal cual a `hosts.json.corrupt-{timestamp}.bak`, un aviso rojo en el panel de hosts indica dónde quedaron los datos y la parte legible se carga igualmente |

## Registro / insignia de colaborador

Ajustes → Registro (versiones publicadas): código de registro verificado sin conexión, insignia dorada «Supporter», avisos remotos. **El registro no cambia ninguna función** — la insignia es puramente honorífica. La verificación es totalmente sin conexión (ECDsa P-256). Una compilación desde este repositorio no tiene entrada de activación.

## Patrocinar

Si iFreeSftp te ahorra tiempo, un patrocinio pequeño mantiene el desarrollo — e incluye la insignia dorada **Supporter** en la app:

- Internacional: [Ko-fi Commissions](https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115) — pide un código de registro directamente
- China continental: [爱发电 · artículo de código de registro](https://afdian.com/item/3a69f926c4ac11f1878052540025c377) (WeChat / Alipay; los detalles completos pueden requerir iniciar sesión)

Tras patrocinar, abre una solicitud en Ko-fi Commissions o 爱发电 con el nombre que quieres en la insignia; el autor te envía un código de registro firmado (ver Ajustes → Registro).

## Licencia

[GNU AGPL-3.0](LICENSE) — Copyright © 2026 [ifrees.top](https://ifrees.top)

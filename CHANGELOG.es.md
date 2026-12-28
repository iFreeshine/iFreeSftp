# Registro de cambios

[English](CHANGELOG.md) | [简体中文](CHANGELOG.zh-CN.md) | [繁體中文](CHANGELOG.zh-TW.md) | [Русский](CHANGELOG.ru.md) | Español | [日本語](CHANGELOG.ja.md) | [Deutsch](CHANGELOG.de.md) | [한국어](CHANGELOG.ko.md) | [Français](CHANGELOG.fr.md) | [Português (Brasil)](CHANGELOG.pt-BR.md)

## [0.9.6] - 2026-12-28

### Añadidos

- Negociación prioritaria de intercambio de claves poscuántico: `mlkem768x25519-sha256` colocado primero en el orden de negociación
- Metadatos del ejecutable de Windows completados; manifiesto `asInvoker` mejorado; icono actual de la aplicación conservado

### Cambios

- Actualización de dependencias
- Mejoras de interfaz

## [0.9.5] - 2026-12-21

### Añadidos

- Resaltado de sintaxis en el editor integrado (syntect + two-face, más de 100 lenguajes; paletas Nord oscura / InspiredGitHub clara; los archivos de más de 1 MiB o 20 000 líneas vuelven a texto plano)

### Correcciones

- Ajustes de la interfaz

## [0.9.4] - 2026-12-07

### Cambios

- Actualización de dependencias: egui 0.38, russh 0.66.1 (con dos correcciones de seguridad), russh-sftp 4.0, wgpu 30.0.2; toolchain de Rust 1.100.1

### Correcciones

- Los mensajes de la interfaz quedan ahora cubiertos por completo por el diccionario de idiomas en las seis lenguas
- Cerrar la última pestaña del panel izquierdo se comporta ahora como en el derecho (vuelve a la guía de estado vacío)

## [0.9.3] - 2026-12-02

### Añadidos

- Cuatro idiomas más de interfaz: Traditional Chinese, Русский, Español, 日本語; la app sigue el idioma del sistema en el primer arranque
- Los paquetes de idioma comunitarios externos (`locales\*.toml` junto al exe) pueden añadir un idioma o afinar las traducciones integradas
- Aviso de confirmación antes de eliminar un host
- Ahora aparece un diálogo cuando falla el arranque del editor externo

### Cambios

- Refinamientos de la interfaz

### Correcciones

- Los elementos de la interfaz mantienen el idioma elegido tras cambiarlo
- Los menús contextuales de los cuadros de texto no funcionaban en el panel de hosts ni en las páginas de ajustes

## [0.9.2] - 2026-11-24

### Añadidos

- Servidor MCP integrado (`ifreesftp mcp`, stdio): los clientes MCP pueden navegar directorios remotos y transferir archivos a través de los hosts ya configurados; las herramientas basadas en rutas están protegidas por la lista blanca de `mcp_daemon.json` (una lista vacía rechaza todo por defecto), el borrado se confirma en dos fases y la escritura usa bloqueo optimista — véase [docs/mcp.md](docs/mcp.md)
- Nueva categoría «MCP» en Ajustes: resumen, acceso al archivo de configuración y enlace a la documentación
- Varios refinamientos de la lógica de ajustes

### Cambios

- Pulido del tema oscuro/claro

### Correcciones

- Correcciones de interfaz

## [0.9.1] - 2026-11-18

### Añadidos

- Arrastrar archivos del Explorador al panel remoto los sube de inmediato; Shift+soltar solo deja el lote en espera para revisarlo, se encola manualmente
- Dos modos más de selección con lasso: Shift+arrastrar desde una fila y arrastre con el botón derecho

### Cambios

- Conectar a un host abre primero una pestaña, sin la portada inicial de estado vacío
- Pequeños pulidos de interfaz

### Correcciones

- Pequeñas correcciones de interfaz

## [0.9.0] - 2026-11-07

Primer lanzamiento de la edición nativa en Rust: reescritura del cliente C#/WinUI 3 en un solo exe, sin runtimes incluidos (eframe 0.37 / egui, russh 0.65).

### Añadidos
- Ventana principal de dos paneles con pestañas múltiples: pestañas independientes en ambos lados (locales o remotas), panel de tarjetas de host, sesiones por pestaña.
- Conexiones SSH/SFTP reales (russh, backend ring): autenticación por contraseña y clave privada (OpenSSH/PEM), keep-alive, tiempos límite de conexión/operación, reintentos con retardo.
- Seguridad de conexión: confirmación de la huella del host en la primera conexión (SHA256) con archivo de fijaciones, barrera silenciosa fail-closed para transferencias y conexiones exec, rechazo rotundo de claves de servidor cambiadas.
- Cola de transferencias: transferencias por arrastrar y soltar y por menú contextual, progreso por archivo, pestañas de espera/fallos, reejecución por lotes; transferencias de directorios aceleradas con tar por encima del umbral de archivos (empaquetado en el servidor, un solo flujo) con retorno por archivo; transferencias reanudables desde un desplazamiento de bytes.
- Verificación tras transferir (desactivada por defecto): hash en el servidor por el canal exec (SHA-256/512; SM3 vía openssl del servidor), los archivos con discrepancia se marcan como fallidos.
- Herramientas de servidor: rejilla chmod con lectura en vivo, diálogo de sumas de comprobación SHA-256/SHA-512/SM3, consola de comandos del host con registro completo de sesión, borrado de directorios con `rm -rf` en el servidor y retorno a la recursión SFTP.
- Editor integrado con edición remota y guardado de vuelta: descarga de copia temporal, detección de conflicto mtime, limpieza temporal por host; soporte de editor externo.
- Asistente de importación de sesiones: escaneo con consentimiento previo de WinSCP (INI/registro), el gestor de sitios de FileZilla, PuTTY, el `~/.ssh/config` de OpenSSH y los archivos de iFreeSftp; previsualización con detección de duplicados; contraseñas y comandos post-login nunca se importan.
- Comparación de archivos con navegación sincronizada, selección con lasso, temas oscuro/claro, cambio en ejecución entre chino e inglés.
- Registro (solo en versiones publicadas): verificación sin conexión de código de registro ECDsa P-256, insignia de colaborador, avisos remotos; las compilaciones hechas desde este repositorio no tienen entrada de activación.
- Refuerzo de seguridad: detección de bucles de directorios y límite de profundidad de 128 niveles en los recorridos locales, tiempo límite de confirmación de huella, cola en reposo sin bucle ocupado.

### Notas
- Las diferencias deliberadas respecto a la edición C# están en la matriz de capacidades del README (conservación del mtime por archivo, decisiones de conflicto por lote, sin retorno local de verificación, SM3 solo en el servidor).
- La transferencia directa remota→remota en el servidor (un único `cp` en el servidor) está planificada, aún no lanzada; las copias en el mismo host pasan hoy por la máquina local.

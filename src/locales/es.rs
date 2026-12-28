pub fn tr(zh: &str) -> Option<&'static str> {
    match zh {

        "本平台不保存密码" => Some("No se guardan contraseñas en esta plataforma"),
        "请改用密钥文件，或清空密码后在连接时输入；未清空前本平台不会写入存档" => {
            Some(
                "Use un archivo de clave en su lugar, o borre la contraseña e introdúzcala al conectar. La lista de hosts no se guarda en disco mientras haya una contraseña establecida",
            )
        }
        "凭据需重新录入" => Some("Las credenciales deben introducirse de nuevo"),
        "部分主机的密码无法在本平台解密，请在密码框重新输入；本次输入仅保存在内存中，不会写入存档" => {
            Some(
                "Algunas contraseñas guardadas no se pueden descifrar en esta plataforma. Vuelva a introducirlas en el campo de contraseña; el valor se mantiene solo en memoria y nunca se escribe en disco",
            )
        }
        "请先在密码框输入本次连接密码；该密码仅保存在内存中" => Some(
            "Introduzca primero la contraseña de esta conexión en el campo de contraseña; se guarda solo en memoria",
        ),
        "\"{0}\" 已回传到远端" => Some("\"{0}\" se subió de vuelta al remoto"),

        "写锁已释放，继续回传" => {
            Some("Bloqueo de escritura liberado, reanudando la subida")
        }
        "写锁未释放，已暂缓回传：{0}（{1}s）" => {
            Some("Bloqueo de escritura no liberado, subida aplazada: {0} ({1}s)")
        }
        "写锁未释放，已暂缓回传：{0}（{1}s）——不会上传半写文件" => Some(
            "Bloqueo de escritura no liberado, subida aplazada: {0} ({1}s) — nunca se suben archivos a medio escribir",
        ),
        "等待编辑器完成保存…" => Some("Esperando a que el editor termine de guardar…"),
        "文件 {0} 的写锁仍未释放，回传已暂缓。本地副本完好，不会上传半写文件。" => {
            Some(
                "El bloqueo de escritura de {0} sigue activo; la subida queda aplazada. La copia local está intacta — nunca se suben archivos a medio escribir.",
            )
        }
        "立即重试探测" => Some("Reintentar sondeo ahora"),
        "取消本次回传" => Some("Cancelar esta subida"),
        "已取消回传：{0}（本地副本保留）" => {
            Some("Subida cancelada: {0} (la copia local se conserva)")
        }
        "\"{0}\" 的文件缓存已经改变，是否保存编辑结果？" => {
            Some("La copia en caché de \"{0}\" ha cambiado. ¿Guardar las ediciones en el servidor?")
        }
        "All files (*.*)" => Some("All files (*.*)"),
        "Copyright © 2026 ifrees.top" => Some("Copyright © 2026 ifrees.top"),
        "English" => Some("English"),
        "外部编辑器启动失败：{0}" => Some("No se pudo iniciar el editor externo: {0}"),
        "FileZilla 站点管理器" => Some("Administrador de sitios de FileZilla"),
        "Get License (Ko-fi)" => Some("Get License (Ko-fi)"),
        "IP 地址" => Some("Dirección IP"),
        "OpenSSH (~/.ssh/config)" => Some("OpenSSH (~/.ssh/config)"),
        "PDF 文件" => Some("Archivo PDF"),
        "程序 (*.exe)" => Some("Programas (*.exe)"),
        "PuTTY 会话" => Some("Sesiones de PuTTY"),
        "选择外部编辑器" => Some("Seleccionar editor externo"),
        "SHA256" => Some("SHA256"),
        "SHA512" => Some("SHA512"),
        "SM3" => Some("SM3"),
        "UNC 密钥路径，已回退密码" => {
            Some("Ruta de clave UNC, se usó contraseña como alternativa")
        }
        "WinSCP (INI 文件)" => Some("WinSCP (archivo INI)"),
        "WinSCP (注册表)" => Some("WinSCP (registro)"),
        "[mtime] 保留修改时间失败（不影响传输结果）：{0}（{1}）" => Some(
            "[mtime] No se pudo conservar la fecha de modificación (el resultado de la transferencia no se ve afectado): {0} ({1})",
        ),
        "[tar 加速] {0}（文件数 ≥ {1}，单流打包）" => {
            Some("[tar acelerado] {0} ({1} archivos o más, empacimiento en un solo flujo)")
        }
        "[tar 加速] 临时文件清理失败（不影响传输结果）：{0}（{1}）" => Some(
            "[tar acelerado] No se pudo limpiar el archivo temporal (la transferencia no se ve afectada): {0} ({1})",
        ),
        "[tar 加速] 临时目录切换失败，改为直接解包覆盖：{0}（{1}）" => Some(
            "[tar acelerado] No se pudo cambiar al directorio temporal; se desempaca directamente encima: {0} ({1})",
        ),
        "[tar 加速] 传输 {0} 秒无进展，判定链路僵死已中止" => {
            Some("[tar acelerado] Sin avances durante {0} s; se abortó por conexión estancada")
        }
        "[tar 加速] 服务端命令失败（退出码 {1}）：{0} → {2}" => {
            Some("[tar acelerado] Falló el comando del servidor (código de salida {1}): {0} -> {2}")
        }
        "[tar 加速] 远端 tar+gzip 不可用，回退逐文件传输" => Some(
            "[tar acelerado] tar+gzip remoto no disponible; se recurre a la transferencia archivo por archivo",
        ),
        "[tar 加速] 本地打包失败：{0}" => {
            Some("[tar acelerado] Falló el empacimiento local: {0}")
        }
        "[命令通道] Windows 服务器, 暂不支持服务端哈希, 校验码菜单已禁用" => {
            Some(
                "[cmd] Servidor Windows: el hash en el servidor no está disponible todavía; menú de suma de verificación deshabilitado",
            )
        }
        "[命令通道] 不可用, 校验跳过（本机回退未实现）: {0}" => Some(
            "[cmd] no disponible, verificación omitida (sin alternativa local implementada): {0}",
        ),
        "[命令通道] 不可用, 校验跳过（本机回退未实现）: 解析异常输出 {0}" => {
            Some(
                "[cmd] no disponible, verificación omitida (sin alternativa local implementada): salida inesperada {0}",
            )
        }
        "[命令通道] 服务端哈希探测: sha256sum={0} sha512sum={1} SM3(openssl)={2}" => {
            Some(
                "[cmd] Sondeo de hash en el servidor: sha256sum={0} sha512sum={1} SM3(openssl)={2}",
            )
        }
        "[校验] 校验不匹配：{0}（本地 {1} / 远端 {2}）" => {
            Some("[verificar] Suma de verificación no coincide: {0} (local {1} / remoto {2})")
        }
        "[校验] 校验跳过：{0}" => Some("[verificar] Verificación omitida: {0}"),
        "[校验] 校验通过：{0}（{1}）" => {
            Some("[verificar] Verificación correcta: {0} ({1})")
        }
        "[续传] 目标大于源（内容可能已变），全量重传：{0}（目标 {1} 字节 / 源 {2} 字节）" => {
            Some(
                "[reanudar] El destino es mayor que el origen (el contenido pudo cambiar); reenviando por completo: {0} (destino {1} bytes / origen {2} bytes)",
            )
        }
        "[续传] 追加失败，回退全量传输：{0}（{1}）" => {
            Some("[reanudar] Falló el agregado; se recurre a la transferencia completa: {0} ({1})")
        }
        "hosts.json 读取失败（{1}），原文件已备份到 {0}" => {
            Some("Error al leer hosts.json ({1}); el archivo original se respaldó en {0}")
        }
        "iFreeSftp" => Some("iFreeSftp"),
        "iFreeSftp 存档 (JSON)" => Some("Archivo de iFreeSftp (JSON)"),
        "如果它对你有帮助，欢迎注册成为支持者——这是对开发的支持，不与任何功能绑定。" => {
            Some(
                "Si le resulta útil, considere registrarse como seguidor — una forma puramente voluntaria de apoyar el desarrollo, sin desbloquear ninguna función.",
            )
        }
        "keep-alive" => Some("keep-alive"),
        "keep-alive 连接" => Some("Conexión keep-alive"),
        "keep-alive 间隔" => Some("Intervalo de keep-alive"),
        "tar 加速" => Some("tar acelerado"),
        "tar 打包加速" => Some("Aceleración de empacimiento tar"),
        "tar 文件数阈值" => Some("Umbral de número de archivos para tar"),
        "tar 模式为整体传输，失败只能整体重试（无文件级续传）：" => Some(
            "El modo tar transfiere la carpeta como un todo; ante un fallo hay que reintentarlo entero (sin reanudación por archivo):",
        ),
        "{0} KB" => Some("{0} KB"),
        "{0} 个" => Some("{0} tarea(s)"),
        "{0} 个文件" => Some("{0} archivos"),
        "{0} 个目录" => Some("{0} carpetas"),
        "{0} 文件" => Some("{0} archivo"),
        "{0} 次" => Some("{0} veces"),
        "{0} 秒" => Some("{0} s"),
        "{0} 项" => Some("{0} elementos"),
        "上一级" => Some("Subir un nivel"),
        "上传" => Some("Subir"),
        "上传队列" => Some("Cola de subida"),
        "下载" => Some("Descargar"),
        "通过 SFTP 协议逐条递归删除，兼容所有服务器；大目录耗时较长。" => {
            Some(
                "Elimina elemento por elemento mediante el protocolo SFTP; funciona con todos los servidores, pero es más lento en carpetas grandes.",
            )
        }
        "不关了" => Some("Mantener la pestaña"),
        "不可用" => Some("no disponible"),
        "两侧目录不一致，无法建立同步浏览" => Some(
            "Las carpetas de ambos lados no coinciden; no se puede iniciar la navegación sincronizada",
        ),
        "两次重试之间的等待时间（秒）" => {
            Some("Tiempo de espera entre reintentos (segundos)")
        }

        "中文" => Some("中文"),
        "主机" => Some("Host"),
        "主机命令窗" => Some("Consola del host"),
        "主机密码解密失败（{0}），已保留原密文；换回原 Windows 账户可恢复，或重新输入密码" => {
            Some(
                "No se pudo descifrar la contraseña de un host ({0}). Se conserva el texto cifrado original — vuelva a la cuenta de Windows original para recuperarlo, o vuelva a escribir la contraseña.",
            )
        }
        "主机密钥已变更" => Some("La clave del host ha cambiado"),
        "主机密钥校验未通过：存档 {0}，本次 {1}（服务器密钥变更时请重新信任）" => {
            Some(
                "Falló la verificación de la clave del host: guardada {0}, presentada {1} (vuelva a confiar si la clave del servidor cambió)",
            )
        }
        "主机未设置同步浏览目录，或一侧未建立同步基准" => Some(
            "El host no tiene carpetas de navegación sincronizada, o un lado no tiene base de sincronización",
        ),
        "主机设置" => Some("Ajustes del host"),
        "主机配置读取失败" => Some("No se pudieron cargar los perfiles de host"),
        "主题" => Some("Tema"),
        "仅在本机读取您所选来源中的连接元数据（名称、主机、端口、用户名、认证方式、密钥路径）；口令与登录后命令一律不导入。扫描结果只在本弹窗内展示，关闭即丢弃。单文件不超过 8MB，单次最多 5000 条。" => {
            Some(
                "Solo se leen localmente los metadatos de conexión (nombre, host, puerto, usuario, método de autenticación, ruta de clave) de las fuentes que seleccione. Las contraseñas y los comandos tras el inicio de sesión nunca se importan. Los resultados del escaneo se muestran solo en este cuadro de diálogo y se descartan al cerrarlo. Cada archivo tiene un límite de 8 MB y hasta 5000 sesiones por escaneo.",
            )
        }
        "会话数量超过 5000 条上限，已截断 {0} 条。" => {
            Some("Se superó el límite de 5000 sesiones; {0} truncadas.")
        }
        "传输" => Some("Transferencia"),
        "传输中" => Some("Transfiriendo"),
        "传输到 {0}" => Some("Transferir a {0}"),
        "传输到另一侧" => Some("Transferir al otro panel"),
        "传输后保留修改时间" => {
            Some("Conservar fecha de modificación tras la transferencia")
        }
        "传输成功时把源文件的修改时间同步到目标侧（tar 路径经 tar 头天然保留）；仅同步文件，目录不做；失败只记日志。默认开启。" => {
            Some(
                "Sincroniza la fecha de modificación del archivo de origen al destino tras cada transferencia (la ruta tar la conserva de forma natural en las cabeceras tar); solo se sincronizan archivos, no carpetas; los fallos solo se registran en el registro. Activado por defecto.",
            )
        }
        "传输后校验" => Some("Verificar tras la transferencia"),
        "传输失败" => Some("Fallida"),
        "传输完成" => Some("Completada"),
        "完成后经 exec 通道比对本地与远端文件杂凑，不一致的任务标记失败；命令通道不可用时跳过校验，不影响传输结果。默认关闭。" => {
            Some(
                "Tras cada transferencia, se comparan los hashes del archivo local y remoto por el canal exec, y las tareas no coincidentes se marcan como fallidas. Omite la verificación cuando el canal de comandos no está disponible; nunca afecta al resultado de la transferencia. Desactivado por defecto.",
            )
        }
        "传输完成：成功 {0} 项，跳过 {1} 项，失败 {2} 项" => {
            Some("Transferencia terminada: {0} con éxito, {1} omitidos, {2} fallidos")
        }
        "传输已停止" => Some("Transferencia detenida"),
        "传输已取消" => Some("Transferencia cancelada"),
        "传输已暂停" => Some("Transferencia en pausa"),
        "传输确认" => Some("Confirmación de transferencia"),
        "传输继续" => Some("Transferencia reanudada"),
        "你拒绝了本次主机指纹，连接中止" => {
            Some("Huella del host rechazada por el usuario; conexión abortada")
        }
        "主机指纹校验未通过，连接中止" => {
            Some("Falló la verificación de la huella del host; conexión abortada")
        }
        "保存" => Some("Guardar"),
        "保存成功" => Some("Guardado con éxito"),
        "保存编辑结果" => Some("Guardar en el servidor"),
        "信任存档指纹 {0}" => Some("Confiando en la huella guardada {0}"),
        "信任并继续" => Some("Confiar y continuar"),
        "修改时间" => Some("Modificado"),
        "停止" => Some("Detener"),
        "先选择一个主机" => Some("Seleccione primero un host"),
        "免费使用 · 注册后显示支持者勋章" => {
            Some("Gratis · regístrese para obtener la insignia de seguidor")
        }
        "免费承诺" => Some("Gratis para todos"),
        "全部功能对所有用户永久免费开放。注册勋章纯属自愿赞助，不解锁、不限制任何功能。" => {
            Some(
                "Todas las funciones son gratuitas para siempre. La insignia de registro es un patrocinio enteramente voluntario — no desbloquea ni restringe ninguna función.",
            )
        }
        "公告" => Some("Aviso"),
        "共享库" => Some("Biblioteca compartida"),
        "共找到 {0} 条会话，其中 {1} 条已存在（不可重复导入）。" => {
            Some("Se encontraron {0} sesiones; {1} ya existen (no se pueden importar dos veces).")
        }
        "关于" => Some("Acerca de"),
        "关于 iFreeSftp" => Some("Acerca de iFreeSftp"),
        "关闭" => Some("Cerrar"),
        "关闭标签" => Some("Cerrar pestaña"),
        "关闭标签页" => Some("Cerrar pestaña"),
        "其他" => Some("Otros"),
        "内置编辑器" => Some("Editor integrado"),
        "写" => Some("Escritura"),
        "切换主题" => Some("Cambiar tema"),
        "切换树形目录" => Some("Alternar árbol de carpetas"),
        "删除" => Some("Eliminar"),
        "删除失败：{0}（{1}）" => Some("Error al eliminar: {0} ({1})"),
        "优先用服务端命令 rm -rf 删除远程目录（海量文件秒级）；命令通道不可用或未能删净时回退 SFTP 递归。" => {
            Some(
                "Elimina carpetas remotas primero con el comando rm -rf del servidor — carpetas enormes en segundos; recurre a la recursión SFTP cuando el canal de comandos no está disponible o la eliminación quedó incompleta.",
            )
        }
        "刷新" => Some("Actualizar"),
        "副本" => Some("Duplicado"),
        "单次 SFTP 请求等待响应的上限（秒），超时按错误处理不再挂起" => {
            Some(
                "Tiempo máximo de espera de respuesta por solicitud SFTP (segundos); al expirar se trata como error en lugar de quedarse colgado",
            )
        }
        "压缩文件" => Some("Archivo comprimido"),
        "原因" => Some("Motivo"),
        "原文件已备份到 {0}，主机列表已重置为空。可从备份文件手工恢复数据。" => {
            Some(
                "El archivo original se respaldó en {0}. La lista de hosts se restableció vacía — puede restaurar los datos manualmente desde el respaldo.",
            )
        }
        "发布渠道" => Some("Canales de publicación"),
        "发现新版本 v{0}，可从官网下载" => {
            Some("Nueva versión v{0} disponible — descárguela del sitio web")
        }
        "取消" => Some("Cancelar"),
        "取消队列并关闭" => Some("Cancelar la cola y cerrar"),
        "可用" => Some("disponible"),
        "传输一律使用独立连接：1 = 单连接串行，大于 1 时多连接并发，多文件传输更快；部分服务器可能限制连接数。" => {
            Some(
                "Las transferencias usan siempre conexiones propias: 1 = una conexión, en serie; por encima de 1, varias conexiones en paralelo, lo que acelera las transferencias de varios archivos. Algunos servidores pueden limitar el número de conexiones.",
            )
        }
        "同步" => Some("Sincronizar"),
        "同步浏览" => Some("Navegación sincronizada"),
        "同步浏览: 两侧目录不一致, 已关闭联动" => {
            Some("Navegación sincronizada: las carpetas no coinciden, enlace desactivado")
        }
        "名称" => Some("Nombre"),
        "后台继续" => Some("Continuar en segundo plano"),
        "周期发送心跳包，防止长连接被路由器或防火墙断开" => Some(
            "Envía latidos periódicos para que los routers o cortafuegos no corten la conexión",
        ),
        "图片文件" => Some("Archivo de imagen"),
        "在哪个标签页打开 {0} 的文件列表？" => {
            Some("¿En qué pestaña abrir la lista de archivos de {0}?")
        }
        "复制" => Some("Duplicar"),
        "复制到粘贴板" => Some("Copiar al portapapeles"),
        "复制选中" => Some("Copiar selección"),
        "剪切" => Some("Cortar"),
        "粘贴" => Some("Pegar"),
        "全选" => Some("Seleccionar todo"),
        "本地侧未打开具体目录，无法建立同步" => {
            Some("Abra una carpeta local concreta para establecer la sincronización")
        }
        "外观" => Some("Apariencia"),
        "外部编辑器" => Some("Editor externo"),
        "大小" => Some("Tamaño"),
        "完成" => Some("Hecho"),
        "密码" => Some("Contraseña"),
        "密钥文件" => Some("Archivo de clave"),
        "密钥文件不存在" => Some("El archivo de clave no existe"),
        "密钥文件路径" => Some("Ruta del archivo de clave"),
        "密钥登录方式需要先选择密钥文件" => {
            Some("Seleccione un archivo de clave para el inicio de sesión con clave")
        }
        "对侧未就绪：请先在对侧进入本地目录" => {
            Some("El otro panel no está listo: abra allí primero una carpeta local")
        }
        "导入 ({0})" => Some("Importar ({0})"),
        "导入主机" => Some("Importar hosts"),
        "导入会话" => Some("Importar sesiones"),
        "将永久删除 {0} 项。\n此操作无法恢复。" => Some(
            "Se eliminarán permanentemente {0} elemento(s).\nEsta acción no se puede deshacer.",
        ),
        "将永久删除：{0}\n此操作无法恢复。" => {
            Some("Se eliminará permanentemente: {0}\nEsta acción no se puede deshacer.")
        }
        "小于该值的文件一律全量重传（重传代价可忽略，阈值宜取大不取小）" => {
            Some(
                "Los archivos menores que este valor siempre se reenvían por completo (el coste es insignificante; conviene preferir un umbral grande)",
            )
        }
        "已从本机来源导入 {0} 条主机" => {
            Some("Se importaron {0} hosts de fuentes locales")
        }
        "已传输 {0} 项，跳过 {1} 项" => Some("Transferidos {0} elemento(s), omitidos {1}"),
        "已传输 {0} 项，跳过 {1} 项，失败 {2} 项" => {
            Some("Transferidos {0} elemento(s), omitidos {1}, fallidos {2}")
        }
        "已删除 {0} 项" => Some("Eliminados {0} elemento(s)"),
        "已取消" => Some("Cancelado"),
        "已回传到远端" => Some("Subido de vuelta al remoto"),
        "已复制" => Some("Copiado"),
        "已复制 {0} 项到另一侧" => Some("Copiados {0} elemento(s) al otro panel"),
        "已存在" => Some("Ya existe"),
        "本次扫描中重复" => Some("Duplicado en este escaneo"),
        "已导入 {0} 条会话" => Some("Se importaron {0} sesiones"),
        "已拦截远程通道下发的链接（非 http/https）" => {
            Some("Se bloqueó un enlace del canal remoto (no http/https)")
        }
        "已断开" => Some("Desconectado"),
        "已是最新版本" => Some("Ya está en la última versión"),
        "已暂停" => Some("En pausa"),
        "已更新主机指纹存档，下次连接自动校验" => Some(
            "Archivo de huellas del host actualizado; se verificará automáticamente en la próxima conexión",
        ),
        "已有传输正在进行，请稍候" => Some("Ya hay una transferencia en curso; espere"),
        "已校验" => Some("Verificado"),
        "已注册：{0}（{1}）" => Some("Registrado: {0} ({1})"),
        "已移入回收站：{0}" => Some("Movido a la Papelera de reciclaje: {0}"),
        "已记住主机指纹，下次连接自动校验" => {
            Some("Huella del host guardada; se verificará automáticamente en la próxima conexión")
        }
        "已连接 {0}" => Some("Conectado a {0}"),
        "已选 {0} 项" => Some("{0} seleccionados"),
        "已重新连接：{0}" => Some("Reconectado: {0}"),
        "常规" => Some("General"),
        "并发传输数" => Some("Transferencias simultáneas"),
        "应用" => Some("Aplicar"),
        "应用到本批所有冲突项" => {
            Some("Aplicar a todos los conflictos restantes de este lote")
        }
        "应用程序" => Some("Aplicación"),
        "建立 SSH 连接的等待上限（秒），超时后按重试设置自动重连" => Some(
            "Espera máxima al establecer la conexión SSH (segundos); al expirar reconecta automáticamente según la configuración de reintentos",
        ),
        "开启同步" => Some("Activar sincronización"),
        "中断后从断点继续：目标小于源时追加，否则全量重传；同名旧文件先弹窗确认，不会误追加。默认开启。" => {
            Some(
                "Reanuda desde el punto de interrupción: agrega cuando el destino es menor que el origen; si no, reenvía por completo. Un archivo antiguo del mismo nombre se confirma primero en un cuadro de diálogo, así nada se agrega por error. Activado por defecto.",
            )
        }
        "开启比较" => Some("Activar comparación"),
        "开始传输 {0} 项 → {1}" => Some("Transfiriendo {0} elemento(s) → {1}"),
        "开始扫描" => Some("Iniciar escaneo"),
        "当前标签页" => Some("Pestaña actual"),
        "心跳包发送周期（秒），需开启 keep-alive 连接" => {
            Some("Período de envío de latidos (segundos); requiere la conexión keep-alive activada")
        }
        "快捷方式" => Some("Acceso directo"),
        "总是当前标签页" => Some("Siempre la pestaña actual"),
        "总是执行此操作，不再询问" => Some("Hacerlo siempre y no volver a preguntar"),
        "总是新标签页" => Some("Siempre una pestaña nueva"),
        "总计 {0} 字节" => Some("total {0} bytes"),
        "我已知晓并同意按上述方式仅在本机读取所选来源" => Some(
            "Entiendo y acepto leer las fuentes seleccionadas solo localmente, de la forma descrita",
        ),
        "所有者" => Some("Propietario"),
        "所选内容将移入回收站，可在回收站还原。" => Some(
            "Los elementos seleccionados se moverán a la Papelera de reciclaje y podrán restaurarse desde allí.",
        ),
        "所选内容将被永久删除，此操作无法恢复。" => Some(
            "Los elementos seleccionados se eliminarán permanentemente. Esta acción no se puede deshacer.",
        ),
        "打开" => Some("Abrir"),
        "打开主机文件" => Some("Abrir archivos del host"),
        "打开目录" => Some("Abrir carpeta"),
        "打开目标" => Some("Abrir destino"),

        "MCP" => Some("MCP"),
        "MCP 接口" => Some("Interfaz MCP"),
        "该主机将从列表中移除，保存后生效。" => {
            Some("El host se quitará de la lista; el cambio surte efecto al guardar.")
        }
        "查看文档" => Some("Ver documentación"),
        "配置文件" => Some("Archivo de configuración"),
        "发布版内置 MCP 服务器：MCP 客户端以子命令 ifreesftp mcp（stdio JSON-RPC）拉起本程序，即可浏览目录与收发文件。" => {
            Some(
                "La versión publicada incluye un servidor MCP: los clientes MCP lanzan este programa con el subcomando ifreesftp mcp (JSON-RPC por stdio) para navegar carpetas y transferir archivos.",
            )
        }
        "目录白名单（allow_roots）在本文件中声明，未声明时路径类工具不可用：{0}" => {
            Some(
                "Declare la lista blanca de carpetas (allow_roots) en este archivo; hasta entonces las herramientas de rutas no estarán disponibles: {0}",
            )
        }
        "执行" => Some("Ejecutar"),
        "扫描中" => Some("Escaneando"),
        "批量删除失败（{0} 项，首项 {1}）：{2}" => {
            Some("Falló la eliminación por lotes ({0} elementos, primero: {1}): {2}")
        }
        "操作超时（秒）" => Some("Tiempo de espera de operación (s)"),
        "操作超时（{0} 秒）" => Some("Operación agotó el tiempo de espera ({0} s)"),
        "支持开发" => Some("Apoyar el proyecto"),
        "支持者" => Some("Seguidor"),
        "文件" => Some("Archivo"),
        "文件夹" => Some("Carpeta de archivos"),
        "文件比对" => Some("Comparar archivos"),
        "文件编辑" => Some("Edición de archivos"),
        "文件读取失败" => Some("No se pudo leer el archivo"),
        "文件超过 10 MB，暂不支持远程编辑" => {
            Some("El archivo supera los 10 MB; la edición remota aún no está disponible")
        }
        "文件超过 8MB，已跳过" => Some("El archivo supera los 8 MB; omitido"),
        "文本文档" => Some("Documento de texto"),
        "文档文件" => Some("Archivo de documento"),
        "断开" => Some("Desconectar"),
        "断点续传" => Some("Reanudar transferencia"),
        "新主机" => Some("Nuevo host"),
        "新增主机" => Some("Añadir host"),
        "新建文件" => Some("Nuevo archivo"),
        "新建文件夹" => Some("Nueva carpeta"),
        "新建文本文档.txt" => Some("Nuevo documento de texto.txt"),
        "新建标签" => Some("Nueva pestaña"),
        "新条目" => Some("Nuevo"),
        "新标签页" => Some("Nueva pestaña"),
        "新版本 v{0}" => Some("Nueva versión v{0}"),
        "无法连接更新服务，请稍后再试" => {
            Some("No se pudo contactar el servicio de actualizaciones; inténtelo más tarde")
        }
        "时间" => Some("Hora"),
        "显示/隐藏隐藏文件" => Some("Mostrar/ocultar archivos ocultos"),
        "暂停" => Some("Pausar"),
        "暂无主机，点 + 新增" => Some("Aún no hay hosts. Pulse + para añadir uno"),
        "更新并信任" => Some("Actualizar y confiar"),
        "最大重试次数" => Some("Reintentos máximos"),
        "最新版本与发布动态见官网 / GitHub 仓库" => {
            Some("Novedades y últimas versiones — consulte el sitio web / repositorio de GitHub")
        }
        "有效期至 {0}" => Some("válido hasta {0}"),
        "有新版本时提醒我" => Some("Avisarme cuando haya versiones nuevas"),
        "服务器 {0} 出示的主机密钥与此前信任的不一致。\n\n此前信任：{1}\n本次出示：{2}\n\n常见原因：服务器重装/更换机器，或主机卡片曾修改过 IP。\n若你知晓此变更，可选择更新信任；否则请拒绝，以防中间人攻击。" => {
            Some(
                "La clave de host presentada por {0} no coincide con la confiada anteriormente.\n\nConfiada antes: {1}\nPresentada ahora: {2}\n\nCausas habituales: el servidor fue reinstalado o reemplazado, o se editó la IP de la tarjeta del host.\nActualice y confíe solo si conoce este cambio; en caso contrario, rechácela para evitar ataques de intermediario.",
            )
        }
        "服务器在超时时间内无响应（可能连接数已达上限或服务器繁忙）。可稍后重试或断开重连。" => {
            Some(
                "El servidor no respondió dentro del tiempo de espera (límite de conexiones alcanzado o servidor ocupado). Reintente más tarde o desconecte y vuelva a conectar.",
            )
        }
        "服务端命令删除失败，已回退 SFTP 递归删除" => Some(
            "Falló la eliminación por comando del servidor; se recurrió a la eliminación recursiva SFTP",
        ),
        "服务端复制失败（服务器不支持 cp 或路径无效）" => {
            Some("Falló la copia en el servidor (el servidor no admite cp o la ruta no es válida)")
        }
        "服务端打包中" => Some("Empaciendo en el servidor"),
        "未找到可导入的新会话" => Some("No se encontraron sesiones nuevas para importar"),
        "未返回错误详情" => Some("sin detalles del error"),
        "本地" => Some("Local"),
        "本地同步路径" => Some("Ruta local de sincronización"),
        "本地文件系统" => Some("Sistema de archivos local"),
        "本地站点" => Some("Sitio local"),
        "本应用以 GNU AGPL-3.0 许可证开源发布。ifrees.top 发布版额外集成了独立分发的增值组件，这些组件不包含在本仓库源码。" => {
            Some(
                "La aplicación se publica como código abierto bajo la licencia GNU AGPL-3.0. La versión publicada en ifrees.top integra además componentes de valor añadido distribuidos por separado que no forman parte del código fuente de este repositorio.",
            )
        }
        "权限" => Some("Permisos"),
        "权限已更新为 {0}" => Some("Permisos actualizados a {0}"),
        "校验不匹配" => Some("No coincide"),
        "校验不匹配（本地 {0} / 远端 {1}）" => {
            Some("La suma de verificación no coincide (local {0} / remoto {1})")
        }
        "校验中" => Some("Verificando"),
        "校验码" => Some("Suma de verificación"),
        "校验算法" => Some("Algoritmo de hash"),
        "校验跳过" => Some("Verificación omitida"),
        "检查更新" => Some("Buscar actualizaciones"),
        "正在传输 {0}…" => Some("Transfiriendo {0}…"),
        "正在准备传输（探测目标/统计文件）…" => {
            Some("Preparando la transferencia (comprobando destino/contando archivos)…")
        }
        "已落位 {0} 项已开始传输，本次确认只处理剩余 {1} 项（其中冲突 {2} 项）" => {
            Some(
                "{0} elementos ya están en cola y transfiriéndose; esta confirmación solo cubre los {1} restantes ({2} conflictos)",
            )
        }
        "预检超时：{0} 项未完成探测，已按远端不存在放行（传输时按续传决策兜底）" => {
            Some(
                "Tiempo de preverificación agotado: {0} elementos no se sondearon y se pusieron en cola como si no existieran (la política de reanudación decide al transferir)",
            )
        }

        "已跳过 {0} 个冲突项，无剩余任务入队" => {
            Some("Se omitieron {0} elementos en conflicto; no quedan tareas por poner en cola")
        }
        "已取消传输确认：{0} 项未入队" => {
            Some("Confirmación de transferencia cancelada: {0} elementos no se pusieron en cola")
        }
        "已放弃上一批待确认的 {0} 项（未入队）" => Some(
            "Se descartaron {0} elementos sin confirmar del lote anterior (no se pusieron en cola)",
        ),

        "已暂存 {0} 项" => Some("{0} elementos en reserva"),
        "入队" => Some("Poner en cola"),
        "放弃暂存" => Some("Descartar reserva"),
        "已暂存 {0} 项（Shift 拖入）——点击面板底部「入队」开始传输" => {
            Some(
                "{0} elementos en reserva (arrastre con Shift) — pulse \"Poner en cola\" en la barra inferior del panel para iniciar",
            )
        }
        "已追加 {0} 项到暂存（共 {1} 项）——点击面板底部「入队」开始传输" => {
            Some(
                "Se agregaron {0} elementos a la reserva ({1} en total) — pulse \"Poner en cola\" en la barra inferior del panel para iniciar",
            )
        }
        "已放弃上一批暂存的 {0} 项（未入队）" => Some(
            "Se descartaron {0} elementos en reserva del lote anterior (no se pusieron en cola)",
        ),
        "已放弃暂存的 {0} 项（未入队）" => {
            Some("Reserva descartada: {0} elementos (no se pusieron en cola)")
        }
        "暂存 {0} 项已入队（探测目标/统计文件）" => {
            Some("{0} elementos en reserva puestos en cola (comprobando destino/contando archivos)")
        }
        "目标远程会话已断开，暂存 {0} 项已放弃" => Some(
            "La sesión remota de destino se desconectó; se descartaron {0} elementos en reserva",
        ),
        "外部拖入已忽略：{0}" => Some("Arrastre externo ignorado: {0}"),

        "需两侧为本地+远程目录配对" => {
            Some("Requiere un par de carpetas local + remota entre los dos paneles")
        }
        "需先开启同步浏览" => Some("Requiere activar primero la navegación sincronizada"),
        "目标面板不在远程目录" => {
            Some("el panel de destino no está en una carpeta remota")
        }
        "目标远程会话未连接" => Some("la sesión remota de destino no está conectada"),
        "无可上传的条目" => Some("nada que subir en el arrastre"),

        "勾选的冲突项覆盖上传，未勾选的跳过" => {
            Some("Los conflictos marcados se sobrescriben y suben; los no marcados se omiten")
        }
        "正在扫描…" => Some("Escaneando…"),
        "正在检查…" => Some("Comprobando…"),
        "正在连接 {0}:{1} …" => Some("Conectando a {0}:{1} …"),
        "正在重连…" => Some("Reconectando…"),
        "此标签页仍有 {0} 个进行中的传输任务，如何处理？" => Some(
            "Esta pestaña todavía tiene {0} tareas de transferencia en curso. ¿Qué desea hacer?",
        ),
        "此电脑" => Some("Este equipo"),
        "每次询问" => Some("Preguntar cada vez"),
        "永久有效" => Some("permanente"),
        "注册" => Some("Registro"),
        "注册已被吊销，请重新激活" => {
            Some("El registro fue revocado; actívese de nuevo")
        }
        "注册状态" => Some("Estado del registro"),
        "注册码" => Some("Código de registro"),
        "注册码已过期" => Some("El código de registro ha expirado"),
        "注册码校验失败" => Some("Falló la verificación del código de registro"),
        "注册码格式无效" => Some("Formato de código de registro no válido"),
        "注册表读取失败" => Some("No se pudo leer el registro"),
        "浅色" => Some("Claro"),
        "测试连接" => Some("Probar conexión"),
        "浏览" => Some("Examinar"),
        "浏览…" => Some("Examinar…"),
        "浏览本地文件" => Some("Examinar archivos locales"),
        "深色" => Some("Oscuro"),
        "清除全部" => Some("Limpiar todo"),
        "清除已完成" => Some("Limpiar completados"),
        "清除所有" => Some("Limpiar todo"),
        "源" => Some("Origen"),
        "源代码文件" => Some("Archivo de código fuente"),
        "激活" => Some("Activar"),
        "激活成功，感谢支持！" => Some("¡Activado. Gracias por su apoyo!"),
        "激活组件未随本仓库源码分发，请使用 ifrees.top 发布版" => Some(
            "El componente de activación no se distribuye con el código fuente de este repositorio; use la versión publicada en ifrees.top",
        ),
        "点击主机卡片连接时，右侧窗口的打开方式" => {
            Some("Cómo se abre el panel derecho al conectar desde una tarjeta de host")
        }
        "版本 {0} · 构建于 {1}" => Some("Versión {0} · compilada el {1}"),
        "版权" => Some("Copyright"),
        "状态" => Some("Estado"),
        "用户名" => Some("Usuario"),
        "界面显示语言" => Some("Idioma de la interfaz"),
        "界面配色跟随系统，或手动指定深浅" => {
            Some("Seguir el tema del sistema, o elegir oscuro o claro manualmente")
        }
        "跟随系统" => Some("Según el sistema"),
        "登录方式" => Some("Autenticación"),
        "登录重试延迟（秒）" => Some("Retardo entre reintentos (s)"),
        "目录不存在: {0}" => Some("Carpeta no encontrada: {0}"),
        "目录文件数达到阈值时用单流打包替代逐文件往返（海量小文件数量级提速）；远端 tar+gzip 不可用或本地扫描失败时回退逐文件传输，开始传输后失败只能整体重试。" => {
            Some(
                "En carpetas con muchos archivos, un empacimiento en un solo flujo sustituye los viajes por archivo (aceleración de órdenes de magnitud con enormes cantidades de archivos pequeños). Recurre a la transferencia por archivo cuando el tar+gzip remoto no está disponible o falla el escaneo local; una vez iniciada, un fallo obliga a reintentar toda la transferencia.",
            )
        }
        "目录内文件数达到该值才改用单流打包，少量文件逐文件直传更快" => {
            Some(
                "Cambia al empacimiento en un solo flujo solo cuando una carpeta tenga al menos este número de archivos; con lotes pequeños, la transferencia por archivo es más rápida.",
            )
        }
        "目录展开失败，已跳过：{0}（{1}）" => {
            Some("No se pudo enumerar la carpeta; omitida: {0} ({1})")
        }
        "目标" => Some("Destino"),
        "目标位置已存在同名条目：“{0}”。是否覆盖？" => {
            Some("\"{0}\" ya existe en el destino. ¿Sobrescribir?")
        }
        "知道了" => Some("Aceptar"),
        "确认主机指纹" => Some("Confirmar huella del host"),
        "移入回收站失败（文件可能被占用或已不存在）。" => Some(
            "No se pudo mover a la Papelera de reciclaje (el archivo puede estar en uso o ya no existe).",
        ),
        "移除" => Some("Quitar"),
        "端口" => Some("Puerto"),
        "等 {0} 项" => Some("y {0} elemento(s) más"),
        "等待中" => Some("En espera"),
        "等待主机指纹确认 …" => Some("Esperando confirmación de la huella del host …"),
        "算法" => Some("Algoritmo"),
        "类型" => Some("Tipo"),
        "粘贴收到的注册码，点击激活" => {
            Some("Pegue el código recibido y pulse Activar")
        }
        "终端" => Some("Terminal"),
        "继续传输" => Some("Reanudar transferencia"),
        "续传中" => Some("Reanudando"),
        "续传阈值" => Some("Umbral de reanudación"),
        "编辑" => Some("Editar"),
        "编辑主机" => Some("Editar host"),
        "编辑器路径" => Some("Ruta del editor"),
        "编辑方式" => Some("Editor"),
        "群组" => Some("Grupo"),
        "脚本文件" => Some("Archivo de script"),
        "自动" => Some("Automático"),
        "自动：按可用性顺位选用（SHA256 → SHA512 → SM3）；固定算法不可用时校验跳过" => {
            Some(
                "Automático: elige el primer algoritmo disponible en orden (SHA256 → SHA512 → SM3). Un algoritmo fijo no disponible omite la verificación.",
            )
        }
        "覆盖" => Some("Sobrescribir"),
        "视频文件" => Some("Archivo de vídeo"),
        "解包中" => Some("Desempacando"),
        "解析失败" => Some("No se pudo analizar"),
        "计算中…" => Some("Calculando…"),
        "认证" => Some("Autenticación"),
        "许可证" => Some("Licencia"),
        "设置" => Some("Configuración"),
        "访问官网" => Some("Visitar el sitio web"),
        "语言" => Some("Idioma"),
        "请先填写 IP 地址和登录名" => {
            Some("Escriba primero la dirección IP y el usuario")
        }
        "读" => Some("Lectura"),
        "购买注册码 (爱发电)" => Some("Comprar una licencia (Afdian)"),
        "路径" => Some("Ruta"),
        "跳过" => Some("Omitir"),
        "返回" => Some("Atrás"),
        "远程" => Some("Remoto"),
        "远程删除方式" => Some("Eliminación remota"),
        "远程删除：{0}" => Some("Eliminación remota: {0}"),
        "远程同步路径" => Some("Ruta remota de sincronización"),
        "远程站点" => Some("Sitio remoto"),
        "远端文件已被修改，仍要覆盖吗？" => {
            Some("El archivo remoto ha sido modificado. ¿Sobrescribir de todos modos?")
        }
        "连接" => Some("Conexión"),
        "连接中…" => Some("Conectando…"),
        "连接失败" => Some("Error de conexión"),
        "连接失败后的自动重试次数" => {
            Some("Reintentos automáticos tras un fallo de conexión")
        }
        "连接失败：{0}" => Some("Error de conexión: {0}"),
        "连接失败：{0}，{1} 秒后进行第 {2}/{3} 次重试 …" => {
            Some("Error de conexión: {0}. Reintentando (intento {2}/{3}) en {1} s …")
        }
        "连接成功" => Some("Conexión correcta"),
        "连接已断开" => Some("Conexión desconectada"),
        "连接打开方式" => Some("Abrir conexiones en"),
        "连接超时（秒）" => Some("Tiempo de espera de conexión (s)"),
        "选择主机" => Some("Elegir host"),
        "外部编辑器可执行文件（如 Sublime Text、VS Code）；留空使用内置编辑器。" => {
            Some(
                "Ejecutable del editor externo (p. ej. Sublime Text, VS Code); deje vacío para usar el editor integrado.",
            )
        }
        "选择打开文件使用的编辑器" => Some("Qué editor abre al editar archivos"),
        "选择要扫描的来源" => Some("Elegir las fuentes a escanear"),
        "选择要浏览的本地或远端文件系统" => {
            Some("Elija un sistema de archivos local o remoto para navegar")
        }
        "速度" => Some("Velocidad"),
        "重命名" => Some("Renombrar"),
        "重置并重新请求所有" => Some("Restablecer y volver a solicitar todo"),
        "重置并重新请求所有：{0} 项" => {
            Some("Restablecer y volver a solicitar todo: {0} elementos")
        }
        "重试" => Some("Reintentar"),
        "重连" => Some("Reconectar"),
        "重连失败：{0}" => Some("Error al reconectar: {0}"),
        "间隔秒数" => Some("Intervalo (s)"),
        "队列中" => Some("En cola"),
        "非文本文件，已取消打开" => {
            Some("No es un archivo de texto; apertura cancelada")
        }
        "音频文件" => Some("Archivo de audio"),
        "项目名称" => Some("Nombre"),
        "首次连接 {0}，无法验证主机身份。\n\n主机密钥指纹 (SHA256)：\n{1}\n\n信任该主机并继续连接？" => {
            Some(
                "Primera conexión a {0}; no se puede verificar la identidad del host.\n\nHuella de la clave de host (SHA256):\n{1}\n\n¿Confiar en este host y continuar la conexión?",
            )
        }

        "关闭 {0}" => Some("Cerrar {0}"),
        "[远程]" => Some("[Remoto]"),
        "主机尚未保存进存档，指纹仅本会话生效" => {
            Some("El host aún no está guardado en los perfiles; la huella solo vale en esta sesión")
        }
        "传输连接超时" => Some("Tiempo de conexión de transferencia agotado"),
        "内部错误：目录任务未展开" => {
            Some("Error interno: la tarea de carpeta no se expandió")
        }
        "内部错误：非目录任务" => Some("Error interno: la tarea no es de carpeta"),
        "加载中…" => Some("Cargando…"),
        "正在删除…" => Some("Eliminando…"),
        "目录读取失败" => Some("No se pudo leer la carpeta"),
        "同步浏览: 两侧目录仍不一致" => {
            Some("Navegación sincronizada: las carpetas siguen sin coincidir")
        }
        "命令无输出" => Some("El comando no produjo salida"),
        "命令超时（10 秒）" => Some("El comando agotó el tiempo de espera (10 s)"),
        "密钥文件 (*.ppk;*.pem;*.key)" => Some("Archivos de clave (*.ppk;*.pem;*.key)"),
        "已关闭同步联动。可重新定位两侧目录后手动建立。" => Some(
            "Enlace de sincronización desactivado. Realinice las carpetas de ambos lados para establecerlo de nuevo.",
        ),
        "平台提示" => Some("Aviso de la plataforma"),
        "当前平台暂不支持凭据加密存储，注册码仅本次会话有效，重启后需重新激活。" => {
            Some(
                "Esta plataforma aún no admite el almacenamiento cifrado de credenciales; el código de registro solo vale en esta sesión y deberá reactivarse tras reiniciar.",
            )
        }
        "所有文件 (*.*)" => Some("Todos los archivos (*.*)"),
        "指纹确认超时，连接中止" => {
            Some("La confirmación de la huella agotó el tiempo de espera; conexión abortada")
        }
        "无远程连接档案" => Some("Sin perfil de conexión remota"),
        "未连接远程主机" => Some("Sin conexión a un host remoto"),
        "正在建立 SSH 连接" => Some("Estableciendo conexión SSH"),
        "正在连接…" => Some("Conectando…"),
        "注册码格式错误" => Some("Formato de clave de licencia no válido"),
        "源不是文件" => Some("El origen no es un archivo"),
        "激活组件未随本仓库源码分发，请从 ifrees.top 下载发布版。" => Some(
            "El componente de activación no se distribuye con el código fuente de este repositorio; descargue la versión publicada desde ifrees.top.",
        ),

        "版本 {0}（Rust 迁移版）" => Some("Versión {0} (migración Rust)"),
        "认证失败" => Some("Error de autenticación"),
        "认证失败：用户名或密码错误" => {
            Some("Error de autenticación: usuario o contraseña incorrectos")
        }
        "认证失败：私钥被服务器拒绝" => {
            Some("Error de autenticación: el servidor rechazó la clave privada")
        }
        "连接不可用（内部状态异常）" => {
            Some("Conexión no disponible (estado interno inesperado)")
        }
        "选择密钥文件" => Some("Seleccionar archivo de clave"),
        "选择左侧主机查看与编辑" => {
            Some("Seleccione un host a la izquierda para verlo y editarlo")
        }
        "重新建立" => Some("Restablecer"),
        "{0} 条会话无效已跳过（缺少主机名或端口无效）。" => Some(
            "Se omitieron {0} sesiones no válidas (falta el nombre de host o el puerto no es válido).",
        ),

        "[tar 加速] 本地目录扫描失败，回退逐文件：{0}" => Some(
            "[tar acelerado] Falló el escaneo de la carpeta local; se recurre a archivo por archivo: {0}",
        ),
        "[{0}] 上传编辑副本…" => Some("[{0}] Subiendo copia editada…"),

        "[{0}] 回传未完成：{1}" => Some("[{0}] Subida incompleta: {1}"),
        "回传未完成：{0}" => Some("Subida incompleta: {0}"),
        "未找到主机会话" => Some("No se encontró la sesión del host"),
        "正在回传…" => Some("Subiendo…"),
        "已回传 {0} 字节 · {1}" => Some("Subidos {0} bytes · {1}"),
        "{0} 已回传 {1} 字节，远端 mtime {2}：{3}" => {
            Some("{0} subió {1} bytes, mtime remoto {2}: {3}")
        }
        "[中转] 阶段 1/2 下载：{0} → 本地中转" => {
            Some("[retransmisión] Fase 1/2 descarga: {0} -> retransmisión local")
        }
        "[中转] 阶段 2/2 上传：本地中转 → {0}" => {
            Some("[retransmisión] Fase 2/2 subida: retransmisión local -> {0}")
        }
        "[传输] 失败：{0} → {1}：{2}" => Some("[transferencia] Falló: {0} -> {1}: {2}"),
        "[本地] 批量删除失败 {0} 项：{1}" => {
            Some("[local] Falló la eliminación por lotes de {0} elemento(s): {1}")
        }
        "[本地] 删除失败 {0}：{1}" => Some("[local] Error al eliminar {0}: {1}"),
        "[本地] 已删除 {0}" => Some("[local] Eliminado {0}"),
        "[续传] 从断点续传：{0}（{1}/{2} 字节）" => {
            Some("[reanudar] Reanudando desde el punto de interrupción: {0} ({1}/{2} bytes)")
        }
        "{0} 上传 {1} 失败：{2}" => Some("{0} falló la subida de {1}: {2}"),
        "{0} 下载 {1} 失败：{2}" => Some("{0} falló la descarga de {1}: {2}"),
        "{0} 已上传编辑副本 {1}" => Some("{0} subió la copia editada {1}"),
        "{0} 已下载 {1}（{2} 字节）到临时副本" => {
            Some("{0} descargó {1} ({2} bytes) a una copia temporal")
        }
        "下载 {0}…" => Some("Descargando {0}…"),
        "中转件转正失败：{0}" => {
            Some("No se pudo finalizar el archivo de retransmisión: {0}")
        }
        "传输连接失败：{0}" => Some("Falló la conexión de transferencia: {0}"),
        "保存失败：{0}（存档未改动，修复后重试）" => Some(
            "Error al guardar: {0} (el archivo no se modificó; corrija el problema y reintente)",
        ),
        "写入后取元数据失败：{0}" => {
            Some("No se pudieron obtener los metadatos tras escribir: {0}")
        }
        "写入失败：{0}" => Some("Error de escritura: {0}"),
        "写入目标失败：{0}" => Some("No se pudo escribir en el destino: {0}"),
        "写入远端失败：{0}" => Some("No se pudo escribir en el remoto: {0}"),
        "创建中转目录失败：{0}" => {
            Some("No se pudo crear la carpeta de retransmisión: {0}")
        }
        "创建临时目录失败：{0}" => Some("No se pudo crear la carpeta temporal: {0}"),
        "合并目录失败：{0}" => Some("No se pudo fusionar la carpeta: {0}"),
        "命令退出码 {0}" => Some("Código de salida del comando {0}"),
        "复制落盘失败：{0}（副本已加入列表，保存可重试）" => Some(
            "No se pudo copiar a disco: {0} (la entrada se añadió igualmente; use Guardar para reintentar)",
        ),
        "导入落盘失败 {0} 条（已加入列表，主机面板「保存」可重试）" => {
            Some(
                "No se pudieron persistir {0} entradas importadas (están en la lista; use Guardar en el panel de hosts para reintentar)",
            )
        }
        "打开源失败：{0}" => Some("No se pudo abrir el origen: {0}"),
        "打开目标失败：{0}" => Some("No se pudo abrir el destino: {0}"),
        "打开远端临时文件失败：{0}" => {
            Some("No se pudo abrir el archivo temporal remoto: {0}")
        }
        "指纹已在本会话生效，但写入存档失败：{0}" => Some(
            "La huella está activa en esta sesión, pero falló su guardado en los perfiles: {0}",
        ),
        "新建文件失败：{0}（{1}）" => Some("No se pudo crear el archivo: {0} ({1})"),
        "新建文件夹失败：{0}（{1}）" => Some("No se pudo crear la carpeta: {0} ({1})"),
        "远程重命名：{0} → {1}" => Some("Renombrado remoto: {0} → {1}"),
        "重命名失败：{0}（{1}）" => Some("Error al renombrar: {0} ({1})"),
        "保留修改时间" => Some("Conservar fecha de modificación"),
        "服务端命令超时：{0}" => {
            Some("El comando del servidor agotó el tiempo de espera: {0}")
        }
        "本机解包任务失败：{0}" => Some("Falló la tarea local de desempacado: {0}"),
        "枚举源目录失败：{0}" => Some("No se pudo enumerar la carpeta de origen: {0}"),
        "源不可读：{0}" => Some("El origen no es legible: {0}"),
        "激活未完成：{0}（注册码未能保存，请重试）" => {
            Some("Activación incompleta: {0} (no se pudo guardar el código de registro; reintente)")
        }
        "目录落位失败：{0}" => Some("No se pudo colocar la carpeta en su destino: {0}"),
        "目标已存在 {0} 个同名项目：" => {
            Some("El destino ya contiene {0} elemento(s) con el mismo nombre:")
        }
        "私钥读取失败：{0}" => Some("No se pudo leer la clave privada: {0}"),
        "端口无效：{0}（需 1-65535），连接未发起" => {
            Some("Puerto no válido: {0} (debe ser 1-65535); no se intentó la conexión")
        }
        "计算失败：{0}" => Some("Falló el cálculo del hash: {0}"),
        "认证超时（{0} 秒）" => Some("La autenticación agotó el tiempo de espera ({0} s)"),
        "设置保存失败：{0}" => Some("No se pudo guardar la configuración: {0}"),

        "设置未保存，正在自动重试" => {
            Some("Configuración sin guardar — reintentando automáticamente")
        }
        "读取失败：{0}" => Some("Error de lectura: {0}"),
        "读取源失败：{0}" => Some("No se pudo leer el origen: {0}"),
        "读取源文件失败：{0}" => Some("No se pudo leer el archivo de origen: {0}"),
        "远程新建文件夹：{0}" => Some("Nueva carpeta remota: {0}"),
        "远程新建文件：{0}" => Some("Nuevo archivo remoto: {0}"),
        "连接超时（{0} 秒）" => Some("La conexión agotó el tiempo de espera ({0} s)"),

        "行 {0}, 列 {1}" => Some("Fila {0}, columna {1}"),
        "此源码编译版不含服务端直达复制组件；请分两步传输（先下载到本机，再上传到目标）" => {
            Some(
                "Esta compilación desde el código fuente no incluye el componente de copia directa entre servidores; transfiera en dos pasos (primero descargue a local, luego suba al destino)",
            )
        }

        "列目录" => Some("Listado de directorios"),
        "列目录失败：{0}" => Some("Error al listar el directorio: {0}"),
        "无会话" => Some("Sin sesión"),
        "操作被中止" => Some("Operación anulada"),
        "SHFileOperation 错误码 {0}" => Some("Código de error de SHFileOperation: {0}"),
        "密码加密失败：{0}" => Some("Error al cifrar la contraseña: {0}"),
        "「{0}」密码加密失败：{1}" => {
            Some("Error al cifrar la contraseña de \"{0}\": {1}")
        }
        "主机尚未保存进存档" => Some("El host aún no se ha guardado en el almacén"),
        "未命名主机" => Some("Host sin nombre"),
        "记录未闭合（存档可能被截断），{0} 条记录不完整" => Some(
            "Registros sin cerrar (el almacén puede estar truncado); {0} registros incompletos",
        ),
        "记录外存在游离字段 {0} 处（存档结构损坏）" => {
            Some("{0} campos sueltos fuera de los registros (estructura del almacén dañada)")
        }
        "存档结构无法识别（不是本程序写出的格式）" => {
            Some("Estructura del almacén no reconocida (no fue escrita por este programa)")
        }
        "密文 Base64 解码失败" => Some("Error al decodificar el texto cifrado en Base64"),
        "DPAPI 解密失败（Win32 错误码 {0}）" => {
            Some("Error al descifrar con DPAPI (código de error Win32 {0})")
        }
        "当前平台不支持凭据加密（DPAPI）" => {
            Some("El cifrado de credenciales (DPAPI) no es compatible con esta plataforma")
        }
        "DPAPI CryptProtectData 失败（code {0}）" => {
            Some("Error de DPAPI CryptProtectData (code {0})")
        }
        "目录嵌套超过 {0} 层上限：{1}" => {
            Some("El anidamiento de directorios supera el límite de {0} niveles: {1}")
        }
        "检测到目录环（符号链接/联接循环）：{0}" => {
            Some("Se detectó un bucle de directorios (ciclo de enlaces simbólicos/junctions): {0}")
        }
        "创建目标目录 {0} 失败：{1}" => {
            Some("Error al crear el directorio de destino {0}: {1}")
        }
        "复制 {0} → {1} 失败：{2}" => Some("Error al copiar {0} → {1}: {2}"),
        "创建目录 {0} 失败：{1}" => Some("Error al crear el directorio {0}: {1}"),
        "打包接收端已断开（任务已暂停/取消/失败）" => {
            Some("El receptor de empaquetado se desconectó (tarea pausada, cancelada o fallida)")
        }
        "连接诊断：KEX={0}（{1}）" => Some("Diagnóstico de conexión: KEX={0} ({1})"),
        "后量子混合" => Some("híbrido postcuántico"),
        "非后量子协商" => Some("negociación no postcuántica"),
        _ => None,
    }
}

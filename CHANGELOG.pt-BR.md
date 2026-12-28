# Registro de alterações

English | [简体中文](CHANGELOG.zh-CN.md) | [繁體中文](CHANGELOG.zh-TW.md) | [Русский](CHANGELOG.ru.md) | [Español](CHANGELOG.es.md) | [日本語](CHANGELOG.ja.md) | [Deutsch](CHANGELOG.de.md) | [한국어](CHANGELOG.ko.md) | [Français](CHANGELOG.fr.md) | Português (Brasil)

## [0.9.6] - 2026-12-28

### Adicionado

- Negociação prioritária de troca de chaves pós-quântica: `mlkem768x25519-sha256` colocado em primeiro lugar na ordem de negociação
- Metadados do executável do Windows completados; manifesto `asInvoker` aprimorado; ícone atual do aplicativo mantido

### Alterado

- Atualizações de dependências
- Melhorias de interface

## [0.9.5] - 2026-12-21

### Adicionado

- Realce de sintaxe no editor integrado (syntect + two-face, mais de 100 linguagens; paletas Nord escura / InspiredGitHub clara; arquivos com mais de 1 MiB ou 20.000 linhas voltam a texto simples)

### Corrigido

- Ajustes da interface

## [0.9.4] - 2026-12-07

### Alterado

- Atualizações de dependências: egui 0.38, russh 0.66.1 (com duas correções de segurança), russh-sftp 4.0, wgpu 30.0.2; toolchain Rust 1.100.1

### Corrigido

- As mensagens da interface agora são totalmente cobertas pelo dicionário de idiomas em todos os seis idiomas
- Fechar a última aba do painel esquerdo agora se comporta como a do painel direito (volta à tela-guia de estado vazio)

## [0.9.3] - 2026-12-02

### Adicionado

- Mais quatro idiomas de interface: Traditional Chinese, Русский, Español, 日本語; o aplicativo segue o idioma do sistema na primeira execução
- Pacotes de idiomas comunitários externos (`locales\*.toml` ao lado do executável) podem adicionar um idioma ou ajustar finamente as traduções integradas
- Solicitação de confirmação antes de excluir um host
- Agora um diálogo aparece quando a abertura do editor externo falha

### Alterado

- Refinamentos na interface

### Corrigido

- Os elementos da interface permanecem no idioma selecionado após a troca
- Menus de contexto de caixas de texto não funcionando no painel de hosts e nas páginas de configurações

## [0.9.2] - 2026-11-24

### Adicionado

- Servidor MCP integrado (`ifreesftp mcp`, stdio): clientes MCP podem navegar em diretórios remotos e transferir arquivos por meio dos hosts existentes; ferramentas baseadas em caminho são protegidas pela lista de permissões `mcp_daemon.json` (lista vazia rejeita tudo por padrão), exclusões são confirmadas em duas fases e as escritas usam bloqueio otimista — consulte [docs/mcp.md](docs/mcp.md)
- Nova categoria "MCP" nas Configurações: visão geral, acesso ao arquivo de configuração e link para a documentação
- Vários refinamentos na lógica de configurações

### Alterado

- Polimento do tema claro/escuro

### Corrigido

- Correções na interface

## [0.9.1] - 2026-11-18

### Adicionado

- Arrastar arquivos do Explorer para um painel remoto faz o upload imediatamente; Shift+drop apenas prepara o lote para revisão, enfileire manualmente
- Mais dois modos de seleção por elástico: Shift+arrastar a partir de uma linha e elástico arrastando com o botão direito

### Alterado

- Conectar a um host agora abre aba diretamente, sem a capa inicial de estado vazio
- Pequenos aprimoramentos na interface

### Corrigido

- Pequenas correções na interface

## [0.9.0] - 2026-11-07

Primeiro lançamento da edição nativa em Rust: uma reescrita do cliente C#/WinUI 3 em um único exe, sem runtime empacotado (eframe 0.37 / egui, russh 0.65).

### Adicionado
- Janela principal de painel duplo com múltiplas abas: abas independentes dos dois lados (local ou remoto), painel de cartões de hosts, sessões por aba.
- Conexões reais SSH/SFTP (russh, backend ring): autenticação por senha e chave privada (OpenSSH/PEM), keep-alive, tempos limite de conexão/operação, novas tentativas com atraso.
- Segurança de conexão: confirmação da impressão digital do host na primeira conexão (SHA256) com arquivos fixados, barreira silenciosa fail-closed para conexões de transferência e exec, rejeição direta de chaves de servidor alteradas.
- Fila de transferência: transferências por arrastar e soltar e menu de contexto, progresso por arquivo, abas de aguardando/falhados, reexecução em lote; transferências de diretórios aceleradas por tar acima de um limite de contagem de arquivos (empacotamento no servidor, fluxo único) com fallback por arquivo; transferências retomáveis a partir de offsets de bytes.
- Verificação pós-transferência (desativada por padrão): hashing no servidor pelo canal exec (SHA-256/512; SM3 via openssl no servidor), arquivos divergentes marcados como falhados.
- Ferramentas de servidor: grade de chmod com busca em tempo real, diálogo de checksum SHA-256/SHA-512/SM3, console de comandos do host com log de sessão completo, exclusão de diretórios no servidor com `rm -rf` e fallback de recursão SFTP.
- Editor integrado com edição remota e salvamento de volta: download de cópia temporária, detecção de conflito de mtime, limpeza de temporários por host; suporte a editor externo.
- Assistente de importação de sessões: varredura com consentimento prévio de WinSCP (INI/registro), Gerenciador de Sites do FileZilla, PuTTY, OpenSSH `~/.ssh/config` e arquivos do iFreeSftp; prévia com detecção de duplicatas; senhas e comandos pós-login nunca são importados.
- Comparação de arquivos na navegação sincronizada, seleção múltipla por elástico, temas claro/escuro, alternância entre chinês e inglês em tempo de execução.
- Registro (apenas builds de release): verificação offline de códigos de registro com ECDsa P-256, emblema de apoiador, avisos remotos; builds compilados deste repositório não têm entrada de ativação.
- Reforço de segurança: detecção de loop de diretórios e limite de profundidade de 128 níveis nas varreduras locais, tempo limite para confirmação de impressão digital, fila ociosa sem loop ocupado.

### Notas
- Consulte a matriz de capacidades do README para ver as diferenças intencionais em relação à edição C# (preservação de mtime por arquivo, decisões de conflito em nível de lote, sem fallback de verificação local, SM3 somente no servidor).
- Transferência direta remoto→remoto no servidor (um único `cp` no servidor) está planejada, mas ainda não foi lançada; cópias no mesmo host atualmente passam pela máquina local.

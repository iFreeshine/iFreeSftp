# iFreeSftp

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Русский](README.ru.md) | [Español](README.es.md) | [日本語](README.ja.md) | [Deutsch](README.de.md) | [한국어](README.ko.md) | [Français](README.fr.md) | Português (Brasil)

Um cliente SFTP de dois painéis e múltiplas abas para Windows e Linux — rápido, seguro e totalmente gratuito. Implementação nativa em Rust + egui, binário de arquivo único, nenhum runtime embutido.

![Version](https://img.shields.io/badge/version-0.9.4-4C8BF5) ![License](https://img.shields.io/badge/license-AGPL--3.0-4C8BF5) ![Platform](https://img.shields.io/badge/platform-Windows_%7C_Linux-4C8BF5)

Site <https://ifrees.top> · Releases <https://github.com/iFreeshine/iFreeSftp/releases> · Obter um código de registro <https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115>

> **Grátis para sempre**: todos os recursos são e continuarão sendo gratuitos para todos os usuários. O selo de apoiador é uma marca de honra puramente voluntária — o registro nunca desbloqueia nem restringe nada.
>
> **Licença**: publicado sob a [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html). Este repositório é um **snapshot público do código-fonte** — o código de módulos privados (registro/atualização e outros) foi excluído intencionalmente. Compilar a partir deste código funciona de imediato (sem entrada de ativação; veja Compilação abaixo). Ele é publicado para demonstração e para fork, e **não há garantia de que corresponda ao aplicativo publicado**.

---

## Capturas de tela

| | |
|---|---|
| ![Dois painéis, tema escuro](docs/screenshots/1.png) | ![Dois painéis, tema claro](docs/screenshots/2.png) |
| ![Importação de sessões](docs/screenshots/3.png) | ![Checksum](docs/screenshots/4.png) |

## Por que iFreeSftp

- **Transferências multipastas ultrarrápidas** — diretórios acima do limite são empacotados com tar no servidor em um único fluxo e desempacotados na chegada: uma árvore de 10.000 arquivos se move em uma única viagem em vez de conversa arquivo por arquivo; uploads, downloads e remoto→remoto no mesmo host recebem o mesmo tratamento, com fallback automático por arquivo, retomada por deslocamento de bytes e hash opcional após a transferência (SHA-256/512/SM3, calculado localmente e no servidor) para detectar corrupção cedo
- **Decisões de conflito por arquivo** — o diálogo de sobrescrita é uma checklist: marque exatamente quais arquivos sobrescrever e desmarque o restante, com selecionar tudo para o lote; itens cujo destino é mais novo que a origem começam desmarcados, então um único arquivo alterado nunca força uma escolha de tudo-ou-nada
- **Dois painéis, múltiplas abas estilo IDE** — as duas janelas de pastas hospedam abas independentes (locais ou remotas), para trabalhar em vários hosts ao mesmo tempo sem malabarismo com janelas
- **Servidor MCP integrado** — conecte seu assistente de IA aos seus servidores: clientes MCP como Claude Desktop e Cursor navegam diretórios remotos e movem arquivos pelos seus hosts existentes, com lista de permissão de caminhos, confirmação de exclusão em duas fases e log de auditoria completo (veja [docs/mcp.md](docs/mcp.md))
- **Importação de hosts com um clique** — migrando do WinSCP, FileZilla, PuTTY ou do config do OpenSSH? Seus hosts vêm com você: varredura local com consentimento primeiro, pré-visualização com detecção de duplicados, marque o que importar; apenas metadados de conexão migram, senhas nunca são lidas
- **Seguro por padrão** — impressões digitais de hosts são confirmadas na primeira conexão (SHA256) e fixadas depois; chave de servidor alterada é rejeitada de imediato para barrar ataques man-in-the-middle; senhas são armazenadas criptografadas; todo link enviado pelo servidor (avisos, atualização, compra) passa por uma proteção estrita somente http(s) antes de ser aberto
- **Editor integrado com edição remota e reenvio** — baixe uma cópia temporária, edite, salve, upload automático; a detecção de conflito de mtime avisa quando o arquivo mudou por baixo dos panos
- **Ergonomia de gerenciador de arquivos de verdade** — transferência por arrastar e soltar, seleção múltipla com elástico, comparação de arquivos em navegação sincronizada, fila de transferência com progresso por arquivo e repetição
- **Ferramentas de servidor à mão** — grade de chmod com busca em tempo real, checksums no servidor, console de comandos do host com log completo da sessão; `rm -rf` no servidor para exclusão rápida de diretórios, com fallback de recursão SFTP
- **Tratamento de conexão cuidadoso** — tempos limite de conexão/operação, repetição com atraso, keep-alive; erros aparecem na barra de status e no painel de log em vez de travar para sempre
- **Arquivo único, sem instalação** — um arquivo portátil, nenhum runtime para instalar: um exe do Windows cuja tabela de importação contém apenas DLLs do sistema, ou um tar.gz do Linux; temas claro/escuro, interface em inglês e chinês alternável em tempo de execução

## Como se compara

Como o iFreeSftp se posiciona frente aos clientes SFTP mais usados no Windows (compilado a partir da documentação pública dos fornecedores, outubro de 2026 — correções são bem-vindas via issue):

| | iFreeSftp | WinSCP | FileZilla | MobaXterm |
|---|---|---|---|---|
| Licença | AGPL-3.0, grátis | GPL, grátis | GPL, grátis | Freemium (edição Home limitada, Pro pago) |
| Dois painéis, abas independentes nos **dois** lados | ✓ | abas só de sessões, painéis fixos | painéis fixos, sem abas | abas de terminal + navegador SFTP na barra lateral |
| Remoto→remoto direto no servidor | △ planejado — cópias no mesmo host hoje passam pela sua máquina como um único fluxo empacotado (tar) | retransmite arquivo por arquivo pelo seu PC | ✗ não suportado | ✗ não suportado |
| Edição remota com reenvio automático | ✓ | ✓ | △ pergunta ao salvar | △ pelo navegador SFTP |
| Comparação de duas pastas com navegação sincronizada | ✓ | ✓ (synchronize) | ✗ | ✗ |
| Checksums no servidor (SHA-256/512, SM3) | ✓ (SM3 só via openssl do servidor) | ✓ | ✗ | ✗ |
| Exe único portátil, sem instalação | ✓ | ✓ | △ | ✓ |
| Servidor MCP integrado (integração com IA) | ✓ | ✗ não integrado | ✗ | ✗ |

## Download

Pegue o `iFreeSftp-vX.Y.Z-win-x64.zip` mais recente na página de [GitHub Releases](https://github.com/iFreeshine/iFreeSftp/releases) ou no [ifrees.top](https://ifrees.top):

```
ifreeSftp.exe           # single exe — that's all (no runtime, no DLLs to bundle)
```

Descompacte em qualquer lugar e execute `ifreeSftp.exe`. Ou compile a partir do código-fonte (abaixo).

> Baixe apenas pelos links acima; cópias reempacotadas por terceiros não têm garantia de integridade.

## Capturas de tela

<!-- TODO: Rust UI screenshots pending — see MIGRATION.md §7. Do not reuse the C#/WinUI 3 screenshots. -->

## Compilar a partir do código-fonte

Requisitos: Windows e [Rust](https://rustup.rs) (toolchain fixada por `rust-toolchain.toml`).

```powershell
.\build.ps1 build      # Debug build (compiles out of the box)
.\build.ps1 test       # cargo test
.\build.ps1 run        # Build and run
.\build.ps1 release    # Release source-verification build -> release\ifreeSftp-<ver>-win64.exe (runs version checks first; NOT a release artifact - release builds come from the private repo)
.\build.ps1 clean      # Clean
```

Nota: a verificação offline do registro exige um módulo privado de código fechado e **não** está disponível neste repositório; uma compilação feita deste código simplesmente não tem entrada de ativação. **O aplicativo publicado (Windows 64 bits, Microsoft Store, Linux) é compilado a partir do repositório privado de desenvolvimento e sempre inclui o registro** — não há garantia de que este snapshot de demonstração corresponda a ele.

## Estrutura do repositório

```
ifreeSftp/                     # Rust workspace (src/ + build.rs + Cargo.toml + toolchain pins)
tools/
└── check-version.ps1          # Version consistency gate (Cargo.toml <-> README badge <-> CHANGELOG)
.github/workflows/build.yml    # CI: source build + test on push/PR
docs/screenshots/              # Screenshots
build.ps1                      # Build script
MIGRATION.md                   # Update & release rules for this repository (read before changing)
```

## Funcionalidades

| Módulo | Destaques |
|---|---|
| Janela principal | **Dois painéis + múltiplas abas**: cada lado hospeda abas independentes (barra de abas estilo IDE); por aba, navegação local ou conexão remota; fila de transferência, painel de comandos/log do host |
| Conexão | conexões russh (backend ring), autenticação por senha ou chave privada (OpenSSH/PEM), keep-alive |
| Gerenciador de hosts | cartões de host: adicionar/editar/duplicar/excluir, clicar para conectar, host ativo em destaque |
| Importação de sessões | importação com um clique de WinSCP (INI/registro), do Gerenciador de Sites do FileZilla, do PuTTY, do `~/.ssh/config` do OpenSSH e do arquivo próprio do iFreeSftp; assistente com consentimento primeiro, pré-visualização e deduplicação; senhas e comandos de login nunca são importados — apenas metadados de conexão |
| Segurança de conexão | confirmação da impressão digital do host (SHA256) na primeira conexão, lembrada depois; chave de servidor alterada é rejeitada de imediato (proteção contra MITM) |
| Tempos limite e repetições | tempo limite de conexão, por operação (erros exibidos na barra de status e no painel de log), máximo de repetições, atraso entre repetições, intervalo de keep-alive |
| Transferência | arrastar e soltar e menu de contexto; transferências de diretórios são empacotadas em um fluxo tar quando o número de arquivos cruza o limite (fallback por arquivo); transferências retomáveis; fila com abas de espera/falhas e reexecução completa; proteção contra loop de diretórios e profundidade de 128 níveis |
| Verificação pós-transferência | hash opcional dos dois lados (SHA-256/512/SM3): sempre calculado localmente, mais comandos no servidor pelo canal exec quando disponível; arquivos divergentes são marcados como falhos; ignorado quando qualquer lado não consegue gerar um hash (veja a matriz de capacidades) |
| Configurações | categorias (aparência/conexão/editor/transferência/registro), aplicação em tempo real, persistidas como JSON em `%LOCALAPPDATA%\iFreeSftp\` |
| Selo de apoiador | ativação por código de registro na versão de ifrees.top (verificação offline com ECDsa P-256), selo dourado "Supporter", avisos remotos (a ativação não está incluída em compilações a partir do código deste repositório); o registro nunca muda funcionalidades |
| Localização | Português (Brasil)/English/简体中文/繁體中文/Русский/Español/日本語/Deutsch/한국어/Français alternáveis em tempo de execução, além de pacotes de idioma da comunidade via `locales\*.toml` ao lado do exe; todas as strings traduzidas |
| Temas | Escuro / claro |
| Edição de arquivos | editor integrado: menu "Editar" detectado pelo conteúdo (sondagem dos primeiros 8 KB, não listas de extensões), números de linha, busca, desfazer; editor externo suportado |
| Edição remota | download de cópia temporária + upload automático ao salvar; detecção de conflito de mtime com diálogo de confirmação; limpeza de temporários por host |
| Menus de contexto | menu local completo (transferir para o outro lado, editar, renomear, excluir, nova pasta/arquivo, atualizar); o menu remoto adiciona grade de chmod com busca em tempo real e checksums SHA-256/SHA-512/SM3 |
| Comparação de arquivos | limitada à navegação sincronizada; alinha as duas listas por nome e destaca linhas presentes em só um lado (atenção) e as que diferem em tamanho/mtime (crítico) |
| Seleção com elástico | arraste para selecionar várias entradas nas duas listas, Ctrl para adicionar |
| Servidor MCP | servidor MCP (Model Context Protocol) integrado nas versões publicadas: 18 ferramentas cobrindo sessões, navegação, transferência e exclusão; lista de permissão de caminhos (`allow_roots`), limites de taxa, exclusão em duas fases com token de confirmação, log de auditoria — veja [docs/mcp.md](docs/mcp.md) |

## Arquitetura

Aplicativo de desktop sem backend de servidor; um único crate de workspace:

- **UI**: egui 0.37 / eframe — `src/ui/` (painéis, diálogos, painel de hosts, configurações, janela do editor, assistente de importação)
- **SSH/SFTP**: russh 0.65 (backend ring) + russh-sftp 3.0; uma thread de trabalho dedicada roda um runtime tokio current-thread, e a thread da UI troca comandos/eventos por canais sem nunca bloquear o frame
- **Transferência**: worker de fila com modo de diretório acelerado por tar, retomada, verificação pós-transferência, caminhada de diretórios com pilha explícita e proteções de loop/profundidade
- **Registro**: a verificação offline com ECDsa P-256 vive em um módulo de código fechado que não faz parte deste repositório (veja a nota de capacidades acima)
- **Runtime**: Rust `x86_64-pc-windows-gnu`, linkagem CRT autônoma — a tabela de importação contém apenas DLLs do sistema do Windows

## Matriz de capacidades (texto público)

Onde o comportamento difere da edição C# ou de expectativas ingênuas, esta tabela é a referência:

| Capacidade | Status | Observações |
|---|---|---|
| Preservação de mtime por arquivo | **Suportado** | uploads definem o mtime remoto (SFTP SETSTAT); downloads restauram o mtime local; transferências tar carregam o mtime nativamente; alternador nas configurações de Transferência ("Preservar data de modificação após a transferência") |
| Preservação de mtime em transferências tar | Suportado | arquivos tar carregam mtime/permissões nativamente, nos dois sentidos |
| Decisões de conflito de transferência | Por item | o diálogo de sobrescrita é uma checklist por arquivo — marque para sobrescrever, desmarque para pular, selecionar tudo para o lote; itens com destino mais novo começam desmarcados; cancelar descarta todo o lote pendente |
| Estrutura da verificação pós-transferência | Duplo lado | o lado local é sempre calculado (M-11, incluindo SM3); o lado do servidor depende do canal exec — se qualquer lado não conseguir gerar um hash, a verificação é pulada para aquele arquivo |
| SM3 | **Suportado localmente** | implementação de streaming embutida da GB/T 32905-2016 (`src/sm3.rs`, zero dependências novas, fixada aos vetores de teste do apêndice A do padrão); SM3 no servidor funciona via `openssl dgst -sm3` quando disponível |
| Hash no servidor em servidores Windows | Não suportado | shell não POSIX; o menu de checksum fica desativado |
| Chaves privadas `.ppk` | Não suportado | russh só lê chaves OpenSSH/PEM |
| hosts.json corrompido | Backup com marca de tempo | o arquivo ilegível é copiado integralmente para `hosts.json.corrupt-{timestamp}.bak`, um aviso vermelho no painel de hosts mostra para onde os dados foram, e a parte legível ainda é carregada |

## Registro / selo de apoiador

Configurações → Registro (builds de release): código de registro verificado offline, selo dourado "Supporter", avisos remotos. **O registro nunca muda funcionalidades** — o selo é pura honra. A verificação roda totalmente offline (ECDsa P-256). Uma compilação deste repositório não tem entrada de ativação.

## Patrocínio

Se o iFreeSftp economiza o seu tempo, uma pequena patrocinação mantém o desenvolvimento em andamento — e vem com um selo dourado **Supporter** no aplicativo:

- Internacional: [Ko-fi Commissions](https://ko-fi.com/ifrees/commissions?commissionAlias=61b90e1115) — peça um código de registro diretamente
- China continental: [爱发电 · item de código de registro](https://afdian.com/item/3a69f926c4ac11f1878052540025c377) (WeChat / Alipay; os detalhes completos podem exigir login)

Depois de patrocinar, abra uma solicitação no Ko-fi Commissions ou no 爱发电 com o nome que quer no selo; o autor envia de volta um código de registro assinado (veja Configurações → Registro).

## Licença

[GNU AGPL-3.0](LICENSE) — Copyright © 2026 [ifrees.top](https://ifrees.top)

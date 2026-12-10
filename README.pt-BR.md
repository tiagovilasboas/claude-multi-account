# claude-multi-account

[![ci](https://github.com/tiagovilasboas/claude-multi-account/actions/workflows/ci.yml/badge.svg)](https://github.com/tiagovilasboas/claude-multi-account/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) ![macOS](https://img.shields.io/badge/platform-macOS-lightgrey)

[English](README.md) · **Português**

<picture>
  <source media="(max-width: 600px)" srcset="docs/art/cover/cover-phone.webp">
  <img src="docs/art/cover/cover.webp" width="1280" alt="Um Mac com duas janelas do Claude Desktop abertas lado a lado, Personal e Work, cada uma com o seu ícone na barra de título; um terminal roda claude-work; o Dock mostra quatro ícones do Claude: o laranja padrão e depois azul, verde e amarelo, um por conta.">
</picture>

*Não oficial · sem vínculo com a Anthropic*

**Várias contas do Claude lado a lado no mesmo Mac: Claude Desktop e Claude Code, cada conta com login próprio e ícone próprio no Dock.**

Um binário Rust pequeno (`cma`). Sem Node, sem Electron próprio. O único processo em segundo plano é um vigia pequeno, que mantém cada conta na própria pasta de dados. Ele abre o app Claude de verdade, então o Claude roda tão rápido quanto sempre.

> **Não oficial.** Sem vínculo com a Anthropic. Use só com contas que você tem direito de usar; não é forma de contornar limites de uso nem regras de compartilhamento de conta.

```bash
cma add work --color blue
cma add clientes --color green
```

```
Dock:      Claude        Claude 🔵 Work      Claude 🟢 Clientes
Terminal:  claude        claude-work         claude-clientes
```

## Por que eu criei

Eu uso o Claude com mais de uma conta: o meu plano pessoal e outras de trabalho. Sair e entrar o dia todo, perdendo os chats abertos e o login do Claude Code a cada troca, era o problema. O `cma` deixa cada conta na sua janela, com o seu ícone, logada de vez.

**Para quem é:** quem mantém contas separadas para o pessoal e o trabalho, para clientes ou empresas diferentes, ou para planos diferentes que já paga. Ele não junta contas nem passa uso de uma para outra: cada conta segue com o próprio plano e os próprios limites.

### O que cobre

- **Claude Desktop por conta:** janela, login e chats próprios, abertos ao mesmo tempo que os das outras.
- **Claude Code por conta:** login próprio, com `cma code <nome>` ou `claude-<nome>`, e na aba Code do app Desktop.
- **Um ícone por conta** no Dock e no Cmd-Tab, em uma de sete cores; o seu Claude padrão continua laranja.
- **Um setup para todas as contas:** skills, agents, commands, hooks, plugins, `settings.json` e `CLAUDE.md` vêm do seu `~/.claude`.
- **Atualizações do Claude:** a cópia de cada conta se atualiza na próxima vez que você abre.

### O que não faz

- Não junta contas, não soma uso e não aumenta o limite de nenhum plano.
- Não compartilha nem copia login entre contas, nem entre pessoas.
- Ainda não roda no Windows nem no Linux.

## O que ele faz diferente

- **O ícone acompanha a janela.** Cada conta roda um clone APFS do `Claude.app` (cópia instantânea que não ocupa disco extra) com o ícone do Claude recolorido na sua cor como ícone personalizado do Finder. O Dock e o Cmd-Tab mostram esse ícone com a janela aberta, não só num atalho. Os arquivos assinados do app não são tocados, então o macOS segue aceitando a assinatura da Anthropic.
- **Atualizações continuam funcionando.** A cada abertura o clone é comparado com `/Applications/Claude.app`; se o Claude atualizou, o clone é refeito e o ícone redesenhado.
- **As contas não se misturam depois de uma atualização.** O Claude se reabre sozinho ao atualizar, sem a pasta de dados da conta. Um vigia pequeno (`cma guard`, iniciado no login) percebe e reabre a conta na pasta dela, então duas janelas nunca ficam na mesma conta.
- **Uma conta = Desktop + Code.** `cma add work` também dá ao Claude Code uma pasta de config própria (`CLAUDE_CONFIG_DIR`), então `claude-work` tem login separado. Skills, agents, commands, hooks, plugins, `settings.json` e `CLAUDE.md` vêm do seu `~/.claude` por link: muda uma vez, toda conta vê. Credenciais, histórico e sessões nunca são compartilhados.

## Instalar

```bash
brew install tiagovilasboas/tap/claude-multi-account
```

Ou pelo código-fonte, com Rust: `cargo install --git https://github.com/tiagovilasboas/claude-multi-account` (e confira se `~/.cargo/bin` está no seu `PATH`).

Precisa de macOS e do Claude Desktop em `/Applications` (ou `~/Applications`). Claude Code é opcional.

## Usar

```bash
cma add work --color blue     # launcher em ~/Applications, clone e config do Code
cma open work                # abre o Claude Desktop dessa conta: faça login uma vez
cma code work                # Claude Code nessa conta: rode /login uma vez
eval "$(cma shell-init)"     # cria claude-work, claude-clientes... (coloque no ~/.zshrc)
cma login work               # login com os outros Claude fechados; depois reabre
cma list                     # contas e quais janelas estão abertas
cma remove work              # tira do Dock, mantém os logins
cma remove work --delete-data
```

Cores: blue, cyan, green, yellow, graphite, slate, white. Arraste `~/Applications/Claude Work.app` para o Dock.

## Novidades

As últimas versões, em resumo. A lista completa está no [CHANGELOG](CHANGELOG.md) (em inglês).

- **0.1.12:** o `cma login <nome>` faz o login de uma conta com os outros Claude fechados e depois reabre todos, para o link de login não cair em outra janela. Os pacotes de release agora têm atestado de procedência (`gh attestation verify`).
- **0.1.11:** o primeiro `cma open` de uma conta copia para ela as sessões da aba Code que já estavam em `~/.claude/projects`, então as sessões antigas mantêm as mensagens.
- **0.1.9:** a aba Code do app Desktop é por conta: o app de cada conta guarda as sessões e o login do Claude Code na pasta de config da própria conta.
- **0.1.7 e 0.1.8:** abrir uma conta é seguro em corridas (duas aberturas ao mesmo tempo, uma atualização no meio), um app em execução nunca é substituído, e as pastas das contas são privadas do seu usuário (modo 700).
- **0.1.5 e 0.1.6:** o vigia se instala sozinho como item de login e reinicia quando o `cma` é atualizado.

## Limites conhecidos

- **O link de login pode chegar na janela errada.** O login volta por um link `claude://`, e com várias cópias do Claude abertas é o macOS que escolhe quem recebe. Em dezembro de 2026, o Claude descarta um retorno de Google ou SSO que a janela não iniciou, então esses casos falham sem risco. O link de login por e-mail não é conferido: a janela que receber entra na conta. O `cma login <nome>` evita isso: lista os outros apps do Claude abertos, fecha todos depois da sua confirmação, abre a conta e reabre os outros quando você aperta Enter. Sessões em andamento nos apps fechados param, então rode pelo Terminal, não por um shell dentro do Claude.
- **O título da janela e o nome no seletor de apps continuam "Claude".** Eles vêm do bundle assinado; mudar quebraria a assinatura. A cor do ícone é o que diferencia as contas.
- **Um vigia roda em segundo plano.** O atualizador do Claude reabre o app de uma conta sem a pasta de dados dela, e abrir o clone direto faz o mesmo; o app rodaria então no perfil padrão do Claude. O `cma guard`, um item de login que o `cma add` instala, encerra essa instância em cerca de um segundo e reabre a conta do jeito certo. O `cma list` avisa quando o vigia não está rodando. As correções ficam em `~/.claude-accounts/guard.log`.
- **A aba Code do app Desktop também é por conta.** O app de cada conta inicia com `CLAUDE_CONFIG_DIR` apontando para a pasta de config do Claude Code daquela conta, então a aba Code guarda as sessões ali, junto com o `cma code <nome>`, e não em `~/.claude`. O primeiro `cma open` de uma conta copia para ela, uma vez, as sessões que já estão em `~/.claude/projects`; depois disso cada conta guarda as suas.
- **Servidores MCP são por conta.** O Claude Code guarda isso no `.claude.json`, junto com dados da conta, então o `cma` não compartilha.
- `CLAUDE_CONFIG_DIR` e `--user-data-dir` funcionam hoje, mas a Anthropic não os documenta como recurso de várias contas; uma atualização do Claude pode mudar isso.

Detalhes de funcionamento, desenvolvimento e créditos: [README em inglês](README.md).

## Licença

MIT © Tiago Vilas Boas

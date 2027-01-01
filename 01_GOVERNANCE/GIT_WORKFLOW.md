# Fluxo Git e GitHub

## Repositório

A decisão DEC-004 determina que o repositório do produto seja privado. **Divergência observada em 2027-01-01:** a API do GitHub retornou `private: false` para `macrifilho13-netizen/Capri`; portanto, a configuração remota observada é pública, apesar da decisão aprovada. Até que o responsável corrija essa divergência por ação autorizada, trate todo o conteúdo versionado como público. Não commit arquivos pessoais, credenciais, tokens, dados confidenciais, dumps, conversas privadas ou segredos. Não altere a visibilidade, permissões ou branch protection sem autorização humana específica. A integração direta do GitHub é o método escolhido quando estiver conectada e autorizada; confirme identidade, repositório e permissões em cada sessão. Nunca infira endereço a partir do nome Capri.

## Branches

- Uma branch por missão: `mission/M000X-short-description`.
- Hotfix de segurança: `hotfix/<short-description>` com registro de incidente.
- Não trabalhar diretamente em `main`/branch protegida.
- Antes de criar branch, conferir alterações preexistentes e origem da branch.
- Não descartar mudanças não commitadas.

## Commits

- Um objetivo lógico por commit.
- Mensagem no imperativo, escopo claro, ID de missão quando útil: `M0005: bootstrap minimal GPUI app`.
- Não incluir artefatos locais, caches, tokens, bancos de dados pessoais ou arquivos de build.
- Antes do commit, verificar `git diff`, `git diff --cached`, status e detecção de segredos.

## Pull Request

PR deve conter: missão, contexto, mudança, requisitos/AC relacionados, arquitetura, testes executados com resultados, testes não executados, riscos, breaking changes, migrações e screenshots/logs sanitizados quando úteis.

## Revisão e merge

A IA pode preparar PR quando autorização e ferramentas estiverem disponíveis, mas não aprova nem faz merge sozinha. Merge exige aprovação humana. CI verde não substitui revisão. Após merge autorizado, conferir commit resultante e estado da branch.

## Operações proibidas sem autorização

Force push, rebase compartilhado, exclusão de branch, alteração de branch protection, gestão de secrets, publicação, merge, remoção de histórico e alteração de acesso.

## Se GitHub não estiver acessível

Trabalhar apenas localmente dentro das permissões disponíveis. Gerar conteúdo de PR como rascunho documental, marcar integração como não executada e não afirmar que houve push/PR.

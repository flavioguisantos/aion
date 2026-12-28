# Histórico de trabalho

[Memória atual](MEMORIA.md) · [Controle](CONTROLE.md)

## Registro 1 · 2026-12-19 · P01

- Origem — plano V2.1 e aprovações do usuário nesta conversa. SHA-256 do original preservado em UTF-8: `252C9EA078B33E350DF054A3181DC95F50056D230D199775915198C9316ADFAF`.
- Entrega — instruções na raiz, índice, memória, controle, 34 módulos numerados e nove documentos de design. Referências ativas apontam para os módulos. A etapa M0.1 integra M0.
- Verificação documental aprovada com Python 3.12 — 48 arquivos novos, 186 links relativos resolvidos, seções 0–33 e nove notas indexadas, IDs L01–L50 em sequência, blocos delimitados, JSON e TOML válidos e SHA-256 do original preservado. Links externos não foram revalidados.
- Limites — a matriz organiza hipóteses. Estudos comparativos, validação de sintaxe AION e implementação permanecem em aberto.
- Próxima tarefa — P02.

Para novas entradas, acrescentar registro com data, ID, revisão, arquivos, decisões, verificações e resultados, pendências e próxima tarefa. Preservar registros anteriores.

## Registro 2 · 2026-12-19 · E01 parcial e P02 concluída

- D08 — usuário autorizou o início. Git local inicializado com `git init -b main`. Sem commit, remoto ou publicação. Rust 1.90.0 MSVC portátil e cache em `.local-tools/` ignorada. Componentes conferidos por SHA-256 contra o manifesto oficial. Sem alteração global do PATH.
- Entregas — Cargo.toml, Cargo.lock, rust-toolchain.toml, .gitignore, crates/aion-{cli,syntax}, templates/cli, tests, schemas, .github/workflows/ci.yml, README, CONTRIBUTING, SECURITY e docs (arquitetura, ADRs 0001–0009, gramática experimental, ameaças, compatibilidade). Fichas L25/L31 e matriz atualizadas. Plano original preservado.
- Ambiente — Rust ausente do PATH inicial. WSL indisponível na sandbox. Downloads autorizados após falha de DNS. `cargo fetch` concluído. A consulta opcional ao PyPI falhou. Contratos validados com Test-Json e tomllib locais, sem instalar pacote Python.
- Verificação local em PowerShell com ferramentas portáteis e Cargo offline, a partir da raiz:

```powershell
$env:PATH="$PWD\.local-tools\bin;$env:PATH"
$env:CARGO_HOME="$PWD\.local-tools\cargo"
$env:CARGO_NET_OFFLINE='true'
cargo fmt --all -- --check
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./tests/conformance/contracts.ps1 -Python "$HOME\AppData\Roaming\uv\python\cpython-3.12.12-windows-x86_64-none\python.exe"
.\target\debug\aion.exe check templates/cli/src/main.aion --json
.\target\debug\aion.exe check tests/compile-fail/semicolon.aion --json
```

- Resultados — formato, build e lint aprovados. 8 testes Rust passaram, 0 falhas e 0 ignorados. Contratos positivos e negativos de manifesto, diagnóstico e target passaram. Exemplos retornaram 0 e 1 (erro esperado E-PARSE-001, linha 4, coluna 5).
- Limites — apenas sintaxe. Gramática não congelada. Linux e CI remota não executados. Revisão de dependências e licença pendentes. Próxima tarefa P03.

## Registro 3 · 2026-12-19 · Codex · D09 e P03

- Pedido do usuário — manter registro contínuo de todo o trabalho. Regra D09 em `AGENTS.md`, `AION/MEMORIA.md` e `AION/CONTROLE.md`. Revisão 3 marcou início e revisão 4 encerrou P03.
- A inspeção com `git status --short` mostrou `hello/` preexistente nesta etapa. Diretório preservado. O controle incluía Chapel (L35) e o protocolo citava Eiffel (L36). Incluídos ambos sem renumerar a matriz.
- Pesquisa documental em fontes primárias. Criadas fichas L01, L26–L29, L35, L36 e L43 em `AION/design/evidencias/`, com fonte, limitação, alternativa e teste proposto. Atualizados `FEATURE_COMPARISON_MATRIX.md` e `LANGUAGE_RESEARCH.md`. Cinco propostas de adaptação, dois experimentos e um adiamento.
- Validação local com Python 3.12, pathlib e re — 50 IDs únicos, dez fichas vinculadas com classificação correspondente, oito novas fichas com fonte e cenário, links relativos de AGENTS.md e AION resolvidos. Sem alterações de código, execução Rust ou benchmarks. Testes das hipóteses continuam pendentes.
- Próxima tarefa P04 — iniciar por L02–L06. M0.1 e CI remota permanecem em aberto.

## Registro 4 · 2026-12-19 · Codex · D10 concluída

Preferência de alerta registrada em AGENTS.md, controle, histórico e memória. PowerShell confirmou que `[System.Media.SystemSounds]::Exclamation.GetType().FullName` retorna `System.Media.SystemSound`. Reprodução não testada, pois não há ação humana pendente. P04 permanece próxima.

## Registro 5 · 2026-12-19 · Codex · P04

Início após pedido do usuário. Inventário via Get-Content, Get-ChildItem e git status --short. Dez fichas existentes, 40 referências e sete grupos pendentes. Preservar hello/ e a implementação atual.

Avanço · revisão 7. Context7 indisponível no catálogo da sessão. Consulta direta às especificações, manuais e repositórios dos projetos. Criadas fichas L02–L24, L30, L32–L34, L37–L42 e L44–L50 em AION/design/evidencias e vinculadas na matriz. Get-ChildItem confirmou 50 arquivos. Faltam consolidação dos grupos e validação documental.

Conclusão · revisão 8. Criado design/TOOL_COMPARISON.md. Atualizados README, design/FEATURE_COMPARISON_MATRIX.md, design/LANGUAGE_RESEARCH.md, controle, histórico e memória da AION. Consolidadas propostas sobrepostas por decisão, preservando IDs e motivos de retorno dos sete itens adiados.

Validação com Python 3.12, pathlib, re e collections — 50 IDs sequenciais vinculados a fichas com fonte, data, contraexemplo e classificação correspondente. Sete grupos com testes propostos, 23 ferramentas distintas e links relativos resolvidos. As referências externas foram pesquisadas, sem teste automatizado de disponibilidade de cada URL. Sem alteração de código, execução Rust ou benchmark. Próxima etapa P05.

## Registro 6 · 2026-12-19 · Codex · P05

Início após pedido do usuário. A regra anterior excluía conclusões sem intervenção, como P04. D10 revisada em AGENTS.md, controle e memória. Get-ChildItem confirmou o arquivo Windows Notify.wav. Escopo de P05 registrado no controle.

Revisão 10. Criados AION/design/V0_DECISIONS.md e crates/aion-syntax/tests/v0.rs. Atualizados docs/language/spec.md, ADR-0002, índice de ADRs, AION/README.md, LANGUAGE_RESEARCH.md e plano §§4 e 13. Sem alteração no parser. Com o ambiente do registro 2, `cargo fmt --all -- --check` e `cargo test --locked --workspace --test v0` passaram (3 testes). Próxima ação: validar toda a suíte e os vínculos.

Revisão 11. P05 e pesquisa documental M0.1 concluídas. No ambiente do registro 2, passaram `cargo fmt --all -- --check`, `cargo build --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (11 passaram, zero falhas ou ignorados) e contracts.ps1 com o mesmo Python 3.12. Conferência Python dos links locais, nove notas e 12 decisões com sete critérios passou. Sem benchmark ou execução em Linux. `git remote -v` sem resultado. Próxima ação: validar CI em ambiente autorizado. D10: SoundPlayer.PlaySync retornou sucesso com Windows Notify.wav. Audibilidade não verificada.

## Registro 7 · 2026-12-19 · Codex · E01 e D10

Teste inicial solicitado antes do trabalho. PlaySync com Windows Notify.wav fora da sandbox retornou normalmente, mas o usuário confirmou que não ouviu. Git sem remoto. Iniciada validação local da matriz de CI.

Revisão 13. O usuário ouviu o segundo teste com Console.Beep e solicitou quatro alertas. Alteradas D10 e instruções na raiz. D11 autoriza Ubuntu isolado. Verificados SHA-256 da imagem oficial 24.04.5 e de cinco componentes Rust 1.90.0 para Linux. Importação com `wsl --import AION-Ubuntu-24.04 .local-tools/wsl-aion .local-tools/ubuntu-24.04.5-wsl-amd64.wsl --version 2`. A distribuição padrão permaneceu inalterada. Instalação fica em .local-tools, ignorada pelo Git. Não apagar a pasta enquanto a distribuição estiver registrada.

Revisão 14. No Ubuntu da AION, usuário aionci, GCC, libc6-dev, xz-utils, PowerShell 7.7.1, Rust 1.90.0 no prefixo ~/rust-1.90 e cache Cargo offline. Pipeline comum em tests/ci.ps1 chamado por .github/workflows/ci.yml. Em tests/conformance/contracts.ps1, validar manualmente as saídas negativas e terminar pelo caso válido para não propagar o código 3 esperado ao shell da CI. Primeira execução local passou nos dois sistemas com 11 testes por ambiente. Criado tests/ci-wsl.py para repetir em diretório temporário.

Revisão 15. Criado o vínculo ~/rust-1.90.0 para ~/rust-1.90 no usuário aionci. Segunda validação com os comandos abaixo, executados separadamente na raiz.

```powershell
$env:PATH="$PWD\.local-tools\bin;$env:PATH"; $env:CARGO_HOME="$PWD\.local-tools\cargo"; $env:CARGO_NET_OFFLINE='true'; pwsh -NoProfile -File tests/ci.ps1 -Python "$HOME\AppData\Roaming\uv\python\cpython-3.12.12-windows-x86_64-none\python.exe"
wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py
```

Ambos retornaram 0. Formatação, build travado, Clippy com avisos como erros, 11 testes Rust (zero falhas ou ignorados por sistema) e contratos de manifesto, alvo e diagnósticos aprovados. Atualizados CONTRIBUTING.md, docs/targets/compatibility.md e plano §16. Git check-ignore confirmou exclusão do disco WSL. Sem publicação ou execução no GitHub Actions. Próximo passo: obter destino remoto e autorização de envio para verificar os runners hospedados de M0. Nenhum programa AION foi executado.

## Registro 8 · 2026-12-19 · Codex · E01/E02

O usuário informou o primeiro push e solicitou avançar. git status -sb, git branch -vv e git rev-parse HEAD confirmaram main limpa em 935017dc703ca13a90c46db97a6ef6b928d411f7, com origin/main em flavioguisantos/aion.

Revisão 17. Conector GitHub consultado pelo SHA e evento push. [Execução 50568646586](https://github.com/flavioguisantos/aion/actions/runs/50568646586) concluída com sucesso nos jobs check (windows-2025) e check (ubuntu-24.04). M0 concluído. Início do M1 local, sem alterar o exemplo hello do usuário.

Revisão 18. ADR-0028, lexer, parser m1, análise semântica e CLI com seleção de versão. A primeira execução de Clippy detectou result_large_err após incluir a posição relacionada. Ajustada para alocação opcional. Cache incremental no Windows sem suporte a hard links nesta sessão. Desabilitar a compilação incremental apenas na validação local.

Revisão 19. Resolvido também large_enum_variant com indireção nas ramificações. Cargo.toml e Cargo.lock em 0.2.0, sem novas dependências. Alterações em crates/aion-cli e aion-syntax, schemas/diagnostic.schema.json, tests, README, CONTRIBUTING, docs de linguagem, arquitetura, segurança, compatibilidade e ADRs. Executados cargo fmt --all, cargo check --workspace --offline e ambos os comandos do registro 7 (CARGO_INCREMENTAL=0 no Windows). 18 testes por ambiente, zero falhas e zero ignorados, incluindo 20 programas válidos e 24 inválidos em tests/compile-{pass,fail}/m1, contratos positivos e negativos, testes de mutação e profundidade. `aion check ... --json` aceitou hello/src/main.aion e tests/compile-pass/cart.aion e rejeitou tests/compile-fail/duplicate.aion na linha 4 com referência à 3. `Get-Content tests/compile-pass/cart.aion -Raw | cargo run --offline --locked -q -p aion-syntax --example fuzz_stdin` passou, sem campanha prolongada. git diff --exit-code -- hello limpo. CI remota cobre apenas M0. Próximo incremento E03.

## Registro 9 · 2026-12-19 · Codex · E03

Revisão 20. Adicionados crates/aion-ir, ADR-0029, examples/shared-cart, tests/portability.py e tests/wasi.cjs. Atualizados workspace, análise de módulo, tests/ci-wsl.py, plano §13 e documentação de arquitetura, segurança e compatibilidade. No WSL AION-Ubuntu-24.04, verificado SHA-256 do rust-std 1.90.0 wasm32-wasip1, instalado em ~/rust-1.90 pelo usuário aionci. Node.js 18.19.1 via apt somente no Ubuntu.

Executados `cargo fmt --all`, `cargo check --workspace --offline`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, comando Windows do registro 7 com CARGO_INCREMENTAL=0 e `wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m2`. Passaram formatação, compilação, lint, contratos e 21 testes em cada host, zero falhas e zero ignorados. Avaliador de referência e quatro builds via Rust (Linux GNU e WASI Preview 1, níveis 0 e 2) concordaram nos cinco vetores. [Saídas, hashes e limites](../examples/shared-cart/README.md). Python conferiu links locais e hash da fonte. git diff --check e git diff --exit-code -- hello passaram.

Sem publicação. A CI de 935017d não cobre E02/E03. Prova restrita a uma função pública i32 com expressões aritméticas e locais imutáveis. Sem build geral, certificação de destino ou validação de quantidade negativa. E04 começa pelo contrato de propriedade do M3.

## Registro 10 · 2026-12-19 · Codex · G01

Revisão 21. Usuário autorizou commit e push por fase. D12 em AGENTS, controle e memória. Conferidos status e origin. Separei M1 e M2 no índice Git, preservando o diretório de trabalho. git diff --cached --check aprovado para M1. git push origin main confirmou dc06aaa, [CI iniciada](https://github.com/flavioguisantos/aion/actions/runs/50569995122). M2 segue neste commit com as evidências do registro 9. Conferir remoto e CI em E04.

## Registro 11 · 2026-12-20 · Codex · G01 e E04

Revisão 22. Push confirmado e CI aprovada para [M1 dc06aaa](https://github.com/flavioguisantos/aion/actions/runs/50569995122) e [M2 0a2d8dc](https://github.com/flavioguisantos/aion/actions/runs/50570048254). Conferidos histórico, origin/main e estado local na retomada.

M3 parcial. Em aion-syntax, implementados Resource opaco, movimento, reinicialização, empréstimos por chamada, ramificações independentes e efeitos explícitos. aion-ir recusa assinaturas fora do subconjunto puro. Atualizados ADRs 0003/0005, especificação, README, design, backlog e contratos. Novos testes em crates/aion-syntax/tests/m3.rs e exemplos transfer.aion e moved.aion. Corrigidos erros Rust E0621 e E0499 no verificador e E0507 no teste de posição relacionada.

Executados cargo fmt --all, cargo test --locked -p aion-syntax --test m3 (6/6), tests/ci.ps1 no Windows com CARGO_INCREMENTAL=0 e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m2. Formatação, build, Clippy, 27 testes por host, contratos JSON e regressão Linux/WASI passaram. git diff --check e git diff --exit-code -- hello limpos. Sem execução de Resource, liberação determinística ou aplicação de permissões em runtime. Próxima E05, depois biblioteca comum, adaptadores, build reproduzível e bloqueio de release com testes falhos. Conferir SHA e CI de E04 conforme D12.

## Registro 12 · 2026-12-20 · Codex · Publicação E04

Revisão 23. git diff --cached --check passou. O primeiro push de d7bc483 falhou na validação da cadeia de certificados pelo OpenSSL. Resolvido com `git -c http.sslBackend=schannel push origin main`, mantendo TLS e sem alterar configuração persistente. git ls-remote confirmou o mesmo SHA de HEAD em main. [CI de E04](https://github.com/flavioguisantos/aion/actions/runs/50636306187) aprovada no Windows 2025 e Ubuntu 24.04. Atualizados controle, histórico e memória. Próxima tarefa E05.

## Registro 13 · 2026-12-20 · Codex · E05

Revisão 24. [CI do fechamento E04](https://github.com/flavioguisantos/aion/actions/runs/50636449308) aprovada em 92dd0c1. Implementados aion lock DIR e aion check DIR --locked em crates/aion-cli, imports e assinaturas públicas em crates/aion-syntax. Atualizados Cargo.lock, schema de manifesto, contratos, testes CLI, [carrinho local](../tests/projects/cart/aion.toml), README, especificação, ADR-0007, modelo de ameaças e plano §§13/20.

Cargo fetch falhou por DNS na sandbox. Nova execução autorizada baixou toml 0.8.23 e sha2 0.10.9 com dependências fixadas no cache do projeto. Conferidas licenças declaradas com cargo metadata --offline --locked. Cache e índice copiados sem sobrescrever para aionci no Ubuntu isolado. Sem auditoria independente.

Executados cargo fmt --all, cargo clippy --offline --locked --workspace --all-targets -- -D warnings, cargo test --locked --offline -p aion-cli --test cli, tests/ci.ps1 no Windows e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m2. 32 testes Windows e 33 Ubuntu (teste adicional de links Unix), zero falhas, contratos e regressão Linux/WASI aprovados. Geração idêntica do lock em diretórios temporários com LF e CRLF. Cobertos ciclos, alterações, caminhos inválidos, imports transitivos, privados, tipos, efeitos e destinos. aion check hello --json e aion check tests/projects/cart --locked --json passaram. git diff --check e git diff --exit-code -- hello limpos.

Escopo estático local, versão 0.1.0, CLI Linux e bibliotecas Linux/WASI. Sem registro remoto, scripts, execução multipacote, assinatura ou garantia de build binário reproduzível. E06 segue com biblioteca comum e adaptadores. Registrar publicação da E05 no próximo registro conforme D12.

## Registro 14 · 2026-12-20 · Codex · E06

Revisão 25. [E05 d9e50ed](https://github.com/flavioguisantos/aion/actions/runs/50637354468) confirmada na main com CI aprovada. Conferidos §§17 e 29, ADR-0007 e implementação de pacotes e IR. O glob do rg para §17 falhou no Windows, leitura feita com Get-Content. Adicionados perfis core, alloc e std, validação de dependências e efeitos, instrução reject, expansão limitada de chamadas locais e comando probe para avaliar a IR ou emitir Rust por destino. Alterações em crates/aion-syntax, aion-cli, aion-ir, Cargo.lock (dependência interna), schema, examples/shared-cart, tests, README, arquitetura, ameaças, linguagem, compatibilidade, ADRs 0007 e 0023 e plano §17.

Executados cargo check --offline --workspace, cargo fmt --all, cargo clippy --offline --locked --workspace --all-targets -- -D warnings, aion lock examples/shared-cart, tests/ci.ps1 no Windows e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m3. 36 testes no Windows, 37 no Ubuntu, zero falhas. Contratos aprovados e regressão M2 preservada. Rejeição de dependência exclusiva de Linux em WASI antes da emissão. [Vetores e hashes](../examples/shared-cart/README.md) do M3 conferidos no Ubuntu em Linux ELF e WASI Preview 1, otimizações 0 e 2. Cada binário passou em 12 vetores e quatro entradas malformadas. Zero aceito para preço e quantidade. Quantidade negativa tem precedência, preço negativo e overflow têm erros distintos. git diff --check e git diff --exit-code -- hello limpos.

Escopo experimental i32 puro. Perfis verificam declarações, sem APIs completas de alocação, execução de recursos ou permissões. Windows validou o interpretador. E07 tratará de builds reproduzíveis e bloqueio de release. Registrar SHA e CI de E06 na próxima revisão conforme D12.

## Registro 15 · 2026-12-20 · Codex · E07

Revisão 26. [CI E06](https://github.com/flavioguisantos/aion/actions/runs/50638281584) aprovada em 64a821e. Revisados §§06, 10, 19, 28, 29 e ADR-0003. Após erro de glob no rg, §19 lida com Get-Content. Em crates/aion-cli, implementados aion test e aion build --profile release --target para o subconjunto experimental. A suíte do carrinho passou a release-tests.json com hash em aion.lock. Atualizados .gitignore, schemas, testes de CLI, contratos, scripts WSL, documentação de linguagem, ameaças, ADRs 0007/0021, README e plano §§13/28.

Executados cargo fmt --all, cargo clippy --workspace --offline --locked --all-targets -- -D warnings, aion lock examples/shared-cart, aion test examples/shared-cart --target linux-x86_64 --json, cargo test --offline --locked -p aion-cli --test cli release_, tests/ci.ps1 e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m3. Duas rodadas locais, 37 testes Windows e 39 Ubuntu, contratos e regressões M2/M3 aprovados. Zero falhas inesperadas. Mesmos [hashes de release](../examples/shared-cart/README.md) por destino nas duas rodadas. Cada rodada comparou dois builds limpos por destino, 12 vetores por binário e nova execução nos candidatos finais. Falha proposital no último vetor bloqueou ambos. Na segunda rodada, compilador ausente também bloqueou ambos sem resíduos. git diff --check e git diff --exit-code -- hello limpos.

Os hashes do probe com otimização 0 variaram entre diretórios. A evidência de reprodutibilidade vale para os candidatos otimização 2 no mesmo ambiente isolado, sem assinatura, certificação, distribuição ou selo verified. Os binários temporários foram descartados. M3 permanece parcial pelo critério de liberação determinística do ADR-0003. E08 deve testá-lo e rever o aceite. Registrar SHA e CI da E07 na próxima revisão conforme D12.

## Registro 16 · 2026-12-20 · Codex · E08

Revisão 27. [CI de E07](https://github.com/flavioguisantos/aion/actions/runs/50639215251) aprovada em 87d49bc. Revisados ADR-0003, modelo de memória e §§9, 17, 18 e 29. Implementado aion probe FILE emit-resource em crates/aion-cli e crates/aion-ir. O emissor recebe código AION validado, traduz movimentos, empréstimos e retornos para Rust seguro e limita o grafo de chamadas. Adicionados testes CLI, tests/resources, tests/resource_cleanup.py e integração em tests/ci.ps1 e tests/ci-wsl.py. Atualizados README, ADR-0003 e índice, arquitetura, especificação, ameaças, compatibilidade, modelo de memória e matriz de aceite §29.

Executados cargo fmt --all, rustfmt --edition 2024 tests/resources/host.rs, cargo clippy --workspace --locked --offline --all-targets -- -D warnings, cargo test --offline --locked -p aion-cli --test cli resource_, aion probe tests/resources/cleanup.aion emit-resource, tests/ci.ps1 e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m3. Passaram 39 testes Windows e 41 Ubuntu, contratos e checagem de tipos Rust do host. Zero falhas ou ignorados. Linux e WASI executaram os testes de destruição com otimizações 0 e 2. Confirmadas ordem e unicidade na saída, transferência, substituição, reinicialização, chamada parcial, erro de domínio e overflow. Linux confirmou fechamento do descritor de arquivo. Regressões M2/M3 aprovadas, mesmos hashes de candidatos de E07 e bloqueios de ferramenta ausente e suíte com falha. git diff --check e git diff --exit-code -- hello limpos.

M3 concluído no [escopo experimental](plano/29_ROADMAP.md). Windows não executou o módulo gerado. O host Rust fornece os recursos, sem suporte a destrutor falível, abortamento, efeitos externos ou ligação de recursos entre pacotes. Candidatos continuam escalares e sem certificação. E09 inicia o contrato HTTP e o servidor mínimo do M4. Registrar SHA e CI de E08 na próxima revisão conforme D12.

## Registro 17 · 2026-12-20 · Codex · E09

Revisão 28. [CI da E08](https://github.com/flavioguisantos/aion/actions/runs/50640844725) aprovada em 72444c9. Revisados §§9, 17, 20 e 30. Glob do rg para §30 corrigido usando Get-Content. Em crates/aion-cli, crates/aion-server e templates/server, implementados template server, validação da permissão de escuta, handler health AION, build dev offline com lock e relatório, adaptador HTTP/1, sondas, limites, logs de ciclo de vida e encerramento por SIGTERM/SIGINT. Atualizados schemas, tests, workflow, .gitignore, README, [ADR-0010](../docs/adr/0010-http-lifecycle.md), especificação, ameaças, compatibilidade e plano §§9/20.

Após falha DNS na sandbox, cargo fetch autorizado no cache do projeto. Fixadas versões compatíveis indicadas pelo Cargo para Hyper, Tokio, hyper-util e http-body-util em workspace próprio, com Cargo.lock. Conferidas licenças declaradas via cargo metadata, sem auditoria independente. Cache sincronizado com Ubuntu isolado. Testes e Clippy do adaptador iniciados em diretório temporário no WSL, com limpeza direcionada ao final.

Rodados cargo fmt --all, cargo clippy --workspace --offline --locked --all-targets -- -D warnings, cargo test --offline --locked -p aion-cli --test cli server_template, tests/ci.ps1 e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m4. Passaram 40 testes Windows, 42 do workspace e um do adaptador no Ubuntu, contratos e regressões M2/M3, incluindo hashes de release. Duas rodadas HTTP em localhost, projetos descartáveis. GET em /healthz, /readyz e /startupz, 404, 405, alteração do handler para false com resposta 503, caminho personalizado, drenagem normal e cancelamento após prazo, SIGINT e SIGTERM. Rodada final comprovou erro em porta ocupada, schemas dos relatórios e hashes. git diff --check e git diff --exit-code -- hello limpos.

Estado M4 parcial. Somente desenvolvimento em Linux GNU x86_64, um módulo, endereço de loopback, sem TLS, release de servidor ou certificação. E10 segue com o carrinho. Worker, ARM64, auditoria, OCI e Kubernetes continuam pendentes. Registrar SHA e CI da E09 na próxima revisão conforme D12.

## Registro 18 · 2026-12-20 · Codex · E10

E09 publicada em 640df3a4b62c7badea17cff7c4ef9775398762b7, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50642074065). Conferidos memória 28, controle, regras, plano e fontes. E10 aberta para §17.5. Revisados cache e licenças declaradas das dependências de JSON. Cargo metadata offline atualizou o lock isolado do servidor.

Implementados template cart-server e lock de pricing em aion-cli, ligação escalar e limite de chamadas entre módulos em aion-ir, POST /cart/quote em aion-server. Catálogo e soma em AION, multiplicação na biblioteca original. Atualizados schema, contratos, exemplo, especificação e [ADR-0024](../docs/adr/0024-cart-contract.md). A primeira suíte Windows detectou expectativa incorreta de aceitar lock desatualizado sem --locked. Corrigido o teste para exigir E-LOCK-001 e distinguir erros semânticos.

Passaram tests/ci.ps1 (41 testes Windows) e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m4 (43 do workspace e dois do adaptador), formatação, Clippy, contratos e regressões M2/M3 Linux/WASI. tests/server_http.py comparou a entrada de pricing no lock, executou dez vetores JSON incluindo Unicode, zero, adulteração, domínio e overflow, verificou 405, 415 e limite de 16 KiB com tamanho conhecido e em blocos. Recompilação com preço de 150 em vez de 125 alterou três unidades de 375 para 450. Sondas e desligamento preservados. git diff --check e diff de hello limpos.

M4 parcial. Cotação local de desenvolvimento no Linux GNU x86_64, catálogo estático, sem persistência. Sem validação em ARM64, OCI ou Kubernetes. Auditoria pendente. E11 cobre entrega repetida de trabalho. Registrar SHA e CI da E10 na próxima revisão conforme D12.

## Registro 19 · 2026-12-20 · Codex · E11

E10 publicada em dcd7ea37acad09584985d5343a3c2642bb604b1d, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50643036901). Conferidos memória 29, controle, regras, §9, §29 e artefatos. A busca inicial por curinga no Windows foi repetida com filtro de arquivo. E11 aberta para entrega repetida. [ADR-0030](../docs/adr/0030-local-worker.md) detalha a decisão.

Adicionado --worker ID no executável cart-server. Permissão opcional worker_store no manifesto, schema e aion-cli. aion-server compartilha o cálculo da API, serializa gravações com bloqueio local e publica recibo sem sobrescrita antes de confirmar. Sem dependências novas. Atualizados .gitignore, exemplo, README, especificação e plano. Testes em cli.rs, contracts.ps1 e server_http.py.

Passaram tests/ci.ps1 no Windows (41), wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m4 (43 do workspace e dois do adaptador), fmt, Clippy, contratos, regressões Linux/WASI, HTTP e sinais. A primeira chamada do auxiliar WSL aguardou a conclusão do auxiliar Windows e foi repetida. Em 16 entregas concorrentes houve um commit de recibo e 15 replays. Testados SIGTERM antes de gravar, conflito, erros de domínio e armazenamento, diretório público, link simbólico e recuperação após recompilar com preço alterado. Rodada isolada adicional com cargo build --locked -p aion-cli e exercise_worker passou inclusive com perda da confirmação via pipe fechado. git diff --check e diff de hello limpos.

M4 parcial. Linux GNU x86_64 local, uma entrega por processo, sem fila externa, tolerância distribuída ou teste de queda de energia. Próxima E12 para auditoria da CLI. ARM64, OCI e Kubernetes pendentes. Registrar SHA e CI da E11 na próxima revisão conforme D12.

## Registro 20 · 2026-12-20 · Codex · E12

E11 publicada em c1d7e58a5d3f256f4fbcf66c086faa355764680b, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50647761908). Consulta de andamento confirmou M4 parcial e oito marcos em aberto incluindo M4. Conferidos revisão 30, controle, autorização, §9, §19 e contratos. Buscas com curingas incompatíveis com PowerShell foram refeitas com caminhos explícitos. Criado schema próprio para a auditoria.

Implementado aion audit [DIR] --dependencies --capabilities --json. A CLI reutiliza a resolução, o lock e a configuração efetiva do servidor. Cargo metadata --locked --offline identificou licenças declaradas de 33 dependências externas. crates/aion-server/review.json fixa inventário e hashes de Cargo.toml e Cargo.lock. Divergências bloqueiam auditoria e build dev. Ver [ADR-0031](../docs/adr/0031-server-audit.md), README e especificação. Sem instalação.

A primeira suíte Windows reutilizou binário com data futura, detectado pelo contrato JSON e reproduzido em target/e12-19820. Removida a amostra. Recompilação com RUSTFLAGS e WSL expôs falha de Clippy. Simplificada condição de licença e retirado audit do fallback. cargo clean -p aion-cli --offline --locked limpou só artefatos da CLI. Repetidos tests/ci.ps1 com opções padrão e wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m4. Passaram 43 testes Windows, 45 do workspace e dois do adaptador Ubuntu, fmt, Clippy, contratos positivos e negativos, comparação de licenças e hash do build, regressões Linux/WASI, HTTP e worker. git diff --check e diff de hello limpos.

M4 parcial. A auditoria offline não consulta vulnerabilidades, certifica licenças ou verifica arquivos instalados. E13 cobre testes do servidor pela CLI. Pendem base de vulnerabilidades, ARM64, OCI, SBOM e Kubernetes. Registrar SHA e CI da E12 no próximo registro conforme D12.

## Registro 21 · 2026-12-20 · Codex · E13

E12 publicada em 9349e585ca3b31d04bde0b3f0c111f1665dd3540, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50670664624). Conferidos memória 31, controle, regras, §9 e fontes. Leitura de intervalos no PowerShell repetida com -Skip após erro de expressão. Aberta E13 para testes do servidor pela CLI.

Em crates/aion-cli, aion test seleciona a suíte pelo tipo de produto. Servidores usam a compilação dev em diretório privado e executam o binário temporário com ambiente vazio. Relatório server-test 1.0 com cinco verificações, hashes e verified=false. [ADR-0032](../docs/adr/0032-server-tests.md), README, especificação e §9 atualizados. Sem dependência de pacote nova. SIGTERM usa /bin/kill.

Primeiro Clippy detectou empréstimo temporário E0716 na mensagem de erro. Corrigida a assinatura da função anônima. Passaram cargo fmt --all, cargo clippy --workspace --locked --all-targets -- -D warnings, tests/ci.ps1 (43 testes Windows), wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m4 (45 do workspace e dois do adaptador Ubuntu), contratos, regressões Linux/WASI, HTTP e worker. Testes em cli.rs, tests/server_http.py e tests/conformance/release.ps1. Confirmados bloqueios de lock ausente, alvo e host incompatíveis, cinco verificações em shop e hello-api sem criar out, hash do lock igual ao da auditoria, rejeição de verified=true, E-SERVER-004 com health=false em rota personalizada e porta liberada. git diff --check e diff de hello limpos.

M4 parcial. Testes reais em Linux GNU x86_64 isolado. Não testados encerramento forçado da própria CLI, ARM64, OCI e Kubernetes. E14 cobre consulta de vulnerabilidades. SBOM e certificação pendentes. Registrar SHA e CI da E13 no próximo registro conforme D12.

## Registro 22 · 2026-12-20 · Codex · E14

E13 publicada em 04a9ad864f6c5cba7825241ed0e01189d2d33775, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50671336037). Conferidos memória 32, controle, regras, §9, §10, §15 e fontes. cargo-audit e osv-scanner ausentes no PATH. Consultados exportação e schema OSV e três avisos oficiais RustSec, com links na [ADR-0033](../docs/adr/0033-server-advisories.md). Repetidas leituras após erros de formato de retorno web e de seleção de linhas PowerShell.

Download via curl de crates.io/all.zip do OSV em target/e14-osv.zip. SHA-256 93d6be8b96a0a72371adf99f1f7332271a70c37752b2224033b221f2e61ba5dc. tools/prepare_osv.py produziu target/e14-osv.json, SHA-256 ba3ca528faff7fcbe7f8dd415a837657b8a70cd87f9999a234ffdfaae676aef5. 3332 registros, 3202 avisos ativos com entradas crates.io, última modificação 2026-12-19 UTC. Base e projeto de teste ficam em target ignorado. CLI Rust com --vulnerabilities INDEX, relatório 1.1, rejeição de base inválida ou com última alteração há mais de sete dias. Preservada auditoria padrão 1.0. CI Ubuntu consulta exportação atual em push e PR.

Em target/e14-review, aion audit com a mesma base retornou 1 com RUSTSEC-2026-0649, 0650 e 0659 para serde_json 1.0.145. Aplicabilidade por versão. Atualizados manifests e locks da CLI e do servidor via cargo update -p serde_json --precise 1.0.157 e cargo fetch --locked. Conferidos checksums dos dois pacotes, origem e licenças com cargo metadata offline. zmij 1.0.23 MIT substituiu ryu. Atualizado review.json e sincronizados arquivos do cache isolado WSL. Nova execução retornou 0 com 33 dependências e zero correspondências. Test-Json validou o relatório.

Passaram cargo fmt, Clippy, tests/ci.ps1 (44 Windows), tests/ci-wsl.py --m4 (46 do workspace e dois do adaptador Ubuntu), contratos JSON, limites de versões, avisos retirados, duplicados, versões afetadas, corrigidas e índices ausentes, antigos ou futuros. Regressões HTTP, worker e Linux/WASI aprovadas. git diff --check e diff de hello limpos. Sem certificação, assinatura do índice ou análise de explorabilidade. M4 parcial. Próxima E15 para SBOM do servidor. OCI, ARM64 e Kubernetes pendentes. Registrar SHA e CI da E14 na próxima revisão conforme D12.

## Registro 23 · 2026-12-20 · Codex · E15

E14 publicada em 1b6d54290a25f44498ea57c8be7e2c1a6d6460e4, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50672348630). Conferidos revisão 33, controle, regras e §9/§25. A primeira edição do controle não encontrou a linha da E14. Releitura e ajuste sem conflito. Consultados referência CycloneDX 1.6, esquemas oficiais e release de actions/upload-artifact v7.0.2. Referências imutáveis fixadas no validador e no workflow. A tentativa inicial de combinar os esquemas colidiu em signature. As definições JSF foram separadas e o validador repetido com caso positivo e negativo.

Implementados aion sbom e --check, inventário determinístico do projeto e do runtime em crates/aion-cli, sbom.cdx.json no build dev e relatório 1.1 com SHA-256. Schema de build mantém leitura de 1.0. [ADR-0016](../docs/adr/0016-server-sbom.md), especificação, README e §9 atualizados. CI Ubuntu configurada para guardar o inventário do cart-server, aion.lock e report.json por 14 dias.

Passaram cargo fmt --all, cargo clippy --workspace --locked --all-targets -- -D warnings, tests/ci.ps1 (44 Windows), tests/ci-wsl.py --m4 (46 do workspace e dois do adaptador no Ubuntu), contratos e regressões Linux/WASI, HTTP e worker. tests/sbom.py confirmou 36 componentes com aplicação, pricing, runtime e 33 crates externas, relações dos dois locks, licenças, hashes, URLs de pacote e rejeição de adulteração. tests/server_http.py confirmou a igualdade dos bytes de CLI e build nos dois templates e hash do relatório. Em target/e14-review, target/e15.cdx.json passou em tests/conformance/cyclonedx.ps1 e --check com SHA-256 2f282213ee9833ad1b28a145da55266b1026008af1994512178a3ebff2316e3d. git diff --check e diff de hello limpos.

M4 parcial. O inventário cobre insumos dos builds, incluindo pacotes específicos de outras plataformas. Sem análise de binário ou imagem, assinatura, certificação, ARM64 ou Kubernetes. E16 segue com OCI local Linux x86_64. Registrar SHA e CI da E15 na próxima revisão conforme D12.

## Registro 24 · 2026-12-20 · Codex · E16

E15 publicada em 8de0c7b9c990526a1d770f65a1acd19ab6469c55, [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50674283044). Conferidos memória 34, controle, regras, §9 e §25. Consultada a especificação OCI 1.1.1. Docker, Podman e socket Docker ausentes do Ubuntu isolado. Disponíveis glibc estática, readelf e GNU tar. Sem instalação ou publicação de imagem.

Implementado aion package oci hello-api --product server --arch amd64 --json. Compilação Cargo offline, CRT estático, símbolos removidos, SOURCE_DATE_EPOCH zero, verificação ELF, cinco testes do binário e camada scratch única com /server 0555 e UID/GID 65532. CLI, schema server-oci, [ADR-0016](../docs/adr/0016-server-sbom.md#e16-local-image), especificação, README e testes atualizados. Compatibilidade Docker via manifest.json adicional. CI Ubuntu configurada para carregar localmente com docker load, iniciar sem root com filesystem somente leitura, limites e capabilities removidas, consultar /healthz e encerrar via SIGTERM.

No WSL como aionci, hello-api padrão gerou target/e16/image.tar, report.json e sbom.cdx.json na cópia local ignorada pelo Git. O caminho no relatório é relativo ao projeto temporário original. A cópia dos metadados POSIX para Windows falhou após a escrita dos bytes. Revalidados hashes, schema, conteúdo e execução da cópia no WSL. /healthz em 127.0.0.1:8080 respondeu 200 e SIGTERM encerrou o processo. Arquivo de 2088960 bytes, SHA-256 82fc72040c7e47e747a542cf1750992124731892eedb57ea4526baecf91a9f50.

Passaram cargo fmt --all, Clippy, tests/ci.ps1 (44 Windows), tests/ci-wsl.py --m4 (46 do workspace e dois do adaptador Ubuntu), contratos, SBOM, regressões HTTP, worker, Linux e WASI. tests/oci.py confirmou hashes e tamanhos, camada sem toolchain, execução extraída e dois builds idênticos no mesmo host. git diff --check e diff de hello limpos. Docker local indisponível. M4 parcial, sem assinatura, análise de imagem, certificação ou Kubernetes. E17 segue com Linux ARM64. Registrar SHA e CI da E16, incluindo Docker, na próxima revisão conforme D12.

## Registro 25 · 2026-12-20 · Codex · E17

E16 publicada em 55183885a425d1ca31dae874227ad11ae99e94f5 com [CI e Docker aprovados](https://github.com/flavioguisantos/aion/actions/runs/50675257264). Conferidos memória 35, controle, regras, §9, §17 e §25. Consultados [executores GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) e [ferramentas Ubuntu ARM64](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Arm64-Readme.md). Buscas com curingas incompatíveis com PowerShell refeitas por arquivo e filtro.

[ADR-0027](../docs/adr/0027-linux-server-targets.md), CLI, schemas, exemplos, testes, documentação e planos atualizados. Os dois templates de servidor aceitam --target linux-arm64, mantendo linux-x86_64 como padrão. A biblioteca pricing declara ARM64, com fonte intacta e lock regenerado via aion lock examples/shared-cart. Build, testes e OCI conferem manifesto, host GNU, tripla Cargo explícita e máquina ELF64. Auditoria, SBOM e caminhos acompanham o destino. A CI verifica uname, HTTP, worker, OSV, CycloneDX, imagem Docker e evidências separadas por arquitetura.

Passaram cargo fmt, Clippy, testes de servidor da CLI, tests/ci.ps1 (45 Windows) e tests/ci-wsl.py --m4 (47 do workspace e dois do adaptador no Ubuntu x86_64 isolado), contratos, Linux/WASI, HTTP, worker e dois arquivos OCI idênticos. git diff --check e diff de hello limpos. ARM64 e Docker dependem da CI após o push. Registrar SHA e CI na próxima revisão conforme D12. M4 parcial, sem cross-build, certificação ou envio a registry. Próxima tarefa E18, índice OCI local para as duas arquiteturas.

## Registro 26 · 2026-12-20 · Codex · C26

Consulta de andamento. HEAD e origin/main em 5afd2375eba08ca14d16692fb632969e1c60f883, E17 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50682038342) no Windows e nos dois Linux, inclusive Docker em ambas as arquiteturas. Conferidos §9 e §29. Quatro de 12 marcos concluídos no escopo experimental, M4 parcial com Kubernetes pendente e sete posteriores. Sem estimativa de esforço ou prazo. Sem nova fase ou testes. E18 segue como próxima tarefa.

## Registro 27 · 2026-12-20 · Codex · P06

O usuário adotou [D13](MODELOS.md) sem aprovação por tarefa. A proposta anterior de aguardar confirmação foi descartada. Consultados [modelos](https://learn.chatgpt.com/docs/models), [créditos](https://learn.chatgpt.com/docs/pricing), [subagentes](https://learn.chatgpt.com/docs/agent-configuration/subagents) e catálogo da sessão. A leitura inicial da resposta de preços foi corrigida após erro de formato. Sem medição de economia ou qualidade no projeto.

Atualizados AGENTS.md, índice, §25, §29, controle e memória. Criada matriz para E18 e planejamento M4–M11. Preservado o registro 26 local da E17. Verificados links locais, cobertura dos marcos, seleção da E18 e git diff --check. Fase apenas documental, sem alteração do modelo principal, subagente iniciado ou execução da E18. Aplicar GPT-6.2 Sol com esforço médio ao receber a próxima tarefa E18. Registrar SHA e CI conforme D12.

## Registro 28 · 2026-12-20 · Codex · E18

Aberta E18 após conferir memória 38, controle, regras e D13. Delegação confirmada ao GPT-6.2 Sol com esforço médio, conforme a matriz. Interface acordada: `aion package oci-index --amd64 PATH --arm64 PATH --output DIRECTORY` para os arquivos OCI da E17. A revisão consultou [índice](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-index.md), [descritores](https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md) e [layout](https://github.com/opencontainers/image-spec/blob/v1.1.1/image-layout.md) OCI 1.1.1.

P06 confirmada em b783cde no origin/main com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50683538081). DNS do Git e acesso à distribuição WSL falharam na sandbox. A leitura remota e o Ubuntu x86_64 isolado funcionaram em execução autorizada.

A CLI monta o índice de forma determinística, confere o encadeamento dos descritores aos blobs e grava o layout em um diretório novo. Atualizados testes, workflow CI, README, especificação, ADR-0027 e planos §§9/19/25. O workflow combina os arquivos validados pelo Docker em cada host nativo e retém o layout por 14 dias. Sem envio a registry.

No Windows, o Python padrão 3.10.19 não incluiu tomllib. A suíte completa `tests/ci.ps1 -Python <Python 3.13>` passou com o Python 3.13.13 já instalado, incluindo formatação, build, Clippy, 45 testes Rust, contratos e teste do índice. Também passou a combinação do OCI amd64 da E16 com um fixture ARM64. A primeira rodada no WSL encontrou uma falha de Clippy corrigida antes da nova execução. O teste da combinação de dois arquivos nativos e Docker ARM64 depende da CI remota.

`tests/ci-wsl.py --m4` passou integralmente no Ubuntu isolado. Foram 47 testes Rust do workspace e dois do adaptador, contratos, dois builds OCI idênticos e regressões Linux, WASI, HTTP e worker. `git diff --cached --check` passou. O push de b83c6cc foi confirmado em origin/main. [CI da E18](https://github.com/flavioguisantos/aion/actions/runs/50702344882) em curso.

## Registro 29 · 2026-12-20 · Codex · Fechamento E18

[CI de b83c6cc](https://github.com/flavioguisantos/aion/actions/runs/50702344882) aprovada no Windows, Linux amd64, Linux arm64 e no job de composição. Os dois Linux passaram o teste em Docker. Baixados os dois arquivos OCI nativos e o layout da CI em `target/e18/50702344882/`. `tests/oci_index.py` passou com essas entradas no Windows. Os oito arquivos gerados coincidiram byte a byte com o artefato da CI. SHA-256 do índice: `7ebf1e483d15bd2a797f1f8adb4a1b80265d39585d9ca095c67e67406e895ae7`.

Durante a revisão, o GitHub indicou depreciação de Node 20 no download introduzido pela E18. Fixado [download-artifact v8.0.2](https://github.com/actions/download-artifact/releases/tag/v8.0.2) por SHA para usar Node 24. A ação de checkout existente segue fora do escopo. M4 parcial. Próxima tarefa E19, Kubernetes local.

## Registro 30 · 2026-12-20 · Codex · E19

Fechamento E18 confirmado em a31b394 no origin/main com [os quatro jobs aprovados](https://github.com/flavioguisantos/aion/actions/runs/50702837499). Conferidos memória 42, controle e §§0/9/15/25. Delegada a implementação E19 ao GPT-6.2 Sol, esforço alto, para integrar servidor, réplicas, sondas, limites e encerramento em cluster de teste isolado.

O catálogo da sessão não expôs ferramentas Context7. Consultadas as referências oficiais de [sondas](https://kubernetes.io/docs/concepts/workloads/pods/probes/), [ciclo dos Pods](https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle/), [recursos](https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/) e [tipo de cluster kind](https://kind.sigs.k8s.io/docs/user/quick-start/).

Escolhido `aion package kubernetes [DIR] --product server --arch amd64|arm64`, integrando manifests à saída do pacote OCI. A capacidade `pod_ipv4 = true` autoriza o modo explícito `--pod`, que lê o IPv4 do Pod pela Downward API. Sem esse modo, o servidor inicia em loopback. A distribuição WSL isolada não possui Docker, Podman, kind ou kubectl. O Windows expõe kubectl, sem kind ou Docker detectáveis. O teste de cluster fica em um executor descartável da CI, sem usar contextos preexistentes.

Implementados pacote, schemas, ADR-0017, workflow e testes. O relatório Kubernetes 1.0 registra o manifesto, o hash e o relatório OCI. A prova em kind testa Deployment com três réplicas, Service, sondas, limites aplicados em cgroup v2, logs e SIGTERM. Consultado o [suporte a NetworkPolicy do kind](https://github.com/kubernetes-sigs/kind/releases/tag/v0.24.0). O teste de Service parte do próprio nó kind. A política é validada pela API, sem teste de isolamento do tráfego.

No Ubuntu isolado, passaram a suíte CLI com a E19, Clippy, três testes do adaptador, HTTP e worker. O teste local do pacote e as regressões OCI continuam em curso. No Windows, a primeira execução escolheu Python antigo sem tomllib. A suíte usando Python 3.13 passou, mas o Cargo reaproveitou um binário de teste anterior. A confirmação em target limpo segue em curso.

`tests/ci-wsl.py --m4` concluiu com código 0: 48 testes Rust do workspace e três do adaptador, regressões Linux/WASI, HTTP, worker, dois OCI idênticos e pacote Kubernetes. O teste `kubernetes_packaging` passou no Windows em target limpo. Formatação dos dois workspaces, leitura AST dos testes Python e `git diff --cached --check` passaram. Push de 3b6a9b6 confirmado em origin/main. [CI E19](https://github.com/flavioguisantos/aion/actions/runs/50704263773) em andamento.

## Registro 31 · 2026-12-20 · Codex · Fechamento E19

[CI de 3b6a9b6](https://github.com/flavioguisantos/aion/actions/runs/50704263773) aprovada no Windows, Linux amd64, Linux arm64 e composição OCI. No amd64, kind 0.31.0 com Kubernetes 1.35.0 admitiu o manifesto sob Pod Security Restricted. Três endpoints ficaram prontos, o Service respondeu às sondas e cada cgroup v2 apresentou CPU de 100m e memória de 64 MiB. O scale-to-zero enviou SIGTERM e os três servidores encerraram com código zero.

[Evidências da CI](https://github.com/flavioguisantos/aion/actions/runs/50704263773/artifacts/17397597520) baixadas em `target/e19/50704263773/`. Conferidos o SHA-256 do manifesto, os três endpoints, limites e sequências `listening`, `draining`, `stopped`. O cluster ARM64, a verificação do tráfego da NetworkPolicy e as métricas de aplicação seguem pendentes. M4 parcial. Próxima E20, métricas do servidor no kind, conforme §29.1.

## Registro 32 · 2026-12-20 · Codex · E20

Conferidos memória 47, controle, regras, ADR-0017 e critérios de M4. O fechamento documental da E19, 23a61e6, está em origin/main. Uma busca com chaves incompatíveis com PowerShell foi refeita com os caminhos explícitos. Delegada E20 ao GPT-6.2 Sol com esforço alto para integrar métricas de aplicação, configuração e teste por réplica em kind. Context7 segue indisponível no catálogo. Consultados [formato de exposição](https://prometheus.io/docs/instrumenting/exposition_formats/), [tipos](https://prometheus.io/docs/concepts/metric_types/) e [cardinalidade](https://prometheus.io/docs/practices/naming/) nas referências oficiais do Prometheus.

[CI de fechamento da E19](https://github.com/flavioguisantos/aion/actions/runs/50704832171) aprovada. Na E20, `metrics_listen` é uma capacidade opcional, coberta pelo lock e restrita a uma porta local distinta. O listener de métricas usa Prometheus texto 0.0.4. Conta respostas por classe HTTP, ignora as rotas de sondas e acompanha conexões do listener de aplicação. Nenhuma porta adicionada ao Service ou à NetworkPolicy. O teste kind coleta pelo loopback do namespace do Pod e verifica duas cotações e uma resposta 404 por réplica. A primeira sondagem WSL falhou na sandbox com E_ACCESSDENIED. O acesso ao WSL isolado funcionou pela execução autorizada.

Revisados runtime HTTP, CLI, schemas, testes, workflow, README, especificação, ADR-0017 e §§9/25. Rustfmt, Clippy, 49 testes do workspace, três do adaptador, contratos e o teste de métricas HTTP passaram no WSL isolado. O teste de cluster depende da CI. O Windows e as regressões finais de empacotamento ainda serão confirmados.

`tests/ci-wsl.py --m4` concluiu com código 0, incluindo Linux/WASI, HTTP, worker, OCI estático reproduzível e pacote Kubernetes local. No Windows, a suíte geral passou com Python 3.13, mas o Cargo recuperou binário de teste anterior. A confirmação em target limpo de `metrics_listener_is_loopback_only_and_lock_covered` passou. `git diff --cached --check` passou. 157beb1 confirmado em origin/main. [CI E20](https://github.com/flavioguisantos/aion/actions/runs/50705724063) em andamento.

A [primeira CI](https://github.com/flavioguisantos/aion/actions/runs/50705724063) passou nos jobs Windows e ARM64. No amd64, chegou ao scale-to-zero após as asserções de métricas por Pod. A leitura dos logs após a saída do contêiner falhou com JSONDecodeError. Ajuste delegado ao mesmo executor para aguardar logs completos com prazo e manter a asserção da sequência de eventos. O teste de composição OCI foi pulado por depender do job amd64.

baf6a28 inicia `kubectl logs --follow` antes do scale-to-zero. Ao final, exige saída Completed de código 0 e os três eventos estruturados. Se necessário, repete a leitura do snapshot dentro de um prazo e inclui diagnóstico bruto na falha. Teste isolado WSL passou com stream completo, leituras transitórias inválidas e diagnóstico de timeout. Push conferido em origin/main. [Nova CI](https://github.com/flavioguisantos/aion/actions/runs/50706344270) em execução.

## Registro 33 · 2026-12-20 · Codex · Fechamento E20

[CI de baf6a28](https://github.com/flavioguisantos/aion/actions/runs/50706344270) aprovada em Windows, Linux amd64, Linux arm64 e no índice OCI. O teste kind amd64 verificou três réplicas, Service, limites, dois incrementos 2xx e um incremento 4xx por réplica, porta de métricas recusada no IPv4 do Pod e encerramento limpo. [Evidência](https://github.com/flavioguisantos/aion/actions/runs/50706344270/artifacts/17398691401) baixada em `target/e20/50706344270/`. A primeira releitura no Windows tentou importar o módulo de testes Linux e falhou por ausência de fcntl. Rechecagem independente do SHA-256, amostras brutas, deltas, recusa e sequência dos logs passou no Windows.

Fechado o [aceite experimental do M4](plano/29_ROADMAP.md#aceite-experimental-de-m4-em-2026-12-20). O listener de métricas requer coleta no namespace de rede do Pod. Infraestrutura de coleta, Kubernetes ARM64, verificação do isolamento por NetworkPolicy e demais itens registrados no ADR seguem em aberto. Próxima E21, base MCP stdio de leitura no M5.

## Registro 34 · 2026-12-20 · Codex · E21

Conferidos memória 54, controle, §§0/7/27/29, ADR-0006 e c0ccb7d no origin/main. Delegada a E21 ao GPT-6.3 Astra, esforço alto, para implementar MCP stdio de leitura e verificar os limites do adaptador sem ampliar permissões. O catálogo da sessão não expôs Context7. Consultadas a [versão oficial atual do protocolo](https://modelcontextprotocol.io/docs/2026-07-28/learn/versioning), o [transporte stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports) e o [ciclo da revisão 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle). O endereço presumido de compatibilidade não respondeu e foi substituído pelos links da documentação de versão.

Escolhido `aion mcp serve --transport stdio` com `language.spec`, `target.list` e `target.inspect`. As ferramentas consomem dados embutidos no executável. O recorte dispensa acesso a arquivos do workspace, execução de processos e transporte de rede. Fixadas duas revisões: 2026-07-28, com descoberta e metadados por chamada, e 2025-11-25, com handshake. Consultadas as referências de [compatibilidade](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning), [descoberta](https://modelcontextprotocol.io/specification/2026-07-28/server/discover) e [ferramentas](https://modelcontextprotocol.io/specification/2026-07-28/server/tools).

[CI do fechamento M4](https://github.com/flavioguisantos/aion/actions/runs/50706926107) aprovada. Implementados adaptador, catálogo de alvos a partir dos identificadores usados na CLI, frames de até 64 KiB e limite de 60 chamadas de ferramentas por segundo por processo. O teste subprocesso confere ambas as revisões e usa o schema de target. Primeira execução WSL passou formatação, lint e 50 testes Rust. O teste de recusa de HTTP encontrou o código genérico do stub anterior. Corrigido para erro de uso, com revalidação em curso. O primeiro acesso WSL recebeu E_ACCESSDENIED na sandbox. A execução autorizada no Ubuntu isolado funcionou.

Revisados README, especificação, ADR-0006, §§7/27, CLI, adaptador e testes. Sem novas dependências. A revalidação local e na CI cobre metadados obrigatórios, falhas de ferramenta, frames inválidos e recuperação, limite exato e encerramento por EOF.

`tests/ci-wsl.py --m4` passou no Ubuntu isolado, incluindo 50 testes Rust do workspace, três do adaptador, contratos MCP, regressões Linux/WASI, HTTP, worker, métricas, dois OCI idênticos e pacote Kubernetes local. No Windows, build limpo, `cargo test --workspace --locked`, `tests/mcp.py` e validação dos três descritores pelo schema passaram. No teste interativo, as duas revisões responderam por pipes abertos, sem saída de diagnóstico, e encerraram após EOF. `git diff --cached --check` passou. Push de 0f5918d confirmado em origin/main. [CI E21](https://github.com/flavioguisantos/aion/actions/runs/50707822352) em execução. Sem teste com um SDK MCP externo.

## Registro 35 · 2026-12-20 · Codex · Fechamento E21

[CI de 0f5918d](https://github.com/flavioguisantos/aion/actions/runs/50707822352) aprovada no Windows, Linux amd64, Linux arm64 e no índice OCI. Confirmados os contratos MCP e os três descritores nas plataformas hospedadas. A regressão kind passou com três réplicas, métricas por Pod, limites e SIGTERM. M5 parcial. A E21 não inclui inspeção de projetos, execução, ferramentas de escrita, serviços remotos, cancelamento ativo ou orquestração. Próxima E22, inspeção de projeto com escopo explícito e somente leitura.

## Registro 36 · 2026-12-21 · Codex · E22

Conferidos memória 60, controle, regras de engenharia, D13, §§7/27/29 e ADR-0006. A [CI do fechamento E21](https://github.com/flavioguisantos/aion/actions/runs/50708405747) passou e `git ls-remote` confirmou 7d934d9 em origin/main. Delegada a implementação da E22 ao GPT-6.3 Astra, esforço muito alto (`xhigh`), para limitar a leitura ao workspace autorizado e validar o isolamento. A consulta remota via Git exigiu execução autorizada por falha de resolução de DNS na sandbox. A autenticação do `gh` local retornou inválida. O conector GitHub confirmou a CI. A sondagem inicial do WSL na sandbox retornou E_ACCESSDENIED.

Definido o recorte de inspeção com raiz explícita no lançamento e retrato imutável do manifesto por sessão. A árvore fica representada pelo layout declarado. Confirmado acesso autorizado ao WSL `AION-Ubuntu-24.04`. Context7 não consta no catálogo de ferramentas. O executor verificará as primitivas de sistema na documentação oficial.

A validação do manifesto foi extraída da resolução de pacotes para permitir a inspeção sem acesso às fontes ou às dependências. Linux usa as constantes de abertura de `libc`, já travado. Windows usa `winapi-util` 0.1.11 (Unlicense ou MIT) e `windows-sys` para consultar o arquivo aberto. A tentativa de download na sandbox falhou em DNS. O executor confirmou a integridade do pacote baixado com autorização e preparou o cache do usuário `aionci` no Ubuntu isolado. Consultadas as referências de [abertura Linux](https://man7.org/linux/man-pages/man2/open.2.html), [abertura Windows](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) e [metadados do arquivo aberto](https://docs.rs/winapi-util/0.1.11/winapi_util/file/fn.information.html).

Confirmada a execução com o modelo e esforço solicitados. Revisados a CLI, o catálogo MCP, o leitor por plataforma, o reaproveitamento do validador, o lock, `tests/mcp.py`, README, especificação, ADR-0006 e §§7/27. `project.inspect` aceita argumentos vazios e responde nas duas revisões da E21. O resumo contém identidade, perfil, entrada, alvos e nomes de dependências diretas. O limite do manifesto é 64 KiB. O teste verifica o conteúdo em CLI, biblioteca e servidor, a recusa de links e a estabilidade após remover o manifesto. No Windows, a sandbox negou a criação do hard link do teste. A execução autorizada de `tests/ci.ps1` com Python 3.13 passou formatador, Clippy, 48 testes Rust e contratos. `tests/ci-wsl.py` passou 50 testes Rust e contratos no Ubuntu isolado. O teste manual do exemplo do README passou.

O schema de saída anunciado foi validado com respostas reais dos três tipos de projeto. `tests/ci-wsl.py --m4` passou 50 testes Rust do workspace, três do adaptador HTTP e as regressões de Linux/WASI, worker, métricas, OCI reproduzível e empacotamento Kubernetes. `git diff --cached --check` passou. Push de aae1972 confirmado em origin/main por `git ls-remote`. [CI da E22](https://github.com/flavioguisantos/aion/actions/runs/50803126493) em execução.

## Registro 37 · 2026-12-21 · Codex · Fechamento E22

[CI de aae1972](https://github.com/flavioguisantos/aion/actions/runs/50803126493) aprovada nos jobs Windows, Linux amd64, Linux arm64 e índice OCI, incluindo a regressão kind no amd64. A captura é feita uma vez, requer armazenamento local confiável e um diretório estável no início. A árvore física e a validação com SDK MCP externo permanecem em aberto. M5 parcial. Próxima ação do projeto é delimitar o próximo recorte com base nos contratos e critérios do M5 em §§27/29.

## Registro 38 · 2026-12-21 · Codex · E23

Conferidos memória 66, controle, D13, §§0/8/27/29 e ADR-0006. E23 aberta no controle e delegada ao GPT-6.3 Astra, esforço alto (`high`), para definir e validar o contrato do grafo. Escolhido o recorte de planejamento local. Sinais explícitos determinam os especialistas, e a CLI emite uma proposta sem acesso ao workspace nem execução de agentes. O contrato está na ADR-0034. O WSL exigiu execução autorizada após E_ACCESSDENIED na sandbox. A consulta inicial de CI do fechamento E22 foi corrigida para usar a chave `repo_full_name` do conector. A busca do Python via uv falhou por escrita negada no cache e identificou o executável instalado de Python 3.13 para chamada direta.

Confirmada a execução do subagente com o modelo e esforço escolhidos. Revisados o grafo, o comando, o JSON e os três testes de integração, incluindo as 16 combinações dos quatro sinais, ordem inversa das flags, dependências, relatório de erro e Unicode inválido. O Cargo do executor usou cópias no cache incremental quando hard links ficaram indisponíveis. A [CI do fechamento E22](https://github.com/flavioguisantos/aion/actions/runs/50804044521) passou e `git ls-remote` confirmou c149a8a no remoto após a primeira tentativa sem DNS na sandbox.

`tests/ci.ps1` com Python 3.13 passou 51 testes Rust e o conjunto de contratos no Windows. A primeira execução de `tests/ci-wsl.py` passou 53 testes Rust, mas a fixture que usava o instante atual recebeu E-AUDIT-002 na verificação OSV. Atribuída uma hora de margem à fixture válida, preservando os casos de índice futuro e vencido e a validação do auditor. A suíte Windows passou novamente e o Ubuntu isolado repete a validação.

A segunda execução de `tests/ci-wsl.py` passou os 53 testes Rust, o contrato OSV e as regressões MCP e de schemas. O exemplo com quatro sinais confirmou os nove papéis selecionados no executável Windows. O recorte entrega o plano, mantendo execução, estado persistente, aprovações e limites para fases posteriores. ARM64, Docker e kind ficam para a CI.

`git diff --cached --check` passou. Push de de176d1 para origin/main confirmado por `git ls-remote`. A consulta da execução pelo SHA abreviado não encontrou resultados. O SHA completo confirmou a [CI da E23](https://github.com/flavioguisantos/aion/actions/runs/50805481150) em andamento.

## Registro 39 · 2026-12-21 · Codex · Fechamento E23

[CI de de176d1](https://github.com/flavioguisantos/aion/actions/runs/50805481150) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. A seleção depende do escopo informado na CLI. O comando entrega JSON e nenhum agente é executado. M5 parcial. Próxima ação, delimitar o contrato local de estado e transições do fluxo conforme §27.2.

## Registro 40 · 2026-12-21 · Codex · E24

Conferidos memória 71, controle, §§0/15/27, D13 e ADR-0034. `git ls-remote` confirmou cc2b8df em origin/main. E24 aberta no controle e delegada ao GPT-6.3 Astra com esforço alto (`high`) para implementar estado local e validar a ordem do grafo, concorrência e interrupções. O recorte registra transições explícitas do operador e ocupa somente o armazenamento local indicado na CLI. A execução de agentes permanece para uma fase posterior.

A [CI do fechamento E23](https://github.com/flavioguisantos/aion/actions/runs/50806353442) passou. A ADR-0035 delimita os comandos `init`, `status` e `transition`, com revisão esperada, histórico limitado e transições manuais. Revisada a proposta de gravação para usar um lock do sistema operacional que é liberado no encerramento do processo. O arquivo temporário pode ser recuperado pelo próximo escritor sob o lock. As páginas com versão fixa do Rust não abriram na consulta externa. As referências oficiais correntes confirmaram a disponibilidade desde 1.89 e as condições de substituição no mesmo filesystem. [File::try_lock](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) · [fs::rename](https://doc.rust-lang.org/std/fs/fn.rename.html)

Confirmada a execução de GPT-6.3 Astra com esforço alto. Revisados despacho, reutilização do plano, armazenamento, replay canônico, transições e testes CLI. Os testes focados do subagente passaram dez casos de workflow no Windows e onze no Ubuntu, após repetir o acesso WSL com autorização por E_ACCESSDENIED. O Cargo usou cópias no cache incremental Windows quando hard links ficaram indisponíveis.

`tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, respectivamente 58 e 61 testes Rust, e os contratos existentes. O exemplo do README passou no executável Windows. Os testes cobrem grafo completo, transições inválidas, revisão obsoleta, escrita concorrente, recuperação de temporário parcial, limite de histórico e recusa de estado malformado. A recuperação foi simulada. Queda de energia e encerramento forçado real não foram testados. ARM64, Docker e kind ficam para a CI.

`git diff --cached --check` passou. Push de 3bbbe87 para origin/main confirmado por `git ls-remote`. A [CI da E24](https://github.com/flavioguisantos/aion/actions/runs/50807908972) está em andamento.

## Registro 41 · 2026-12-21 · Codex · Fechamento E24

[CI de 3bbbe87](https://github.com/flavioguisantos/aion/actions/runs/50807908972) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. A CLI valida o histórico e a ordem das transições manuais. As declarações de atendimento aos gates são registradas pelo operador. M5 parcial. Próxima ação, delimitar o registro local de evidências dos gates conforme §27.2.

## Registro 42 · 2026-12-21 · Codex · E25

Conferidos memória 76, controle, §§0/15/27, D13 e ADR-0035. `git ls-remote` confirmou 3231906 em origin/main. E25 aberta no controle e delegada ao GPT-6.3 Astra com esforço alto (`high`) para exigir referências de evidência nas novas aprovações de papéis, validar o replay e manter os históricos da E24. O operador informa identificadores locais e a CLI grava a associação com os gates.

A ADR-0036 define a versão 1.1, um identificador por gate e a revisão de início da exigência. O comando `status` mantém o estado 1.0 até a primeira gravação bem-sucedida. Preparado um fluxo 1.0 com aprovação usando o binário real da E24 para validar a migração separadamente dos testes automatizados.

A [CI do fechamento E24](https://github.com/flavioguisantos/aion/actions/runs/50808837055) passou. Confirmada a execução de GPT-6.3 Astra com esforço alto. Revisados o parser de argumentos, o replay, a regra de versão, as regressões CLI e os exemplos. Quatorze testes focados passaram no Windows, incluindo quatro novos. `tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, 62 e 65 testes Rust respectivamente, e contratos existentes.

O binário E25 retornou os mesmos bytes do estado gerado pela E24 em `status`, recusou o comando sem evidência e manteve os eventos antigos ao gravar a primeira transição 1.1. Passaram a próxima aprovação com referência, a releitura e o exemplo do README. O programa verifica formato e cobertura, e a revisão do conteúdo cabe ao operador. ARM64, Docker e kind ficam para a CI.

`git diff --cached --check` passou. Push de 078febd para origin/main confirmado por `git ls-remote`. A [CI da E25](https://github.com/flavioguisantos/aion/actions/runs/50810013865) está em andamento.

## Registro 43 · 2026-12-21 · Codex · Fechamento E25

[CI de 078febd](https://github.com/flavioguisantos/aion/actions/runs/50810013865) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. Cada nova aprovação registra referências por gate. O operador segue responsável pela revisão do conteúdo. M5 parcial. Próxima ação, delimitar a reabertura manual de papéis após falha com limite de tentativas e histórico conforme §27.2.

## Registro 44 · 2026-12-21 · Codex · E26

Conferidos memória 81, controle, §§0/15/27, D13 e ADRs 0035–0036. Aberta a E26 e delegada ao GPT-6.3 Astra com esforço alto (`high`) para definir a reabertura manual, limitar tentativas por papel e validar o replay de estados existentes. O recorte usa o comando local e a revisão esperada do operador.

Definido `workflow retry` para reabrir um papel `failed` com até três tentativas totais por papel. Retomar de `blocked` continua a tentativa atual. O estado 1.2 reconstrói os contadores pelo histórico. Preparados estados reais 1.0 e 1.1 para validar a leitura e a migração. A sandbox retornou falha de DNS no Git e E_ACCESSDENIED no WSL. As chamadas autorizadas confirmaram 15539ea em origin/main e o acesso ao usuário isolado `aionci`. A consulta por SHA completo ao conector não retornou a execução de fechamento da E25.

A API pública confirmou a [CI do fechamento da E25](https://github.com/flavioguisantos/aion/actions/runs/50810862199). Confirmada a execução do GPT-6.3 Astra com esforço alto. Revisados `main.rs`, `workflow/state.rs`, os testes CLI, o README, as ADRs 0035–0037 e §27.2. Passaram 17 testes focados e o exemplo do README com duas tentativas do arquiteto.

O executável E26 preservou os bytes em `status` para os estados reais 1.0 e 1.1. A primeira escrita atualizou cada estado para 1.2, preservou o histórico e contabilizou corretamente as tentativas anteriores. Foram validados a recusa da quarta tentativa, a continuidade após `blocked`, os gates, as revisões e o replay de histórias inconsistentes.

`tests/ci-wsl.py` no Ubuntu isolado e `tests/ci.ps1` com Python 3.13 no Windows passaram formatação, Clippy, contratos e respectivamente 69 e 66 testes Rust. As tentativas Windows precisaram do Rust local e do cache Cargo offline após falhas de PATH e DNS. O teste MCP precisou de execução autorizada porque a sandbox negou a criação de hard link. O cache incremental usou cópias. ARM64, Docker e kind ficam para a CI remota.

`git diff --cached --check` passou. Push de d5589f9 para origin/main confirmado por `git ls-remote`. A [CI da E26](https://github.com/flavioguisantos/aion/actions/runs/50860802895) está em andamento.

## Registro 45 · 2026-12-21 · Codex · Fechamento E26

[CI de d5589f9](https://github.com/flavioguisantos/aion/actions/runs/50860802895) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. No teste concorrente local, doze comandos `retry` disputaram a mesma revisão. Um foi gravado e consumiu uma tentativa, e os outros onze foram recusados. O histórico local permite validar a consistência das transições e dos contadores. M5 parcial. Próxima ação, delimitar pausa e retomada do fluxo inteiro conforme §27.2.

## Registro 46 · 2026-12-21 · Codex · E27

Conferidos memória 86, controle, §§0/15/27 e D13. E27 aberta e delegada ao GPT-6.3 Astra com esforço alto (`high`) para implementar pausa e retomada manual do fluxo e validar a migração, o replay e a concorrência. O escopo cobre o estado persistente local e o bloqueio de mudanças de papéis durante a pausa.

Definidos `workflow pause` e `workflow resume`, eventos de controle na mesma sequência de revisão dos eventos dos papéis e estado 1.3. Uma pausa só pode ser gravada se restar espaço para a retomada no histórico. Estados reais 1.0, 1.1 e 1.2 preparados para validar a migração. `git ls-remote` confirmou d374df3 em origin/main.

Confirmada a [CI de fechamento da E26](https://github.com/flavioguisantos/aion/actions/runs/50861663666) e a execução do GPT-6.3 Astra com esforço alto. Revisados a CLI, o replay, os testes e os contratos no README, nas ADRs 0035–0038 e em §27.2. `tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, contratos e respectivamente 70 e 73 testes Rust. A suíte Windows rodou com autorização para o hard link do teste MCP. O cache incremental usou cópias.

Os estados reais 1.0, 1.1 e 1.2 preservaram os bytes em `status` e migraram para 1.3 na primeira pausa. Conferidos revisão, histórico, exigência de evidências, papéis e contadores após a retomada. Em doze disputas locais entre `pause` e o início de um papel na mesma revisão, apenas um comando gravou em cada disputa. Os testes cobrem mudanças recusadas durante a pausa, controles inválidos no replay e a reserva do último evento para `resume`. ARM64, Docker e kind ficam para a CI remota.

Passaram os 21 testes focados de workflow e os 13 comandos do README no Windows. `git diff --cached --check` passou. Push de dea3fb1 para origin/main confirmado por `git ls-remote`. A [CI da E27](https://github.com/flavioguisantos/aion/actions/runs/50862602476) está em andamento.

## Registro 47 · 2026-12-21 · Codex · Fechamento E27

[CI de dea3fb1](https://github.com/flavioguisantos/aion/actions/runs/50862602476) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. A pausa bloqueia alterações de papéis no registro local até a retomada. Processos e agentes seguem sob controle do operador. M5 parcial. Próxima ação, delimitar o cancelamento manual do fluxo inteiro conforme §27.2.

## Registro 48 · 2026-12-21 · Codex · E28

Conferidos memória 91, controle, §§0/15/27, ADR-0038 e D13. E28 aberta e delegada ao GPT-6.3 Astra com esforço alto (`high`) para implementar o cancelamento manual do fluxo inteiro e validar a migração, a concorrência e o estado terminal no replay. O escopo cobre o registro local e preserva o histórico e os papéis.

Definido `workflow cancel` para fluxos ativos ou pausados. O estado 1.4 registra o cancelamento como evento terminal na mesma sequência de revisões. Preparados estados reais 1.0 a 1.3, inclusive um fluxo pausado com evidências e retomada anterior. `git ls-remote` confirmou c54d768 em origin/main e a API pública confirmou a [CI de fechamento da E27](https://github.com/flavioguisantos/aion/actions/runs/50863442976).

Confirmada a execução do GPT-6.3 Astra com esforço alto. Revisados o despacho da CLI, o replay, os testes, o README, as ADRs 0035–0039 e §27.2. Passaram 24 testes focados de workflow. `tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, contratos e respectivamente 73 e 76 testes Rust. A suíte Windows rodou com autorização para o hard link do teste MCP e o cache incremental usou cópias.

Estados reais 1.0 a 1.3 mantiveram os bytes em `status` e migraram para 1.4 no cancelamento, com preservação do histórico, dos papéis e das evidências. Em doze disputas entre `cancel` e o início de um papel na mesma revisão, apenas um comando gravou em cada disputa. Os testes verificam a recusa de eventos posteriores, a última vaga do histórico e o diagnóstico terminal. ARM64, Docker e kind ficam para a CI remota.

Os 13 comandos do README passaram até o estado `canceled` na revisão 9. O executor corrigiu uma chamada de `Set-Content` recusada pelo PowerShell e repetiu com `-LiteralPath` e `-Value`. As ligações dos ADRs passaram.

`git diff --cached --check` passou. Push de 2a0b516 para origin/main confirmado por `git ls-remote`. A [CI da E28](https://github.com/flavioguisantos/aion/actions/runs/50865638874) está em andamento.

## Registro 49 · 2026-12-21 · Codex · Fechamento E28

[CI de 2a0b516](https://github.com/flavioguisantos/aion/actions/runs/50865638874) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. O cancelamento encerra as gravações do fluxo local e conserva o histórico para leitura. Processos e agentes seguem sob controle do operador. M5 parcial. Próxima ação, delimitar o registro local de referências às entregas e aos artefatos de cada papel conforme §27.2.

## Registro 50 · 2026-12-21 · Codex · E29

Conferidos memória 96, controle, §§0/15/27, ADR-0036 e D13. E29 aberta e delegada ao GPT-6.3 Astra com esforço alto (`high`) para registrar referências de artefatos associadas às entregas planejadas, validar o replay e preservar a compatibilidade com os formatos anteriores. O escopo cobre o registro local na aprovação de um papel.

Definido `--artifact` como referência opcional por índice de entrega na transição para `passed`, mantendo as evidências obrigatórias dos gates. O estado 1.5 registra os identificadores no evento de aprovação. Preparados estados reais 1.0 a 1.4, incluindo um cancelado. `git ls-remote` confirmou f447937 em origin/main e a API pública confirmou a [CI de fechamento da E28](https://github.com/flavioguisantos/aion/actions/runs/50866685979).

Confirmada a execução do GPT-6.3 Astra com esforço alto. Revisados o despacho e o replay da CLI, os testes de associação, a cobertura de gates e o plano §27.2. Passaram 28 testes focados de workflow. `tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, contratos e respectivamente 77 e 80 testes Rust. A suíte Windows rodou com autorização para o hard link do teste MCP. O cache incremental usou cópias.

Estados reais 1.0 a 1.4 mantiveram os bytes em `status` e os históricos anteriores na migração para 1.5. A aprovação gravou a associação entre a entrega e o artefato mantendo as evidências dos gates. O estado 1.4 cancelado permaneceu legível e recusou a escrita. Em doze aprovações concorrentes na mesma revisão, apenas uma gravou e suas referências de artefato e evidência foram mantidas juntas. ARM64, Docker e kind ficam para a CI remota.

Revisados o README e as ADRs 0035–0040. Os 13 comandos do README passaram no Windows com a referência preservada no cancelamento da revisão 9. O executor confirmou 49 ligações na documentação e repetiu os testes focados com o cache incremental desativado após os avisos de cópia.

`git diff --cached --check` passou. Push de c18a39f para origin/main confirmado por `git ls-remote`. A [CI da E29](https://github.com/flavioguisantos/aion/actions/runs/50870106823) está em andamento.

## Registro 51 · 2026-12-21 · Codex · Fechamento E29

[CI de c18a39f](https://github.com/flavioguisantos/aion/actions/runs/50870106823) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. O histórico associa identificadores opcionais às entregas planejadas, junto às evidências de gates. O operador mantém e revisa o conteúdo dos artefatos. M5 parcial. Próxima ação, delimitar um relatório local de auditoria do fluxo para consultar resultados, evidências e entregas por papel conforme §27.2.

## Registro 52 · 2026-12-21 · Codex · E30

Conferidos memória 101, controle, §§0/15/27 e D13. E30 aberta e delegada ao GPT-6.3 Astra com esforço alto (`high`) para implementar o relatório local de auditoria e validar a projeção de resultados, evidências e entregas por papel a partir do histórico existente.

Definido `workflow report` como consulta JSON independente, derivada do replay do estado sem gravação ou migração. Preparados estados reais 1.0 a 1.5, incluindo um cancelado com evidências, artefato, tentativa adicional e pausa. `git ls-remote` confirmou 28b9815 em origin/main e a API pública confirmou a [CI de fechamento da E29](https://github.com/flavioguisantos/aion/actions/runs/50870978649).

Confirmada a execução do GPT-6.3 Astra com esforço alto. Revisados a projeção, o despacho da CLI, a compatibilidade da leitura e os diagnósticos. Passaram quatro testes focados de relatório. `tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, contratos e respectivamente 81 e 84 testes Rust. A suíte Windows rodou com autorização para o hard link do teste MCP. O cache incremental usou cópias.

Os estados reais 1.0 a 1.5 produziram relatórios determinísticos dos nove papéis. Foram conferidos revisão, estado, tentativas, aprovações, evidências, entregas e artefatos. A consulta preservou os arquivos e seus horários de modificação, inclusive sem arquivo de lock. Doze consultas concorrentes com uma pausa refletiram revisões completas. ARM64, Docker e kind ficam para a CI remota.

Revisados README, ADRs 0040–0041 e índice. Passaram os 14 comandos do exemplo no executável Windows. O JSON do analista correspondeu ao exemplo da ADR, e o relatório final mostrou o cancelamento na revisão 9 com duas tentativas do arquiteto.

`git diff --cached --check` passou. Push de aa6ac03 para origin/main confirmado por `git ls-remote`. A [CI da E30](https://github.com/flavioguisantos/aion/actions/runs/50872293715) entrou na fila.

## Registro 53 · 2026-12-21 · Codex · Fechamento E30

[CI de aa6ac03](https://github.com/flavioguisantos/aion/actions/runs/50872293715) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. O relatório consulta os resultados dos nove papéis e suas referências no estado validado. A verificação do conteúdo referenciado cabe ao operador. M5 parcial. Próxima ação, delimitar a consulta do relatório por MCP somente leitura, com um fluxo explicitamente autorizado no lançamento.

## Registro 54 · 2026-12-21 · Codex · E31

Conferidos memória 106, controle, §§0/15/27, ADRs 0006 e 0041 e D13. E31 aberta e delegada ao GPT-6.3 Astra com esforço muito alto (`xhigh`) para reutilizar e validar o limite de leitura local. A skill Context7 MCP foi consultada, mas as ferramentas Context7 não estavam disponíveis. As especificações [MCP 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) e [MCP 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) confirmaram o esquema de entrada vazio e a saída estruturada com representação textual para compatibilidade.

Delimitado `--workflow` para um diretório absoluto autorizado e captura limitada ao `workflow.json` na inicialização. Preparada a comparação do relatório entre MCP e CLI com os seis formatos reais já previstos na E30. Conferidas as referências de [abertura no Linux](https://man7.org/linux/man-pages/man2/open.2.html) e [abertura no Windows](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew). `git ls-remote` confirmou 58ec95b em origin/main e a API pública confirmou a [CI de fechamento da E30](https://github.com/flavioguisantos/aion/actions/runs/50873214486).

Confirmada a execução do GPT-6.3 Astra com esforço muito alto. Revisados o leitor compartilhado, a validação dos bytes originais pelo replay, o catálogo, o esquema de relatório, o despacho da CLI e os contratos MCP. A ferramenta é anunciada apenas com autorização de inicialização e usa o relatório E30 em memória. Passaram os cinco testes Rust focados e os contratos positivos e negativos do esquema. A primeira execução do teste MCP na sandbox retornou WinError 5 ao criar um hard link. A repetição autorizada passou e o cache incremental usou cópias.

`tests/ci.ps1` com Python 3.13 e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, contratos e respectivamente 82 e 85 testes Rust. As duas revisões MCP produziram o mesmo JSON que a CLI em estados reais 1.0 a 1.5, sem alterar os arquivos. Todos esses relatórios passaram na validação do esquema anunciado. Testados o funcionamento combinado com `--workspace`, a ausência de opção e a remoção após a captura. ARM64, Docker e kind ficam para a CI remota. Cliente SDK externo e volume de rede não foram testados.

Revisados README, especificação embutida, ADRs 0006/0041 e §§7/27. O exemplo MCP do README devolveu o mesmo relatório cancelado da CLI na revisão 9. A formatação e a verificação do diff passaram após o ajuste final da documentação e do comentário do leitor.

`git diff --cached --check` passou. Push de 8cb4598 para origin/main confirmado por `git ls-remote`. A [CI da E31](https://github.com/flavioguisantos/aion/actions/runs/50877728876) está em andamento.

## Registro 55 · 2026-12-21 · Codex · Fechamento E31

[CI de 8cb4598](https://github.com/flavioguisantos/aion/actions/runs/50877728876) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. `workflow.report` devolve a projeção autorizada na inicialização e mantém a mesma revisão até reiniciar o servidor. M5 parcial. Próxima ação, delimitar a verificação de interoperabilidade por stdio com um cliente de SDK MCP oficial.

## Registro 56 · 2026-12-21 · Codex · E32

Conferidos memória 111, controle, D11–D13 e a ADR-0006. `git ls-remote` confirmou cfd740b em origin/main. E32 aberta e delegada ao GPT-6.2 Sol com esforço alto (`high`) para comprovar a interoperabilidade com o cliente oficial por stdio no Ubuntu isolado. O Context7 segue indisponível. Consultados o [SDK Python oficial](https://py.sdk.modelcontextprotocol.io/client/), os [transportes](https://py.sdk.modelcontextprotocol.io/client/transports/) e a [distribuição oficial](https://pypi.org/project/mcp/).

Confirmada a [CI de fechamento da E31](https://github.com/flavioguisantos/aion/actions/runs/50878563010). Selecionado `mcp==2.4.0`, com modos automático e legado, para testar as duas revisões. O Python 3.12.3 do usuário isolado `aionci` tem `venv`, mas não `pip` nem `ensurepip`. A resolução Windows para Linux considerou uma dependência Windows e falhou. O wheel de bootstrap do pip passou na comparação SHA-256 com PyPI após falhas transitórias de rede. O bootstrap isolado resolveu e instalou os 28 wheels em `/tmp` e `pip check` passou. Como os temporários desapareceram entre chamadas, preparada execução única com cache dos wheels em `target/` e ambiente descartável no Ubuntu.

O cliente oficial negociou 2026-07-28 e recusou `tools/list` por falta de `ttlMs` e `cacheScope`. Consultadas a [descoberta](https://modelcontextprotocol.io/specification/2026-07-28/server/discover) e a [política de cache do SDK](https://py.sdk.modelcontextprotocol.io/client/caching/). Definida correção com validade zero e escopo privado na descoberta e na listagem modernas. Uma tentativa de baixar diretamente em `target/` falhou no `chmod` feito pelo pip em DrvFS. O download passou a usar o filesystem Linux antes da cópia dos wheels.

Confirmada a execução do GPT-6.2 Sol com esforço alto. Revisados o ajuste em `mcp.rs`, a regressão em `tests/mcp.py`, a prova `tests/mcp_sdk.py`, os 28 pins em `tests/mcp-sdk-requirements.txt`, o README, a ADR-0006 e §27. A prova pré-correção foi reproduzida pela sessão principal. Duas instalações novas usando os hashes, sem índice, passaram `pip check` e a prova oficial com 2026-07-28 e 2025-11-25. A prova compara o catálogo padrão, os dois escopos autorizados, as respostas estruturadas e textuais e o relatório com a CLI. O executor corrigiu duas chamadas de preparação que falharam por passagem de argumentos ao WSL.

`tests/ci.ps1` no Windows e `tests/ci-wsl.py` no Ubuntu isolado passaram formatação, Clippy, contratos e 82 e 85 testes Rust, respectivamente. A prova com SDK permanece opt-in, executada no Ubuntu x86_64 com Python 3.12.3. A CI padrão executa a regressão de protocolo sem dependências Python externas. ARM64, Docker e kind ficam para a CI remota.

`git diff --cached --check` passou. Push de cddbcad para origin/main confirmado por `git ls-remote`. A [CI da E32](https://github.com/flavioguisantos/aion/actions/runs/50918947426) está em andamento.

## Registro 57 · 2026-12-21 · Codex · Fechamento E32

[CI de cddbcad](https://github.com/flavioguisantos/aion/actions/runs/50918947426) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI, incluindo Docker nos dois Linux e kind no amd64. A prova oficial SDK foi executada no Ubuntu isolado x86_64. A CI confirmou a regressão do protocolo nas plataformas hospedadas. M5 parcial. Próxima ação, delimitar uma demonstração integrada do fluxo manual com o serviço de exemplo, cobrindo seleção, recuperação e consulta das evidências conforme §§9/27.2/29.

## Registro 58 · 2026-12-21 · Codex · E33

Conferidos memória 117, controle, §§0/9/15/27/29 e D13. E33 aberta e delegada ao GPT-6.2 Sol com esforço alto (`high`) para integrar seleção, recuperação de uma falha real de HTTP no serviço local, evidências e consulta por CLI e MCP. A prova usa a CLI, o servidor de exemplo e um fluxo descartável no Linux isolado.

`git ls-remote` confirmou 1983ace em origin/main. Preparados o passo da demonstração e a retenção das evidências nos jobs Linux nativos da CI, além da opção `--m5` em `tests/ci-wsl.py`. A opção aparece na ajuda local. A [CI de fechamento da E32](https://github.com/flavioguisantos/aion/actions/runs/50919823115) estava em andamento na consulta inicial.

Retomada em 2026-12-26. O subagente GPT-6.2 Sol atingiu o limite de uso depois de gravar a prova e a documentação. A sessão principal assumiu a revisão final e a validação. Na primeira prova focada, o executor corrigiu o tratamento da confirmação `OK` do comando `aion new`. A suíte Windows com 82 testes Rust e os contratos MCP passou antes da retomada. A [CI de fechamento da E32](https://github.com/flavioguisantos/aion/actions/runs/50919823115) passou.

O primeiro `tests/ci-wsl.py --m5` passou a suíte base e expôs uma expectativa incorreta da prova para dependências de papéis dispensados. Corrigida a verificação para exigir a lista vazia nesses papéis. A repetição passou 85 testes Rust, os contratos e a prova em Ubuntu isolado x86_64. A sonda real falhou com `E-SERVER-004`, a CLI recusou iniciar QA com a dependência em falha e o desenvolvedor passou na segunda tentativa. O teste confirmou cinco papéis aprovados no fluxo manual, os nove selecionados no plano ampliado, permissões vazias e paridade CLI/MCP. ARM64 e artefatos da CI ficam para validação remota.

Executado também o comando do README com `--evidence-dir`. O pacote tinha 18 arquivos, com 12 referências apontando a arquivos do próprio pacote e sem caminhos absolutos da execução. `aion workflow report` releu o pacote na revisão 12. Revisados o helper MCP, a CI, o README e §§27/29. A prova usa atestações manuais de fixture e não executa agentes nem certifica release.

`git diff --cached --check` passou. O primeiro push falhou na validação da cadeia de certificados do OpenSSL. A repetição com `http.sslBackend=schannel`, conforme o Registro 12, publicou 8026e9c em origin/main. `git ls-remote` confirmou o SHA e a [CI da E33](https://github.com/flavioguisantos/aion/actions/runs/51985291144) iniciou.

## Registro 59 · 2026-12-26 · Codex · Fechamento E33

[CI de 8026e9c](https://github.com/flavioguisantos/aion/actions/runs/51985291144) aprovada no Windows, Linux amd64, Linux arm64 e índice OCI. A demonstração passou nos dois Linux nativos e produziu os artefatos `workflow-service-linux-x86_64` e `workflow-service-linux-arm64`. A recuperação, as aprovações manuais de fixture e a paridade dos relatórios estão verificadas. M5 parcial. Próxima ação, delimitar o contrato de execução isolada dos papéis e seus limites de tempo e recursos.

## Registro 61 · 2026-12-27 · Codex · E34

Aberto o recorte documental de isolamento e limites de execução dos papéis. Delegado ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade das fronteiras de segurança e da recuperação. Identificados registros locais preexistentes da C27. A consulta inicial ao remoto falhou por DNS dentro da sandbox. A consulta autorizada fora dela confirmou `c9bf25f` em `origin/main`.

A CI da base `c9bf25f` passou no Windows e Linux amd64. Os testes HTTP no ARM64 passaram e a etapa de conformidade CycloneDX falhou no download do esquema com HTTP 503. O job de índice OCI foi omitido nessa execução.

GPT-6.3 Astra entregou a ADR-0042 e as referências no índice e nos §§27/29. A sessão principal revisou limites, concorrência, pausa, cancelamento, retomada e aprovação independente. O executor conferiu 76 links e âncoras e a revisão principal conferiu os 13 links da nova ADR e suas referências. `git diff --check` passou. O recorte é documental e não há testes locais de execução. O próximo incremento é validar em memória estado, autorização, orçamento e capacidades com entradas sintéticas. Os critérios de isolamento em ambiente descartável seguem pendentes.

## Registro 62 · 2026-12-27 · Codex · Publicação E34

`git diff --cached --check` passou. O commit `d7468a9` contém sete arquivos da E34. Os registros preexistentes da C27 foram preservados no workspace. O push com Schannel passou e `git ls-remote` confirmou `d7468a91b7dc98fba5e34965e453eb0269037251` em `origin/main`. Na primeira consulta, a [CI da E34](https://github.com/flavioguisantos/aion/actions/runs/52144575191) havia passado no Windows e estava em andamento nos dois Linux.

A CI concluiu com aprovação no Windows, Linux amd64, Linux ARM64 e índice OCI. O teste CycloneDX passou nos dois Linux. O executor de papéis e a prova dos limites continuam pendentes. Próxima ação, implementar o validador de admissão em memória previsto na ADR-0042.

## Registro 63 · 2026-12-27 · Codex · E35

Aberto o primeiro incremento da ADR-0042. Delegada a implementação interna ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade das verificações de autorização e isolamento. A função decide com entradas em memória, sem persistência, integração com CLI ou MCP, nem execução de processos. Os registros locais da C27 continuam preservados.

Confirmados `5dd6f34` em `origin/main` e a CI de fechamento da E34. Preparados o Rust 1.90.0 local, o cache Cargo offline, o linker do Visual Studio e o Python 3.12.12 existente no Windows, após o launcher `py` não localizar instalações. O acesso ao WSL foi negado na sandbox. A consulta autorizada confirmou Python 3.12.3 no Ubuntu isolado.

GPT-6.3 Astra entregou o módulo de admissão e 11 testes sintéticos. O código compartilha o identificador do analista e o limite manual de três tentativas. A revisão conferiu vínculo exato da autorização, tetos inclusive sob política coincidente, disponibilidade dos controles, suspensão, cancelamento e espaço para registros. Formatação, Clippy sem avisos e os testes focados passaram. Atualizados a ADR-0042 e os §§27/29. As duas suítes completas estão em andamento.

`tests/ci.ps1` no Windows e `tests/ci-wsl.py --m5` no Ubuntu isolado concluíram com código zero, incluindo build, Clippy, os 11 testes novos, testes anteriores e contratos. A demonstração com `hello-api` confirmou cinco papéis manuais, recuperação na segunda tentativa, seleção ampliada de nove papéis e paridade CLI/MCP. A revisão dos documentos verificou 14 links e âncoras. Os testes sintéticos exercitam os 16 controles declarados e os 14 limites, sem medir isolamento real. Próxima ação, delimitar a reserva da tentativa e a recuperação dos registros pelo supervisor.

## Registro 64 · 2026-12-27 · Codex · Publicação E35

`git diff --cached --check` passou. A revisão automática bloqueou a operação inicial de commit e push por suspeita de incluir a C27. A inspeção isolada do índice e do commit `a900333` confirmou que os registros da C27 ficaram no workspace, fora da árvore publicada. A revisão autorizou o envio do SHA conferido. `git ls-remote` confirmou `a9003337513dfa4f1df5e628f7feb20c13a5118c` em `origin/main`. A [CI da E35](https://github.com/flavioguisantos/aion/actions/runs/52147507547) entrou na fila.

Na primeira tentativa, Windows e Linux ARM64 passaram. O Linux amd64 passou os testes HTTP e recebeu HTTP 503 no download do esquema CycloneDX. O conector recusou repetir os jobs com HTTP 403. `gh run rerun --failed` iniciou a repetição da mesma revisão.

A segunda tentativa concluiu com aprovação no Windows, Linux amd64, Linux ARM64 e índice OCI. No Linux amd64, passaram CycloneDX, demonstração manual e kind. O validador é interno e depende de fatos fornecidos pelo futuro supervisor. A reserva durável e a verificação real dos controles continuam pendentes. M5 segue parcial.

## Registro 65 · 2026-12-27 · Codex · E36

Aberta a especificação da reserva durável e da recuperação do supervisor. Delegada ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade da concorrência, do consumo da autorização e dos resultados de gravação incertos. O recorte é documental. A CI de fechamento da E35 passou. Os registros locais da C27 permanecem no workspace.

`git ls-remote` confirmou `129cb15` como base em `origin/main`. GPT-6.3 Astra entregou a ADR-0043 e as referências na ADR-0042, no índice e nos §§27/29. A sessão principal revisou a transação única, o vínculo da autorização ao relógio da sessão, o registro de preparação antes do lançamento e o cancelamento com limpeza pendente. Os tetos propostos de 16 fluxos e 2 MiB por supervisor aguardam validação. O executor verificou 88 links e âncoras e a revisão principal conferiu 11 referências da nova ADR. `git diff --check` passou. As primeiras buscas com caminhos inválidos no Windows foram refeitas com caminhos explícitos. Não houve testes locais de persistência, recuperação ou isolamento. Próxima ação, implementar o modelo interno em memória e testar a matriz de falhas com entradas sintéticas.

## Registro 66 · 2026-12-27 · Codex · Publicação E36

`git diff --cached --check` passou. O commit `fd6e293` contém oito documentos da E36. Os registros locais da C27 permaneceram fora do commit. O push com Schannel passou e `git ls-remote` confirmou `fd6e293e11c6823a78220761648fd846d8bde084` em `origin/main`. A [CI da E36](https://github.com/flavioguisantos/aion/actions/runs/52151202734) entrou na fila.

A CI concluiu com aprovação no Windows, Linux amd64, Linux ARM64 e índice OCI. A E36 conclui o contrato documental. A reserva, o backend durável e a contenção ainda exigem implementação e testes próprios. M5 segue parcial.

## Registro 67 · 2026-12-27 · Codex · E37

Iniciada a modelagem interna da reserva e recuperação com fatos sintéticos, conforme ADR-0043. Delegada ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade do consumo da autorização e dos resultados incertos. Preservadas as alterações locais da C27. A sandbox impediu DNS para o GitHub e acesso ao WSL. As consultas autorizadas confirmaram `6bd0a09` em `origin/main` e a distribuição `AION-Ubuntu-24.04`. O Rust 1.90.0 está disponível em `.local-tools/bin`.

A CI da base passou. O modelo compilou com `cargo check --locked -p aion-cli`. A revisão da transição de conclusão identificou que uma confirmação de limpeza de outra identidade podia disparar a revogação da tentativa atual. O executor corrigiu a decisão e prepara o teste correspondente. A ADR-0043 e os §§27/29 registram o recorte interno. As suítes completas aguardam os testes da matriz.

Os 19 testes focados passaram. A primeira suíte Windows passou 111 testes Rust, formatação, Clippy e os contratos. Também passaram 44 verificações de links e âncoras. A revisão do replay detectou que omitir um fluxo inteiro sem vaga ocupada podia parecer uma série de gerações de autorização omitidas de propósito. A validação final aguarda o teste de remoção e a conferência do total de gerações.

O executor confirmou o modelo e esforço solicitados. A conferência do total de gerações passou a contabilizar IDs válidos descartados e a rejeitar perda de registros. Os 20 testes sintéticos verificam consumo atômico, recusas concorrentes, perda de confirmação, provas de limpeza, pausa, cancelamento, revisão independente, limites e replay inconsistente. `tests/ci.ps1` no Windows e `tests/ci-wsl.py --m5` no Ubuntu isolado passaram na versão final, com 112 e 115 testes Rust, respectivamente, formatação, Clippy e contratos. A demonstração `hello-api` confirmou recuperação, planejamento de nove papéis e equivalência CLI/MCP. `git diff --check` passou. O contador de bytes é sintético. A durabilidade, o cercamento entre processos e a contenção real aguardam provas isoladas. Próxima ação de engenharia, delimitar a prova de persistência e cercamento.

## Registro 68 · 2026-12-27 · Codex · Publicação E37

`git diff --cached --check` passou. Os 13 arquivos do commit `7a0ca68` incluem o módulo, os testes, a documentação e os registros da E37. Os registros locais da C27 ficaram fora do índice e permanecem no workspace. Push com Schannel concluído e `git ls-remote` confirmou `7a0ca6895d372f0ea8dc5eb4ceb6bf36b1bf7845` em `origin/main`. A [CI da E37](https://github.com/flavioguisantos/aion/actions/runs/52185925988) entrou na fila.

`gh run watch 52185925988 --exit-status` concluiu com código zero. Windows, Linux amd64, Linux ARM64 e índice OCI passaram, incluindo a demonstração manual nos dois Linux. A E37 está publicada e M5 segue parcial. Próxima ação, delimitar a prova de persistência durável e cercamento de escritores em ambiente isolado.

## Registro 69 · 2026-12-27 · Codex · E38

Aberto o recorte documental da prova de persistência durável e cercamento de escritores. Delegado ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade da autoridade após gravações incertas e concorrência entre processos. `git ls-remote` confirmou `f27bd4a` em `origin/main` e a CI de fechamento da E37 passou. As alterações locais da C27 foram conferidas e seguem preservadas.

A revisão cotejou a documentação do Linux sobre `flock`, `fsync`, `rename`, ext4 e cache de escrita. Selecionado para o primeiro ensaio um snapshot único em um volume ext4 privado de um guest Linux descartável. A revisão distingue a perda de um processo da perda de estado volátil do guest e do dispositivo, e exige prova de continuidade do volume para aceitar a autoridade após falha. A ADR-0044 está em revisão.

Confirmados modelo e esforço solicitados. A revisão final da ADR-0044 cobriu sincronização de arquivo e diretório, identidade do lock, perda da confirmação, duas recuperações consecutivas e limites do ensaio. O agente verificou seis fontes oficiais do Linux e corrigiu uma referência inicial indisponível ao ext4. O Context7 não estava disponível. A sessão principal verificou 83 referências locais e âncoras, as tabelas e `git diff --check`. Atualizados o índice de ADRs, a ADR-0043 e os §§27/29. A fase entrega o contrato. O ensaio em guest, falhas do armazenamento, cercamento real e contenção aguardam execução. Próxima ação, implementar o ensaio com dados sintéticos e coletar evidências por domínio de falha.

## Registro 70 · 2026-12-27 · Codex · Publicação E38

`git diff --cached --check` passou. O commit `17ea139` contém oito documentos da E38. A C27 permanece local. Push com Schannel concluído e `git ls-remote` confirmou `17ea1393c8c3f604bb7e05d0a9684c47593e2edf` em `origin/main`. A primeira consulta da CI retornou lista vazia. A repetição localizou a [CI da E38](https://github.com/flavioguisantos/aion/actions/runs/52190186568) na fila.

`gh run watch 52190186568 --exit-status` concluiu com código zero. Windows, Linux amd64, Linux ARM64 e índice OCI passaram. A CI valida as regressões existentes. A prova de persistência começa em incremento próprio, com o ensaio de processos escritores e coleta de evidências. M5 segue parcial.

## Registro 71 · 2026-12-28 · Codex · E39

Aberto o ensaio de concorrência e interrupção de escritores sintéticos. Delegado ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade da exclusão entre processos e da recuperação da publicação. Preservados os registros locais da C27. A sondagem do WSL na sandbox retornou `E_ACCESSDENIED`; a consulta autorizada confirmou Ubuntu isolado, kernel 6.18.58.1 e diretório temporário local. A autenticação local do `gh` retornou inválida na sondagem inicial.

`findmnt` confirmou ext4 em `/tmp` no Ubuntu isolado. O Windows selecionou inicialmente o Python do LibreOffice, sem `tomllib`. A primeira repetição com Python 3.13 encontrou DNS bloqueado. Com cache Cargo local em modo offline, a sandbox bloqueou o hard link temporário do teste MCP. A repetição autorizada de `tests/ci.ps1` passou com 112 testes Rust e todos os contratos. `git ls-remote` confirmou a base `085b042` em `origin/main`.

O ensaio em `tests/supervisor_storage.py` passou uma vez na primeira versão e dez vezes após revisão com `python3 -I -B -S tests/supervisor_storage.py`. Em cada execução, um escritor concorrente recebeu recusa, uma solicitação obsoleta foi rejeitada, uma morte antes de `rename` preservou a geração 0 e permitiu a gravação de um novo sucessor, e a troca do arquivo de lock foi recusada. Após `rename`, o sucessor ficou visível tanto com interrupção antes da sincronização do diretório quanto após a barreira concluída. Sem confirmação ao chamador, a mutação seguinte foi bloqueada nos dois casos. A limpeza passou em todas as execuções e após falha injetada durante a inicialização. `tests/ci-wsl.py --m5` passou com 115 testes Rust, contratos e demonstração manual. O ensaio usa um estado sintético reduzido e mantém o kernel e o dispositivo ativos. Recuperação fria, matriz completa de falhas e contenção de execução permanecem pendentes.

## Registro 72 · 2026-12-28 · Codex · Publicação E39

Confirmada a implementação pelo GPT-6.3 Astra com esforço muito alto (`xhigh`). `git diff --cached --check` passou. O commit `1106656` contém os seis arquivos da E39. Os registros da C27 permanecem locais. Push com Schannel concluído e `git ls-remote` confirmou `11066562dde06a764bec62c2fdd39bd40fcdce2f` em `origin/main`. O conector GitHub identificou a [CI da E39](https://github.com/flavioguisantos/aion/actions/runs/52295219817) na fila.

A CI passou no Windows, nos Linux amd64 e ARM64 e no índice OCI. A execução do novo ensaio foi local, no Ubuntu isolado. O próximo recorte técnico prepara a perda controlada do estado volátil e a recuperação fria em volume descartável, conforme ADR-0044 e as autorizações aplicáveis. M5 segue parcial.

## Registro 73 · 2026-12-28 · Codex · E40

Aberta a preparação da prova de perda de estado volátil e recuperação fria. Delegada ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade da distinção entre estado visível em cache e estado recuperável. Preservados os registros locais da C27. O inventário autorizado encontrou Ubuntu WSL x86_64 com `mkfs.ext4` e `debugfs`, sem `qemu-system-x86_64`, `qemu-img`, kernel de guest em `/boot` ou `/dev/kvm` legível. O recorte prepara a calibração sintética e o oráculo de recuperação. A prova com guest ext4 depende de infraestrutura descartável própria.

A regressão anterior à integração passou no Windows (112 testes Rust e contratos) e no Ubuntu isolado (115 testes Rust, contratos, `--m5` e os cinco casos da E39). A [CI dos registros da E39](https://github.com/flavioguisantos/aion/actions/runs/52296131275) também passou. Preparada a chamada do modelo pela suíte compartilhada `tests/ci.ps1`.

Confirmada a implementação pelo GPT-6.3 Astra com esforço muito alto (`xhigh`). `python -I -B -S tests/supervisor_powercut.py` produziu JSON idêntico no Windows e no Ubuntu. Quatro cenários exercitaram dois cortes consecutivos cada, com as imagens esperadas preservadas nos dois cortes. Os 16 controles negativos foram recusados. Uma verificação independente substituiu as operações do modelo para reter o cache, descartar o flush e ignorar FUA. As três falhas foram detectadas pelos controles. As suítes `tests/ci.ps1` no Windows e `tests/ci-wsl.py --m5` no Ubuntu passaram novamente com o modelo integrado. A ADR-0044 descreve os pré-requisitos do futuro adaptador de guest. A prova em ext4, o replay integral e a qualificação do armazenamento seguem pendentes.

## Registro 74 · 2026-12-28 · Codex · Publicação E40

`git diff --cached --check` passou. O commit `3b6d031` contém os sete arquivos da E40. Os registros da C27 permanecem locais. Push com Schannel concluído e `git ls-remote` confirmou `3b6d0310c06e3ceec215348ab56b669403428758` em `origin/main`. A consulta inicial à CI retornou lista vazia. A repetição identificou a [CI da E40](https://github.com/flavioguisantos/aion/actions/runs/52297156440) em execução.

A CI passou no Windows, Linux amd64, Linux ARM64 e índice OCI. Os logs dos três hosts confirmaram a execução da E40. Foram verificadas 13 referências locais e âncoras dos documentos afetados. O próximo recorte é preparar o guest ext4 descartável e seu adaptador para observar a perda real de cache no ambiente de teste. M5 segue parcial.

## Registro 75 · 2026-12-28 · Codex · E41

Aberto o adaptador experimental de bloco para o ensaio de perda volátil. Delegado ao GPT-6.3 Astra com esforço muito alto (`xhigh`) pela criticidade da fronteira de sincronização e do bloqueio de escritas atrasadas. A [CI dos registros da E40](https://github.com/flavioguisantos/aion/actions/runs/52298044816) passou. Preservada a C27 local. A consulta Context7 não encontrou ferramenta disponível. Consultadas a documentação oficial do QEMU e a especificação NBD. O inventário WSL confirmou pacotes QEMU e BusyBox disponíveis no catálogo e kernel Microsoft com initramfs, VirtIO e ext4 compilados. A URL de índice respondeu 403, mas duas sondagens HTTPS a arquivos de pacote específicos responderam 200. A infraestrutura será avaliada em extração temporária no Ubuntu já autorizado.

Confirmada a implementação do backend pelo GPT-6.3 Astra com esforço muito alto (`xhigh`). A calibração `python3 -I -B -S -Werror tests/supervisor_nbd.py` passou 20 vezes com 54 eventos idênticos, dois cortes de cache e quatro recusas com quarentena. O teste confirmou a cerca de uma escrita FUA ainda sem payload e a preservação de bytes após reconexão. Adicionado ao `tests/ci.ps1` em Linux. Suítes Windows (112 testes Rust e contratos) e Ubuntu `--m5` (115 testes Rust, contratos, calibração e demonstração manual) passaram.

A sessão principal integrou o controlador QEMU e o fixture C estático. QEMU 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`) foi extraído em `/tmp` sem instalação. Os 28 pacotes finais somaram 21.098.796 bytes com tamanho e SHA-256 verificados contra o catálogo APT. O guest bootou com firmware extraído, e2fsprogs 1.47.0 no preparador e kernel Microsoft 6.18.58.1, SHA-256 `4845ac8718804c91f3b5cbb9c09c856732612af4e1729faf402f727b0f3285b6`. As primeiras tentativas encontraram diretório temporário indisponível entre chamadas, módulo TCG fora do caminho, timeout de boot e fixture inicial encerrado com código 127. A repetição na mesma chamada, os caminhos de módulos e firmware e o init C estático resolveram as falhas.

`tests/supervisor_guest.py` passou uma vez com o fixture C e duas vezes após ampliar a evidência. As duas saídas finais coincidiram. Antes de `rename`, os dois reboots verificaram a geração 1 com três flushes no escritor. Após a sincronização do diretório, verificaram a geração 2 com cinco flushes. Nos quatro cortes por execução, o cache descartou o setor de prova e o kernel confirmou recuperação do journal. Conferida a remoção dos processos QEMU da sessão e dos diretórios temporários identificados. O controlador e o backing estável em RAM sobreviveram. Publicação incerta em guest, replay integral, matriz restante e durabilidade física continuam pendentes.

## Registro 76 · 2026-12-28 · Codex · Publicação E41

`git diff --cached --check` passou. O commit `1a901f1` contém os nove arquivos da E41. Os registros da C27 permanecem locais. Push com Schannel concluído e `git ls-remote` confirmou `1a901f14be908cf47788446092e929a769475540` em `origin/main`. O conector GitHub identificou a [CI da E41](https://github.com/flavioguisantos/aion/actions/runs/52303170510) na fila.

A CI passou no Windows, Linux amd64, Linux ARM64 e no índice OCI. Os dois logs Linux confirmaram a execução da calibração NBD com controles de quarentena. O ensaio completo QEMU e ext4 foi executado localmente no Ubuntu isolado. Passaram 19 verificações de referências locais e âncoras. Próximo recorte, produzir os dois desfechos possíveis da publicação incerta no guest. M5 segue parcial.

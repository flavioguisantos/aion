# 19. CLI única para desenvolvimento e distribuição

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Nome provisório da CLI: `aion`. Reservar aliases apenas após decisão de nomenclatura. Comandos propostos:

```bash
aion new hello --template cli
aion check hello/src/main.aion --json
aion new minha-api --template server
aion new loja --template fullstack
aion new meu-ios --template ios
aion new minha-web --template web
aion new minha-app --template desktop
aion new minha-mobile --template android
aion new minha-lib --template library

aion check
aion fmt --check
aion lint
aion test --all
aion test --coverage
aion test --property
aion fuzz --harness parser --duration 60s
aion audit --dependencies --capabilities
aion build --target linux-x86_64 --profile release
aion build --target windows-x86_64 --profile release
aion build --target macos-arm64 --profile release
aion build --target wasm32-web --profile release
aion build --target android-arm64 --package aab
aion build --target ios-arm64 --package app
aion package oci --product server --arch amd64
aion package oci-index --amd64 amd64/image.tar --arm64 arm64/image.tar --output image
aion package kubernetes --product server --arch amd64
aion run --product server --target linux-x86_64
aion dev --product web --target wasm32-web --host 127.0.0.1 --port 5173
aion dev --product server --watch
aion publish --dry-run
aion doctor --target ios-arm64
aion check --all-targets --json
aion build --all-targets --json
aion test --product web --target wasm32-web
aion targets list
aion targets inspect android-arm64 --json
aion explain E0104 --json
```

**Contrato de comandos** — Exemplos independentes, executados em projetos compatíveis. `--template` define o modelo de criação, `--product` seleciona uma entrada do manifesto, `--target` escolhe um ID da seção 17 e `--package` define a saída. Inferir escolhas somente quando únicas. `check` analisa sem executar o programa. `build` gera artefatos e `run` exige executor compatível e autorizado.

Com `--json`, emitir um único objeto versionado em stdout, inclusive em falhas controladas. Reservar stderr para mensagens humanas. Códigos propostos: `0` sucesso, `1` diagnóstico de código ou teste falho, `2` uso ou manifesto inválido, `3` ambiente ou destino indisponível, `4` política bloqueada, `5` falha interna. Em `run`, após iniciar o programa, propagar seu status e distinguir a origem no relatório. Comandos previstos ainda indisponíveis retornam `NOT_IMPLEMENTED`, status 3 e referência ao marco. Não simular sucesso.

## 19.1 Dev server semelhante ao Vite

Especificar:
- file watcher com debounce, invalidação incremental de dependências e cache;
- servidor HTTP de assets estáticos, fallback SPA configurável e proxy de API em desenvolvimento;
- source maps do AION para Wasm/JS quando tecnicamente disponíveis;
- recarga completa como fallback inicial;
- HMR com protocolo WebSocket versionado e módulos elegíveis, preservação de estado somente quando segura;
- erro de compilação exibido no terminal e overlay web com diagnóstico e source span;
- HTTPS local opcional, CORS explícito, bind padrão em localhost e sem exposição externa implícita;
- teste de ciclo editar -> recompilar -> atualizar navegador, inclusive erro e recuperação;
- build de produção com assets fingerprinted, tree-shaking quando suportado, compressão e CSP documentada.

HMR **não é garantido** para qualquer alteração: mudanças de ABI, layout de memória ou estado incompatível devem disparar reload completo.

## 19.2 Execução semelhante a Node/Python

- `aion run` usa compilação incremental/cache e executa binário AION; não interpreta JavaScript/Python.
- `aion run --watch` reinicia processo de desenvolvimento com encerramento gracioso.
- CLI deve propagar exit code, sinais e stderr de forma previsível.
- Interface de biblioteca padrão para HTTP, JSON, TLS, arquivos, processos, env, tempo e async.
- Compilação cruzada condicionada a linker, SDK, bibliotecas de sistema e licenças disponíveis.
- Não prometer execução de dependências de outros ecossistemas sem FFI/bridges explícitas.

# 6. CLI e interfaces

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Comandos-alvo (implementar incrementalmente):

```bash
aion new customer-api --template server
aion check --json
aion test --all
aion build --profile release --target linux-x86_64
aion audit
aion package oci
aion package kubernetes --product server --arch amd64
aion add some-library
aion mcp serve --transport stdio
```

CLI deve retornar códigos de saída estáveis, JSON schema versionado, mensagens humanas em stderr e artefatos em paths explícitos. `aion build --profile release` só produz artefato marcado como **verified** se as políticas configuradas passarem; testes não precisam ser reexecutados a cada compilação de desenvolvimento, mas **não podem ser omitidos do release gate**. Nunca confundir “testado” com “correto/seguro”.

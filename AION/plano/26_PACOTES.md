# 26. Sistema de bibliotecas e contribuições

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

## 26.1 Package manager
- `aion add`, `aion remove`, `aion update`, `aion tree`, `aion vendor`, `aion publish`.
- Lockfile determinístico com checksums, registry URL e origem; resolução de dependências versionada.
- Pacotes com manifestos de capabilities, targets, compatibilidade ABI/API, licenças, SBOM e proveniência.
- Suporte a registry privado e espelho; publicação imutável de versões e mecanismo de yank.
- Proibir scripts de instalação/build com acesso irrestrito por padrão; sandbox e consentimento explícito.
- Testes de compatibilidade, API diff, semver e política para dependências vulneráveis.
- Pacotes de UI, DB, HTTP, observabilidade e mobile evoluem fora do núcleo.

## 26.2 Metadados legíveis por IA
Todo pacote deve poder gerar um catálogo machine-readable:
```json
{
  "schema_version": "1.0",
  "package": "aion.http",
  "version": "0.1.0",
  "targets": ["linux-x86_64", "linux-arm64"],
  "capabilities": ["network.listen"],
  "exports": [
    {
      "name": "serve",
      "inputs": [{"name": "port", "type": "u16"}],
      "returns": "Result<Server, NetworkError>",
      "effects": ["network.listen"],
      "contracts": ["port > 0"]
    }
  ]
}
```
Validar schema, contratos, exemplos compiláveis, documentação e referências de versão antes de publicar.

## 26.3 Governança
RFC para features, ADR para arquitetura, maintainers e CODEOWNERS, revisão obrigatória de pacotes oficiais, política de segurança, licença, compatibilidade, releases assinados, changelog e programa de conformance para implementações alternativas.

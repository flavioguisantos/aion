# 21. SDK web e modelo de interface

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

## 21.1 Web
- AION -> Wasm para lógica de aplicação; adaptador JS mínimo para DOM/Web APIs conforme necessário.
- Definir componente, propriedades, estado, eventos, ciclo de vida e rendering diff.
- Primeira etapa: DOM binding e componentes simples; depois roteamento, formulários, acessibilidade, SSR/SSG se tecnicamente viável.
- Interoperabilidade JS explícita e tipada; sem alegar eliminação total de JavaScript no navegador.
- Testes E2E em Chromium/Firefox/WebKit; acessibilidade por teclado, ARIA e foco.
- Segurança: XSS, CSP, escaping, origem, cookies, CSRF e CORS conforme arquitetura.

## 21.2 Full-stack
- `shared/` para DTOs, validações puras e contratos de API.
- Gerar cliente tipado a partir de contratos, sem depender de reflexão runtime.
- Separar capabilities server/browser para impedir vazamento de segredos no bundle web.
- E2E real front -> API -> banco efêmero em container.
- Não permitir importação acidental de módulo `server` em build `web`.

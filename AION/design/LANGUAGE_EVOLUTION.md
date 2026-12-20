# Evolução da linguagem

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

## Destinos de uma proposta

- **Adotar** quando o mecanismo puder ser incorporado com contrato e testes definidos.
- **Adaptar** quando o conceito servir, mas exigir semântica ou interface diferente.
- **Experimentar** quando uma hipótese identificável puder mudar a decisão.
- **Adiar** quando faltar dependência, prioridade ou evidência. Indicar condição de retorno.
- **Rejeitar** quando o custo ou risco superar o benefício. Preservar justificativa e alternativas.

## Processo

1. Abrir proposta com ID, problema, alternativas incluindo biblioteca, exemplos válidos e inválidos e os [sete critérios](LANGUAGE_DESIGN_PRINCIPLES.md).
2. Registrar o impacto na EBNF, tipos, efeitos, memória, ABI, diagnósticos, formatação, agentes e destinos. Classificar como compatível, optativa ou incompatível.
3. Especificar testes, riscos, custos e migração. Mudanças experimentais requerem ativação explícita e uma condição de remoção.
4. Registrar a decisão com data, responsável, evidência e referência ao ADR. Uma recomendação aprovada para estudo ainda precisa de contrato para integrar a especificação.
5. Separar edição da linguagem, versão da ferramenta, schemas e ABI. Mudança incompatível exige plano de migração, período de transição definido e testes com projetos da edição anterior.
6. Publicar internamente a decisão no documento responsável e atualizar o [controle](../CONTROLE.md). Registrar substituições com referência à decisão anterior. Publicação externa requer autorização.

**Exemplo de exclusão proposta** — Rejeitar execução irrestrita de scripts de terceiros durante o build padrão. Comparar geração declarativa limitada e validada em isolamento. Verificar que recompilar a mesma entrada não exige acesso arbitrário ao host.

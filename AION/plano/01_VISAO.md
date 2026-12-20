# 1. Visão do produto

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

**Objetivo principal** — Escrever o núcleo de uma aplicação uma vez em AION e compilá-lo para servidores, navegadores, computadores e dispositivos móveis. Usar a mesma linguagem para a lógica e as integrações de cada produto, com adaptadores específicos para os recursos de cada ambiente. Novos destinos devem poder ser adicionados sem redefinir a linguagem.

**Prova decisiva** — A aplicação de referência da seção 17.5 reutiliza o mesmo módulo de domínio, sem cópias, em uma API, um front-end web, clientes desktop e apps Android e iOS. Cada destino precisa executar os mesmos casos de teste e produzir os resultados especificados.

Uma pessoa ou um agente cria um projeto, escolhe produtos e destinos, compartilha módulos, valida compatibilidade e gera artefatos por ambiente. Todo o fluxo básico deve funcionar localmente pela CLI sem IA. A integração com agentes deve consumir os mesmos contratos públicos.

O primeiro compilador executará um subconjunto pequeno em Linux e fará uma prova independente em WebAssembly já no M2. Isso permite detectar cedo dependências indevidas de um sistema operacional, tamanho de ponteiro ou runtime. A primeira entrega de serviço será Linux. Web, desktop e mobile podem evoluir a partir da base comum sem aguardar o orquestrador.

## Metas de produto

- Ergonomia para IA: gramática simples, poucas formas equivalentes, AST/IR estáveis, APIs de introspecção, contratos e documentação estruturados.
- Segurança: memória, concorrência, efeitos/capacidades, isolamento de pacotes e validação do supply chain.
- Performance: executáveis nativos, baixo overhead de runtime e consumo de memória medido em benchmarks.
- Ecossistema: bibliotecas externas versionadas, manifesto, dependências, testes e registro público futuro.
- Integração: CLI/SDK e MCP como interfaces do mesmo engine; o protocolo MCP não é o compilador.

## Não objetivos do MVP

- Substituir integralmente Rust, Go, Java, Python, TypeScript ou C++.
- Criar IDE própria, registry público hospedado, cloud de deploy, UI framework, app iOS/Android.
- Provar formalmente todo código arbitrário; adotar verificação formal **seletiva** para invariantes críticos.
- Compilar projetos grandes sem etapas incrementais.

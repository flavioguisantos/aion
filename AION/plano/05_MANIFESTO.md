# 5. Manifesto e bibliotecas

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

A seção 20 define o único formato de `aion.toml`. Separar a edição da linguagem, a versão do schema e a versão do pacote. O `aion.lock` fixa versões, fontes, dependências condicionais e checksums para todos os destinos declarados. Um build congelado falha se a resolução precisar mudar.

O template escolhe arquivos iniciais. O produto escolhe pontos de entrada e empacotamento. O destino define o ambiente de execução. A semântica permanece comum. Começar com dependências locais, verificar licenças, proveniência e capacidades transitivas e só depois habilitar um registro remoto conforme a seção 26.

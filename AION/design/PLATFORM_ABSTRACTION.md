# Abstração de plataforma

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

Adotar a separação entre lógica e ambiente como princípio. Avaliar interfaces tipadas, seleção explícita por produto e injeção de adaptadores no ponto de entrada. O registro de destinos e os critérios oficiais estão na [seção 17](../plano/17_TARGETS.md).

| Contrato de domínio | Servidor | Web | Desktop e mobile |
|---|---|---|---|
| Calcular total | Mesmo módulo puro | Mesmo módulo puro | Mesmo módulo puro |
| Persistir rascunho | Repositório do serviço | Armazenamento permitido pelo navegador | Armazenamento local autorizado |
| Obter preços | Fonte autoritativa | Cliente HTTP | Cliente HTTP |
| Mostrar resultado | Resposta serializada | DOM | Renderizador do SDK |

**Experimento** — Separar atualização de estado e eventos da visualização. Reproduzir a mesma sequência de mudanças de quantidade com renderizadores distintos. Comparar estado final e contrato de erro. O servidor deve recalcular preços e validar qualquer valor vindo de um cliente.

Verificar que o módulo puro compila sem SDK, que um import exclusivo de servidor é recusado no cliente e que a ausência de uma capacidade opcional tem tratamento testado. Registrar por produto o adaptador escolhido, versão do SDK, executor e resultados. Adicionar um destino de teste sem alterar o domínio é critério de extensibilidade.

# 24. iOS: SDK, build, assinatura e distribuição

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Arquitetura sugerida:
1. AION compila biblioteca nativa para iOS arm64 e, separadamente, simulator target adequado.
2. Shell Swift/Objective-C para app lifecycle, UI, permissões, notificações e APIs do sistema.
3. Projeto Xcode ou pipeline `xcodebuild` empacota framework, recursos, entitlements e Info.plist.
4. Signing via certificados/profiles configurados pelo usuário; não guardar segredos em repositório ou logs.
5. Testes em simulador e iPhone físico; respeitar restrições de JIT, execução dinâmica e distribuição Apple.
6. UI via SwiftUI/UIKit bridge ou outra estratégia escolhida por ADR; não prometer equivalência total Android/iOS.
7. TestFlight/App Store exigem conta, credenciais, conformidade e aprovação externa; nunca publicar automaticamente.

Comandos desejados:
```bash
aion doctor --target ios-arm64
aion build --target ios-simulator-arm64 --profile debug
aion build --target ios-arm64 --package app --profile release
aion package ipa --target ios-arm64 --signing-profile configured
```
Build/assinatura iOS em CI deve usar runner macOS e ferramentas Apple compatíveis.

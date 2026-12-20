# 22. Desktop multiplataforma

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Escolher **um** caminho inicial por ADR: (A) UI nativa via bindings, (B) WebView segura, ou (C) engine gráfica própria. Não assumir equivalência de recursos.

- Windows: Win32/WinUI bindings conforme escolha, recursos, manifesto, MSI/MSIX opcional e assinatura Authenticode.
- macOS: bundle `.app`, Info.plist, AppKit/SwiftUI bridge, entitlements, codesign e notarização para distribuição adequada.
- Linux: XDG, integração Wayland/X11, `.deb`/`.rpm`/AppImage/Flatpak conforme priorização.
- Ciclo de vida: janela, foco, input, menus, notificações, armazenamento, permissões e atualizações assinadas.
- FFI isolada e testes por OS real, incluindo ARM64 onde suportado.
- Política de auto-update: não executar código remoto sem verificação de assinatura e autorização.

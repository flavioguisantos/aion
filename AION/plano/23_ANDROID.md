# 23. Android: SDK, build e distribuição

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Arquitetura sugerida:
1. Código AION compilado em biblioteca nativa `.so` via Android NDK para ABI suportada (`arm64-v8a` inicialmente).
2. Shell Android mínimo em Kotlin/Java para Activity, lifecycle, permissões, JNI e integração de UI, até existir adapter confiável.
3. Gradle/Android SDK empacotam assets, manifest, recursos, `.so` e dependências em APK/AAB.
4. Interface UI por decisão de ADR: Jetpack Compose bridge, Views nativas ou WebView; explicitar trade-offs.
5. Builds debug e release; keystore e assinatura exclusivamente em ambiente protegido.
6. Testes em emulador e dispositivo físico; background execution, orientação, memória e cold start.
7. Integração com câmera, localização, notificações e arquivos por capabilities e consentimento do usuário.
8. CI verifica API level, ABI, tamanho, vulnerabilidades, símbolos e permissões AndroidManifest.

Comandos desejados:
```bash
aion doctor --target android-arm64
aion dev --target android-x86_64 --device emulator
aion build --target android-arm64 --package apk --profile debug
aion build --target android-arm64 --package aab --profile release
```
`aion dev` pode inicialmente reinstalar/reiniciar o app; hot reload mobile fica para fase posterior.

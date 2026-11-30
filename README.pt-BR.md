<p align="center">
  <img src="assets/branding/luavexa-hero.webp" alt="Luavexa Android" width="960" />
</p>

# Luavexa Android

Edite experiências Roblox, programe em Luau e teste seu trabalho no Android.

[Read in English](README.md) · [Baixar versões de teste](https://github.com/AxisWorker/Luavexa-android/actions/workflows/android.yml) · [Guia Android](docs/ANDROID.md)

Luavexa é um editor independente, com foco em Android, desenvolvido com Rust, egui, wgpu e Luau. Sua base vem do [rustudio](https://github.com/rippelz/rustudio) e do [port Android de TouseefX](https://github.com/TouseefX/rustudio-android), com a interface Aurora e trabalho voltado a desempenho, estabilidade e usabilidade por toque.

O projeto está em desenvolvimento inicial. O suporte a arquivos Roblox e a execução local estão disponíveis, com limitações de compatibilidade que variam conforme a experiência. A prioridade atual é tornar a edição e o Play confiáveis no Android. Um assistente de IA integrado faz parte dos planos.

## O que você pode usar

| Área | Disponível no código |
| --- | --- |
| Edição de cenas | Explorer, Properties, transformações de objetos, terreno, modelos e assets |
| Luau | Editor de scripts, barra de comandos e runtime Luau integrado |
| Testes locais | Sessões Play e Run com simulação de cliente e servidor, física, controles e interfaces do jogo |
| Arquivos e projetos | Experiências e modelos nos formatos `.rbxl`, `.rbxlx`, `.rbxm` e `.rbxmx`, além de projetos no formato Rojo |
| Diagnóstico | Output, profiler e medição opcional de passes da GPU em hardware compatível |
| Ferramentas externas | Servidor MCP herdado da base para inspecionar experiências, editar objetos e scripts e controlar testes |

Essas ferramentas usam o runtime próprio do Luavexa. Algumas APIs e comportamentos da Roblox continuam incompletos. Consulte as [notas de compatibilidade do motor](docs/ENGINE-GAPS.md) quando uma experiência se comportar de maneira diferente do Roblox Studio.

## Instalar uma versão de teste no Android

O manifesto do aplicativo exige Android 8.0 ou superior. ARM64 é o alvo principal para celulares. A compatibilidade gráfica e o desempenho dependem do aparelho e do driver.

1. Abra o [workflow Luavexa Android](https://github.com/AxisWorker/Luavexa-android/actions/workflows/android.yml).
2. Escolha uma execução bem-sucedida e confira a branch e o commit. Use um build da `main` para o código já integrado ou o build de um PR específico para testar aquela alteração.
3. Baixe o artefato `luavexa-arm64-release.apk`. O GitHub pode exigir login para permitir o download.
4. Extraia o arquivo baixado e instale o APK no aparelho.

Use o perfil Release para medir desempenho. Um build bem-sucedido confirma a compilação e o empacotamento. O teste no aparelho estabelece como aquela versão funciona.

### Primeira execução e Play

O editor baixa conteúdo do Roblox Studio pelo CDN da Roblox quando precisa dos scripts de controle, conteúdo do personagem, fontes, texturas e sons. Mantenha o aplicativo aberto com acesso à internet e acompanhe o progresso ou os erros no Output.

Antes de o conteúdo ficar pronto, o Play pode mostrar um personagem provisório sem câmera, movimento ou animações esperados. Aguarde a mensagem de instalação do conteúdo, encerre o Play e inicie novamente. O [guia Android](docs/ANDROID.md) descreve a preparação e a solução de problemas.

### Atualizações e projetos existentes

O aplicativo usa o identificador `dev.luavexa.studio`. APKs antigos do Rustudio usavam `dev.rustudio.studio`, portanto os dois aplicativos têm dados privados separados. Exporte ou faça backup dos projetos antes de mudar de instalação. Confirme que o aplicativo novo abre seus arquivos antes de remover o antigo.

Se o Android rejeitar uma atualização, verifique se o APK usa outra chave de assinatura. O workflow pode usar uma chave configurada ou a chave de debug incluída no xbuild. Desinstalar um aplicativo pode remover seus dados privados. Consulte o [guia de migração](docs/LUAVEXA-0.1.1-DIAGNOSTICS.md) antes de prosseguir.

## Desenvolvimento atual

O trabalho está concentrado no custo da renderização, na regularidade dos frames, na importação de arquivos e na estabilidade do Play.

- A renderização de Texture e Decal está sendo otimizada para Shading Detail Low. Caminhos específicos de GPU precisam de validação em cada aparelho e backend.
- A preparação e o encerramento do Play no Android precisam de testes em sessões repetidas, incluindo reprodução de áudio e mudanças de dispositivo.
- A interface Aurora está sendo adaptada para toque e telas pequenas.

Acompanhe os [pull requests abertos](https://github.com/AxisWorker/Luavexa-android/pulls) para consultar as versões candidatas e as evidências de teste. Uma correção em PR passa a fazer parte do build padrão após a integração.

### MCP e os planos de IA

O editor já inclui um servidor MCP herdado da base. Suas permissões abrangem leitura, edição, Play, abertura e salvamento de experiências e alterações no Team Create ao vivo. Revise essas permissões antes de conectar um cliente externo.

Clientes conectados podem usar `list_skills` e `get_skill` para ler a [skill de desenvolvimento do Luavexa](skills/luavexa-mcp/SKILL.md), incluída no aplicativo. Os guias cobrem ferramentas, construção, Luau, interfaces de jogos, testes e compatibilidade. O conteúdo é carregado sob demanda pela permissão Read existente; ele não executa um modelo de IA nem amplia permissões.

O assistente planejado para o Luavexa usaria essa base para inspecionar o projeto, consultar referências de Roblox e Luau, propor alterações e verificar os resultados. Chat com modelos dentro do aplicativo, seleção de skills e busca de referências continuam planejados ou experimentais. Sua presença nos planos não confirma disponibilidade em um APK.

## Compilar a partir do código

Clone o repositório e entre no workspace.

```sh
git clone https://github.com/AxisWorker/Luavexa-android.git
cd Luavexa-android
```

Para Android, siga a [configuração do SDK, das ferramentas nativas e da versão fixada do xbuild](docs/ANDROID.md). Com esses pré-requisitos instalados, compile um APK ARM64 Release.

```sh
x build -p rustudio-android --platform android --arch arm64 --format apk --release
```

O APK local é gerado em `target/x/release/android/rustudio-android.apk`. Os nomes internos de crates e binários mantêm `rustudio` para compatibilidade com o sistema de compilação existente. As dependências desktop, o sistema de testes do editor e os comandos de benchmark estão no [guia de desenvolvimento](docs/DEVELOPING.md).

### Verificações para contribuir

Execute as verificações compatíveis com seu ambiente e informe os resultados reais.

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

Consulte o [workflow de CI](.github/workflows/ci.yml) para conferir a cobertura por plataforma. Os builds Android usam o [workflow de APK](.github/workflows/android.yml). Alterações em renderização, toque, áudio e ciclo de vida do Android também precisam de teste no aparelho.

## Relatar um problema ou contribuir

Inclua o commit ou PR do build, modelo do aparelho, versão do Android, GPU, backend gráfico e passos para reproduzir o problema. Para falhas de renderização, informe as configurações de qualidade e uma posição de câmera que permita repetir o teste. Logs e capturas ajudam a explicar o que aconteceu.

Remova credenciais e conteúdo privado dos projetos antes de compartilhar arquivos. Cookies de sessão Roblox, tokens MCP e chaves de API devem permanecer privados.

Leia as [instruções de engenharia para contribuir](AGENTS.md) antes de editar. Relatos reproduzíveis de incompatibilidade, testes em aparelhos Android, correções do renderizador e melhorias de usabilidade por toque são contribuições úteis.

## Referências técnicas

| Guia | Conteúdo |
| --- | --- |
| [Android](docs/ANDROID.md) | Compilação, comportamento no aparelho, gráficos e solução de problemas |
| [Desenvolvimento](docs/DEVELOPING.md) | Workspace, ferramentas de linha de comando e verificação |
| [Limitações do motor](docs/ENGINE-GAPS.md) | Lacunas medidas de compatibilidade e notas de implementação |
| [Profiling](docs/PROFILING.md) | Capturas e investigação de desempenho |
| [Acesso à conta](docs/AUTH.md) | Tratamento das sessões de conta |
| [Diagnóstico Aurora](docs/LUAVEXA-0.1.1-DIAGNOSTICS.md) | Identidade do aplicativo, logs e migração |

## Créditos e licença

Luavexa usa o editor e o motor desenvolvidos por [rippelz e colaboradores do rustudio](https://github.com/rippelz/rustudio) e o port Android de [TouseefX e colaboradores](https://github.com/TouseefX/rustudio-android).

O código está disponível sob [MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE). Componentes de terceiros mantêm suas próprias licenças. Consulte os [créditos e avisos de terceiros](CREDITS.md) e o [guia de identidade Luavexa](docs/BRAND_GUIDE.md) para as artes existentes.

Luavexa é um projeto independente da comunidade. Roblox e Roblox Studio são marcas da Roblox Corporation, que não patrocina nem endossa este projeto.

### Referências da skill de desenvolvimento

- [MSayib / roblox-dev-skill](https://github.com/MSayib/roblox-dev-skill), [TabooHarmony / roblox-brain](https://github.com/TabooHarmony/roblox-brain) e [EL4CTEO / roblox-skills](https://github.com/EL4CTEO/roblox-skills): referências para uso das ferramentas disponíveis, testes e revisão de código, adaptadas ao Luavexa com os [avisos MIT](skills/luavexa-mcp/THIRD-PARTY-NOTICES.md).
- [brockmartin / roblox-game-skill](https://github.com/brockmartin/roblox-game-skill): consultado para organizar o fluxo de desenvolvimento; seus arquivos não foram incluídos.
- [stoveez / PlazCode](https://github.com/stoveez/PlazCode) e SyphoDev: o arquivo PlazCode fornecido ajudou a identificar referências de skills de terceiros e suas licenças específicas. Os componentes proprietários do PlazCode e os arquivos/scripts de skills do SyphoDev não são redistribuídos aqui.
- [miqdadbadjuber / Anti Slop](https://github.com/miqdadbadjuber/anti-slop): orientação de desenvolvimento usada na revisão da documentação e da interface.

Consulte as [notas das fontes da skill](skills/luavexa-mcp/references/sources.md) e os [créditos do projeto](CREDITS.md) para distinguir os guias incluídos, as referências consultadas e os componentes usados em execução.

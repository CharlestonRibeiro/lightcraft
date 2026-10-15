<h1 align="center">LightCraft</h1>

<h3 align="center">Suas fotos. Seus pixels. Sua máquina.</h3>

<p align="center">
  <b>Português</b> ·
  <a href="https://github.com/storytold/lightcraft#readme">English (original)</a> ·
  <a href="README.zh-hans.md">简体中文</a>
</p>

<p align="center">
  <b>Biblioteca de fotos e revelação de raw: uma reimplementação clean-room e de código aberto do Adobe Lightroom, refeita em Rust puro.</b><br>
  Nativo no macOS, Windows e Linux. No navegador via WebAssembly. Controlável de ponta a ponta por agentes de IA via MCP.
</p>

<p align="center">
  <img alt="Rust puro" src="https://img.shields.io/badge/pure-Rust-f2a516?style=flat-square&logo=rust&logoColor=white">
  <img alt="macOS, Windows, Linux e Web" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20Web-8a5800?style=flat-square">
  <img alt="Servidor MCP incluído" src="https://img.shields.io/badge/MCP-ready-8a5800?style=flat-square">
  <img alt="Licença: MIT OU Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-8a5800?style=flat-square">
  <a href="ROADMAP.md"><img alt="Status: novo e evoluindo rápido" src="https://img.shields.io/badge/status-young%20%26%20moving%20fast-f2a516?style=flat-square"></a>
</p>

> [!NOTE]
> **Cópia privada** de [storytold/lightcraft](https://github.com/storytold/lightcraft), com o README traduzido para o português. O projeto original é mantido pela equipe ArtCraft.

<p align="center">
  <a href="https://getartcraft.com/apps/lightcraft"><b>LightCraft no getartcraft.com</b></a> ·
  <a href="https://getartcraft.com/">ArtCraft</a> ·
  <a href="https://getartcraft.com/apps">Todos os Crafting Apps</a>
</p>

<br>

<p align="center">
  <img src="docs/images/hero-tetons.jpg" alt="Visualização Editar do LightCraft com Os Tetons e o Rio Snake de Ansel Adams na lupa, os painéis Luz e Efeitos abertos à direita e as quatro fotos de demonstração na tira de filme" width="100%">
  <br>
  <sub><i>Ansel Adams, "Os Tetons e o Rio Snake" (1942). Domínio público, Arquivos Nacionais dos EUA. Revelada no LightCraft.</i></sub>
</p>

> [!NOTE]
> **A ArtCraft é uma comunidade de artistas de todos os tipos.** Digital, generativa, música,
> games &mdash; se você cria coisas, você é um de nós. **[Venha dar um oi no Discord](https://discord.gg/artcraft).**

<p align="center">
  <a href="#edite-pra-valer">Edição</a> ·
  <a href="#correção-de-cor-no-estilo-cinema">Correção de cor</a> ·
  <a href="#antes-e-depois">Antes e depois</a> ·
  <a href="#máscaras-que-vão-aonde-você-aponta">Máscaras</a> ·
  <a href="#predefinições-perfis-e-o-mixer-de-cores">Predefinições</a> ·
  <a href="#organize-tudo">Biblioteca</a> ·
  <a href="#feito-para-agentes">Agentes e MCP</a> ·
  <a href="#rápido-nativo-privado">Desempenho</a> ·
  <a href="#status-dos-recursos">Status</a> ·
  <a href="#início-rápido">Início rápido</a> ·
  <a href="ROADMAP.md">Roadmap</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#os-crafting-apps">Crafting Apps</a>
</p>

<br>

## Edite pra valer

O LightCraft é um laboratório fotográfico completo em um único app nativo. Todo ajuste é **não destrutivo**, então seus originais
nunca são alterados. Todo controle deslizante renderiza por um **pipeline em float de 32 bits, referido à cena e de gama ampla**: os realces
caem suavemente como em filme, as sombras se abrem sem halos, e a cor se mantém limpa da captura à exportação.

<table>
<tr>
<td width="50%" valign="top">

### ☀️ Luz
**Exposição, Contraste, Realces, Sombras, Brancos, Pretos**, com mapeamento de tons local sensível a bordas (um filtro guiado sobre
a log-luminância). Puxar os Realces para −100 recupera um céu estourado sem os halos cinzentos que uma curva ingênua causaria.

### 🎨 Cor
**Balanço de branco** por temperatura e matiz (Kelvin para raw, relativo para JPEG) com predefinições, Automático e um
**conta-gotas** que neutraliza com um clique. **Vibração** que protege tons de pele, **Saturação**, um **Mixer de Cores** de 8 faixas
(matiz / saturação / luminância) e rodas de **Correção de Cor** de 3 vias com mesclagem e equilíbrio. Tudo calculado em
OkLCh, um espaço de cor perceptual moderno.

</td>
<td width="50%" valign="top">

### ✨ Efeitos
**Textura** para detalhes finos, **Claridade** para dar força aos tons médios, **Remover Névoa** (dark-channel prior com refinamento guiado;
use valores negativos para adicionar atmosfera), **Vinheta** pós-corte com prioridade de realces, arredondamento e difusão, e
**Granulação** de filme independente de resolução, com tamanho e aspereza.

### 📈 Curva de Tons
Curva paramétrica por regiões com divisões móveis **mais** curvas de pontos para RGB, Vermelho, Verde e Azul. As curvas são monotônicas por
construção, então você nunca tem uma inversão de tons acidental.

</td>
</tr>
</table>

<p align="center">
  <img src="docs/images/curve-tetons.jpg" alt="A Curva de Tons aberta abaixo do painel Luz, com um S suave na curva de pontos RGB aplicada a Os Tetons e o Rio Snake" width="100%">
  <br>
  <sub>Um S suave na curva de pontos RGB, logo abaixo dos controles de Luz. <i>Ansel Adams, 1942 (domínio público).</i></sub>
</p>

<br>

## Correção de cor no estilo cinema

Tonalize sombras, tons médios e realces de forma independente com rodas de cor que você arrasta de qualquer ponto. Abaixo, *Mãe Migrante*
de Dorothea Lange ganha um tom quente, como uma cópia impressa (realces a 42°, sombras a 28°), com dois arrastes.

<p align="center">
  <img src="docs/images/grading-migrant-mother.jpg" alt="Rodas de Correção de Cor para tons médios, sombras e realces ao lado de Mãe Migrante de Dorothea Lange, tonalizada em tom quente como uma cópia impressa" width="100%">
  <br>
  <sub>Rodas de sombras, tons médios e realces no painel Cor. <i>Dorothea Lange, "Mãe Migrante" (1936). Domínio público, Biblioteca do Congresso.</i></sub>
</p>

<br>

## Antes e depois

Segure <kbd>\\</kbd> para espiar o original, pressione <kbd>Y</kbd> para lado a lado ou <kbd>Shift</kbd>+<kbd>Y</kbd> para
visualização dividida. Cada imagem abaixo é uma captura real do LightCraft, feita automaticamente por um agente pelo
[canal de controle](#feito-para-agentes).

<table>
<tr>
<td width="50%"><img src="docs/images/ba-tetons.jpg" alt="Antes e depois lado a lado de Os Tetons e o Rio Snake: o depois tem nuvens mais profundas e sombras mais abertas ao longo do rio"><br><sub><b>Os Tetons e o Rio Snake.</b> Realces −45, Sombras +38, Claridade +28, Remover Névoa +18. <i>Ansel Adams, 1942 (domínio público).</i></sub></td>
<td width="50%"><img src="docs/images/ba-migrant-mother.jpg" alt="Antes e depois lado a lado de Mãe Migrante: o depois é mais quente, com sombras levantadas"><br><sub><b>Mãe Migrante.</b> Sombras +42, Textura +18, correção com tonalização dividida, vinheta. <i>Dorothea Lange, 1936 (domínio público).</i></sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/ba-earthrise.jpg" alt="Antes e depois lado a lado de Earthrise: a Terra sobre o horizonte lunar, o depois um pouco mais quente e rico"><br><sub><b>Earthrise.</b> Remover Névoa +22, Realces −30, balanço de branco mais quente, Vibração +22. <i>NASA / Bill Anders, Apollo 8, 1968 (domínio público).</i></sub></td>
<td width="50%"><img src="docs/images/ba-blue-marble.jpg" alt="Antes e depois lado a lado de The Blue Marble: o depois tem pretos mais profundos e nuvens mais definidas"><br><sub><b>The Blue Marble.</b> Realces −38, Pretos −20, Remover Névoa +15, Vibração +30. <i>NASA, Apollo 17, 1972 (domínio público).</i></sub></td>
</tr>
</table>

<br>

## Máscaras que vão aonde você aponta

Pinte com um **Pincel** (tamanho, difusão, fluxo, densidade, apagar), coloque **Gradientes Lineares** e **Radiais** com pinos
arrastáveis, ou selecione por **Faixa de Luminância**, **Faixa de Cor**, **Céu**, **Assunto** e **Fundo**. Combine componentes
com **Adicionar / Subtrair / Interseccionar**, inverta qualquer um deles e ajuste 15 controles locais por máscara (Temperatura, Matiz,
Exposição, Contraste, Realces, Sombras, Brancos, Pretos, Textura, Claridade, Remover Névoa, Matiz de cor, Saturação, Nitidez, Ruído),
além de uma Quantidade geral.

<p align="center">
  <img src="docs/images/masking.jpg" alt="Painel Máscaras com uma máscara linear Céu e uma máscara radial Brilho do sol; o gradiente radial aparece como sobreposição vermelha em volta do sol em uma cena de lago" width="100%">
  <br>
  <sub>Uma máscara radial "Brilho do sol" (Temperatura +40, Exposição +0,50) sobre uma máscara linear "Céu". <i>Foto da biblioteca de demonstração gerada proceduralmente pelo LightCraft.</i></sub>
</p>

<br>

## Predefinições, perfis e o Mixer de Cores

Dezoito predefinições feitas à mão vêm na caixa (*Golden Hour, Teal & Orange, Faded Matte, Selenium Tone, Crisp
Landscape* e mais), cada uma com um controle de **Quantidade** de 0 a 200%. Salve as suas a partir de qualquer grupo de configurações, marque
favoritas e copie, cole ou sincronize edições em toda uma seleção, exatamente com os grupos que você escolher.

<p align="center">
  <img src="docs/images/presets-mixer.jpg" alt="Coluna de Predefinições agrupada em P&amp;B, Cor, Filme, Paisagem, Retrato e Estilo, ao lado do painel Cor com o Mixer de Cores de 8 faixas aberto no roxo" width="100%">
  <br>
  <sub>A coluna de Predefinições ao lado do Mixer de Cores de 8 faixas. <i>Foto da biblioteca de demonstração.</i></sub>
</p>

<table>
<tr>
<td width="50%" valign="top">

### ✂️ Corte, endireitamento e geometria
Proporções livres ou travadas (1:1, 4:5, 5:7, 2:3, 4:3, 16:9, 16:10, original), endireitamento arrastando para girar que sempre
mantém o maior corte possível dentro da imagem, sobreposições de terços / grade / proporção áurea, espelhamentos e rotações de 90°, além de
transformações manuais Vertical, Horizontal, Girar, Proporção, Escala e Deslocamento.

</td>
<td width="50%" valign="top">

### ⚫️ Preto e Branco
Um clique (<kbd>V</kbd>) para monocromático, com uma **Mistura P&B** de 8 faixas que permite escurecer céus ou fazer a folhagem brilhar.
Depois tonalize com a Correção de Cor para cópias em selênio, sépia ou tonalização dividida.

</td>
</tr>
<tr>
<td width="50%"><img src="docs/images/crop-tetons.jpg" alt="Ferramenta Corte em Os Tetons e o Rio Snake: um corte 16 por 9 levemente girado, com sobreposição de regra dos terços e os controles de Geometria à direita"><br><sub>Um corte 16:9 endireitado em +2,5° com a sobreposição de terços. <i>Ansel Adams, 1942 (domínio público).</i></sub></td>
<td width="50%"><img src="docs/images/bw-split.jpg" alt="Visualização dividida de antes e depois de dunas de areia: colorido à esquerda, preto e branco com granulação e vinheta à direita"><br><sub>Visualização dividida: original colorido à esquerda, P&B com Claridade, Vinheta e Granulação à direita. <i>Biblioteca de demonstração.</i></sub></td>
</tr>
</table>

<br>

## Organize tudo

Uma biblioteca que não atrapalha: **Todas as Fotos**, **Adicionadas Recentemente**, **Escolhidas**, **Por Data**, **Álbuns** dentro de
**Pastas**, e **Excluídas Recentemente**. Classifique com <kbd>0</kbd>–<kbd>5</kbd>, sinalize com <kbd>P</kbd> / <kbd>X</kbd> /
<kbd>U</kbd>, aplique etiqueta de cor com <kbd>6</kbd>–<kbd>9</kbd>. A busca entende campos:
`rating:>3 flag:pick iso:>800 camera:x2 date:2026-04 keyword:mountains`. Toda visualização ordena por data de captura,
data de importação, data de edição, nome, classificação, tamanho ou aleatoriamente (um embaralhamento estável; Visualizar → Ordenar → Reembaralhar para um novo). As visualizações justificadas **Grade de Fotos** e **Grade Quadrada** são virtualizadas,
então continuam fluidas com quarenta fotos ou quarenta mil.

<table>
<tr>
<td width="50%"><img src="docs/images/grid-demo.jpg" alt="Grade de Fotos justificada com 24 fotos de demonstração com classificações e sinalizadores, e uma barra lateral de álbuns dentro de uma pasta Travel 2026"><br><sub>Grade de Fotos com álbuns dentro de uma pasta, classificações e sinalizadores. <i>Biblioteca de demonstração.</i></sub></td>
<td width="50%"><img src="docs/images/grid-pd.jpg" alt="Grade Quadrada mostrando as quatro fotos de domínio público com estrelas e sinalizadores de escolhida"><br><sub>Grade Quadrada das quatro fotos de domínio público.</sub></td>
</tr>
<tr>
<td colspan="2"><img src="docs/images/info-earthrise.jpg" alt="Painel Informações de Earthrise mostrando nome do arquivo, dimensões JPEG de 2400 por 2400, classificação, campo de título e metadados da câmera"><br><sub>O painel Informações: arquivo, dimensões, classificação, título, legenda, copyright e metadados da câmera. <i>NASA / Bill Anders, "Earthrise", Apollo 8, 1968 (domínio público).</i></sub></td>
</tr>
</table>

<br>

## Feito para agentes

Todo item de menu, controle deslizante, pincelada, alça de corte e tecla no LightCraft é um **comando** com id estável e
parâmetros JSON. A interface, o teclado, a CLI, um canal de controle em linhas JSON e um **servidor MCP** passam todos
pelo mesmo ponto de entrada. Um agente pode fazer a triagem de um ensaio, revelá-lo, mascarar um céu e exportar, e *ver* o resultado.

```sh
lightcraft --control 7980 ~/Pictures/trip
```
```jsonc
{"method": "engine.execute", "params": {"command": "photo.flag",  "params": {"flag": "pick"}}}
{"method": "engine.execute", "params": {"command": "develop.set", "params": {"values": {"light.highlights": -45, "light.shadows": 38}}}}
{"method": "engine.execute", "params": {"command": "mask.add",    "params": {"kind": "radial", "center": [0.62, 0.4], "rx": 0.2, "ry": 0.14}}}
{"method": "ui.clickWidget",   "params": {"id": "slider:effects.clarity"}}       // controla qualquer widget pelo nome
{"method": "ui.pointer",       "params": {"events": [{"kind":"down","x":0.2,"y":0.3}, {"kind":"up","x":0.4,"y":0.3}]}}
{"method": "ui.screenshot",    "params": {"path": "after.png"}}
```

- **Registro de comandos.** `engine.commands` lista os comandos disponíveis; `develop.controls` lista o intervalo,
  o padrão e o valor atual de cada controle deslizante.
- **Servidor MCP.** `lightcraft-cli mcp` expõe o registro de comandos ao Claude (ou a qualquer cliente MCP), junto com
  auxiliares para importar, consultar, revelar, mascarar, renderizar (retornado como imagem) e exportar. Ele roda sem interface, ou conectado
  ao app em execução com capturas de tela, cliques e gestos. Veja [docs/mcp.md](docs/mcp.md).

  ```sh
  cargo build --release -p lightcraft-cli
  claude mcp add lightcraft -- "$PWD/target/release/lightcraft-cli" mcp ~/Pictures/shoot          # sem interface
  claude mcp add lightcraft-app -- "$PWD/target/release/lightcraft-cli" mcp --connect 127.0.0.1:7980  # app em execução
  ```
- **CLI programável:** `lightcraft-cli run --import in.dng develop.set control=light.exposure value=0.7 app.export
  path=out.jpg longEdge=2048` executa qualquer cadeia de comandos (sem interface, em uma biblioteca salva ou no app em execução)
  e imprime um resultado JSON por comando; `lightcraft-cli render in.dng -o out.jpg --set light.exposure=0.7 --preset …`.
- **Desfazer para tudo**, inclusive ações de agentes: arrastar um controle (ou uma sequência de atualizações por script) é uma única etapa de desfazer.
- **Folhas de contato (app nativo / CLI):** selecione as fotos e use **Arquivo → PDF de Folha de Contato…**. Escolha A4 ou Carta, paisagem,
  linhas/colunas e legendas com o nome do arquivo; salve um PDF paginado e imprima pelo seu leitor de PDF. As exportações usam as
  edições atuais, encaixam cada foto sem cortar mais e renderizam a 150 dpi em sRGB. A exportação em segundo plano
  pode ser cancelada e protege os originais e os arquivos XMP auxiliares. Pela CLI:

  ```sh
  lightcraft-cli run --import ~/Pictures/shoot library.selectAll export.contactSheet path=Contact.pdf paper=a4 columns=3 rows=4 captions=true
  ```

  `export.contactSheet` também aceita `ids` explícitos, `landscape=true` e `paper=letter`. Ele só substitui uma saída existente
  depois que o PDF inteiro dá certo. Limites: 1.000 fotos, 100 páginas, 256 MiB; as legendas são rasterizadas
  com a mesma cobertura de fontes das marcas d'água (CJK exige o craft-fonts), com nomes longos encurtados no meio.
  É um fluxo de folha de contato,
  não um driver de impressora nem um editor de layouts personalizados de pacotes de fotos.
- **Layouts de impressão (app nativo / CLI):** **Arquivo → Imprimir…** abre o editor de layout do módulo Imprimir: Imagem Única,
  Folha de Contato, Pacote de Fotos (o Layout Automático distribui as células nas páginas) e Pacote Personalizado (arraste e redimensione células,
  ordem de empilhamento, ajuste às células ou a uma grade), Zoom para Preencher / Girar para Caber, Borda da Foto e Traçado Interno, tamanhos
  de papel de 4 × 6 a 13 × 19 e de A3 a A5 ou personalizado, margens, réguas em pol/cm/mm/pt, fundo da página, 72–720 ppi,
  e modelos salvos. **Imprimir em PDF…** renderiza em segundo plano. Tudo é um comando `print.*`
  (`print.get`, `print.set`, `print.cell.add`, `print.layout.autoLayout`, `print.exportPdf`,
  `print.template.save`…), então a CLI e o MCP também controlam:

  ```sh
  lightcraft-cli run --import ~/Pictures/shoot print.set 'layout={"style":"picturePackage","page":{"paper":"8x10"}}' \
      print.cell.add width=5 height=7 print.cell.add width=2.5 height=3.5 print.layout.autoLayout print.exportPdf path=Package.pdf
  ```

  O gerenciamento de cores da impressora e as sobreposições de página (placa de identidade, marca d'água, números de página) ainda não existem.
- **Todo widget é endereçável** (`ui.widgets`) e clicável pelo nome, então os agentes operam a interface real, e não uma
  porta lateral.
- As capturas de tela deste README foram produzidas de ponta a ponta pelos scripts de [`docs/showcase/`](docs/showcase/).
  Referência do protocolo: [docs/control-protocol.md](docs/control-protocol.md).

<br>

## Rápido, nativo, privado

- **Rust puro, sem C.** Nossos próprios decodificadores RAW (DNG, Canon CR2/CR3, Sony ARW, Nikon NEF, Fujifilm RAF incl. X-Trans,
  Panasonic RW2 / Leica RWL, Pentax PEF, Olympus ORF), nossa própria ciência de cores, nosso próprio pipeline. JPEG, PNG, TIFF, WebP,
  composições PSD e JPEG XL já abrem; fotos HEIC/HEIF também, com `--features heif` (o HEVC é uma escolha de compilação,
  como no PhotoCraft).
- **Referido à cena e de gama ampla.** Float Rec.2020 linear internamente, balanço de branco com adaptação Bradford, mapeamento de gama
  em vez de corte, um ombro fílmico para raw e passagem exata ao pixel para JPEGs que você não alterou.
- **Edições independentes de resolução.** Raios e tamanhos de pincel são relativos à imagem, então uma prévia de 400 px, sua
  tela 5K e uma exportação de 60 MP ficam iguais.
- **Acelerado por GPU, exato na CPU.** Todo o pipeline de revelação roda como kernels de computação wgpu (Metal / Vulkan / DX12),
  conferidos contra o pipeline de CPU com diferença máxima de 1/255. Em um raw de 24 MP (Apple M4 Pro): uma mudança de controle renderiza de novo em
  ~4 ms, uma lupa de 2,5 MP a frio em ~30 ms e uma exportação em tamanho real em ~0,3 s, incluindo uma codificação JPEG paralela.
  Sem GPU, o mesmo pipeline roda em todos os núcleos da CPU, refazendo só as etapas que um controle afeta. Exportações em lote
  renderizam várias fotos lado a lado, então a decodificação e a codificação de uma se sobrepõem à renderização de outra.
- **Triagem instantânea.** Abrir um raw mostra a prévia da câmera incorporada ou a renderização em cache em ~0,1 s, enquanto a
  renderização completa vem em seguida (~0,2–0,5 s para 24 MP). A próxima foto e a anterior são preparadas em segundo plano, então percorrer
  um ensaio leva ~50 ms por foto.
- **Renderização em segundo plano.** Um conjunto de workers renderiza a lupa, o antes/depois e todas as miniaturas visíveis fora da thread
  da interface: rascunhos durante o arraste, qualidade total ao soltar.
- **Local primeiro.** Sem conta, sem nuvem, sem telemetria, sem assinatura. Seu catálogo é um log somente de acréscimo de
  operações legíveis por humanos que você pode comparar, fazer backup ou reproduzir.

<br>

## Status dos recursos

O LightCraft é novo e está evoluindo rápido: **alpha**. **Onde estamos, com honestidade** (detalhes no [roadmap](ROADMAP.md) e em
[docs/target-app-parity.md](docs/target-app-parity.md)):

- **Pela contagem de recursos, estamos em ~81%** do Lightroom (recursos principais 98%), acompanhados linha a linha em
  [docs/parity-checklist.md](docs/parity-checklist.md).
- **Como substituto do Lightroom no dia a dia, estamos mais perto de 61% para o produto inteiro, ~51% para um fotógrafo profissional típico e ~65% para
  uso casual.** Ele é ótimo para JPEG/DNG e para a maioria dos raws Sony / Panasonic /
  Fujifilm / Nikon / Canon mais antigas em uma única máquina; veja [docs/raw-parity.md](docs/raw-parity.md) para a sua câmera.
- **As maiores lacunas:**
  - **calibração de cor de câmera:** raws Sony, Nikon, Panasonic, Fujifilm e Canon CR3 têm estimativas conservadoras a partir dos JPEGs da câmera, com perfis nativos para ILCA-99M2, ILCE-7CR, ILCE-7M4, X-H2S, X-T4, Nikon Z 6II, Z 8 e D5300; falta calibração medida, e outros raws ou ajustes rejeitados mantêm uma matriz neutra;
  - **raws Olympus comprimidos e variantes de CR3 não suportadas:** usam as prévias JPEG incorporadas quando existem. RAF Fujifilm com compressão sem perdas/com perdas agora decodifica os dados do sensor; [verificação e instruções para recarregar bibliotecas existentes](docs/raf-compression.md);
  - **máscaras e redução de ruído com IA:** a seleção de assunto e céu usa heurísticas clássicas;
  - **bibliotecas em rede:** uma prévia lê o cabeçalho do raw — ou, para um CR3 ou um raw TIFF cuja tag de prévia fica além dele, exatamente os intervalos que o planejador esparso indica — e só o JPEG incorporado (56,5 MB → 5,9 MB, 10 s → 1 s no compartilhamento de teste), mas a imagem *revelada* ainda precisa dos dados do sensor pela rede; veja [docs/raw-preview-reads.md](docs/raw-preview-reads.md);
  - **exibição HDR na tela, vídeo e os módulos Imprimir / Livro / Mapa do Classic.**
- **Próximos passos:** veja [as lacunas priorizadas](docs/gaps.md) e [o roadmap](docs/roadmap.md).

| Área | Status |
|---|---|
| Biblioteca: álbuns, pastas, álbuns inteligentes, pilhas (incl. empilhamento automático), cópias virtuais, classificações, sinalizadores, etiquetas, barra de filtro, busca, ordenação, grades, tira de filme | ✅ |
| Triagem: visualizações Comparar (zoom sincronizado) e Pesquisa, avanço automático, prévias instantâneas | ✅ |
| Luz, Cor, Efeitos (estilos de vinheta), Curva de Tons (+ refinar saturação, ajuste direcionado), Mixer de Cores (+ direcionado), Cor Pontual, Correção de Cor, Calibração, P&B | ✅ |
| Máscaras: pincel, linear, radial, faixa de luminância/cor, adicionar/subtrair/interseccionar | ✅ (assunto/céu com IA usam heurísticas clássicas por enquanto) |
| Corte, ferramenta de endireitar + endireitamento automático, espelhar, girar, proporções, sobreposições | ✅ |
| Perfis (Cor, Neutro, Vívido, Paisagem, Retrato, Monocromático: looks nossos), predefinições, versões, histórico, copiar/colar/sincronizar configurações | ✅ |
| Cor de câmera: arquivos DNG usam suas próprias matrizes | ✅ DNG · 🚧 perfis próprios Sony/Fujifilm; falta banco de dados de calibração medida |
| Barra de menus nativa do macOS (gerada a partir do registro de comandos), canal de controle + todo widget endereçável, capturas de interface sem tela | ✅ |
| RAW: DNG, CR2, CR3 (CRX Bayer sem perdas e C-RAW versão 0x100/0x200), ARW, NEF (sem compressão + com compressão sem perdas/com perdas, incl. com perdas após divisão), Fujifilm RAF (sem compressão + com compressão sem perdas/com perdas, Bayer + X-Trans), Panasonic RW2 / Leica RWL / Panasonic RAW (todos os formatos raw, de DMC-LX1 a DC-S1RM2), Pentax PEF, Olympus ORF (sem compressão, 12,8 bpp), Samsung SRW (sem compressão); prévias incorporadas para todos os formatos, incl. CR3 | 🚧 · outras variantes de CR3, ORF / SRW comprimidos e decodificação de NEF Nikon HE ⬜ ([paridade de raw](docs/raw-parity.md)) |
| Detalhe: nitidez, redução de ruído de luminância + cor | ✅ · Redução de Ruído com IA 🚧 (Bayer, pesos instalados pelo usuário), Super Resolução ⬜ |
| Remover / Recuperar / Clonar manchas (origem automática), Visualizar Manchas, Olhos Vermelhos e Olhos de Animais (detecção automática de pupila, brilho) | ✅ · preenchimento sensível a conteúdo, edição dos pinos de manchas 🚧 |
| Exportação: JPEG / PNG / TIFF / WebP / AVIF / DNG / original, dimensionamento, limite de tamanho de arquivo, nitidez de saída, modelos de nome, lote, política de metadados, marca d'água de texto ou imagem | ✅ |
| HDR: edição HDR com limite de headroom, versão SDR, Visualizar HDR; exportação como JPEG com gain map ISO 21496-1, AVIF PQ ou TIFF float de 32 bits | ✅ · exibição HDR ⬜ |
| Persistência da biblioteca (log de operações à prova de falhas + snapshots, compactação em segundo plano, falhas ao salvar informadas), cache de miniaturas em disco | ✅ |
| Importação: Adicionar no lugar / Copiar / Mover, modelos de renomeação e de pastas, dispositivos, detecção de duplicatas, pastas monitoradas; navegação em pastas locais | ✅ |
| Servidor MCP (sem interface ou app em execução, bibliotecas persistentes), CLI, canal de controle | ✅ |
| Arquivos XMP auxiliares (leitura/gravação, gravação automática), leitura de configurações de revelação `crs:`, arquivos de predefinição (`.lcpreset`, predefinições XMP) | ✅ |
| Óptica (distorção, vinheta, AC automática + manual, remoção de franjas, correções de lente incorporadas em arquivos DNG, dados de distorção Panasonic / Leica RW2 / RWL e Nikon Z 6II / Z 8 / Z f), Geometria (transformações, Restringir Corte), Upright (Automático/Nível/Vertical/Completo/Guiado) | ✅ · perfis de lente de câmera (nossos) ⬜ |
| Mesclagem de Fotos: HDR (alinhamento automático, remoção de fantasmas), Panorama (esférico/cilíndrico/perspectiva, deformação de limite, corte automático), Panorama HDR → DNG | ✅ |
| Pipeline em GPU (computação wgpu, exato em relação à CPU com diferença máxima de 1/255), recurso à CPU em limites / erros do dispositivo | ✅ · WebGPU no navegador 🚧 |
| IA: máscaras de segmentação, redução de ruído com IA, super resolução, rostos; vídeo | 🚧 (veja as [lacunas](docs/gaps.md)) |
| Build web (a mesma interface no navegador via WASM): biblioteca persistente em OPFS/IndexedDB, renderização em Web Worker, downloads das exportações | ✅ · WebGPU, testes no Safari/Firefox 🚧 |

<sub>✅ funciona hoje · 🚧 em andamento · ⬜ não iniciado</sub>

<br>

## Início rápido

As builds do workspace, incluindo os apps desktop, web e CLI, exigem Rust 1.95 ou mais recente.

```sh
git clone https://github.com/storytold/lightcraft && cd lightcraft
cargo run --release -p lightcraft                       # abre sua biblioteca (~/Pictures/LightCraft Library; uma nova começa com fotos de demonstração)
cargo run --release -p lightcraft -- ~/Pictures/trip    # importa suas fotos (pastas são varridas, duplicatas ignoradas)
cargo run --release -p lightcraft -- --memory           # uma sessão de demonstração descartável em memória (não grava nada)
cargo run --release -p lightcraft -- --control 7980     # com o canal de automação
cargo xtask web --serve                                 # o mesmo app no navegador: http://127.0.0.1:8080/
cargo run --release -p lightcraft-cli -- render photo.jpg -o out.jpg --set light.exposure=0.5
cargo xtask ci                                          # fmt, clippy, testes, camadas, verificações wasm
```

A CI usa por padrão informações de depuração só com tabelas de linhas e um job de build para cada 1,5 GB de RAM
disponível no início (no máximo um por CPU; 4 se a memória não puder ser lida), então uma
máquina de 8 GB com 6 GB livres compila com 4, e uma máquina ocupada com pouca memória livre
compila com menos. As threads de teste acompanham, limitadas a 4. Linkers com depuração completa, um
por CPU, esgotariam a RAM antes de qualquer teste rodar. A cobertura de GPU não muda. Configurações explícitas de
`CARGO_PROFILE_DEV_DEBUG`, `CARGO_BUILD_JOBS` e `RUST_TEST_THREADS`
substituem esses padrões. Os comandos comuns de desenvolvimento mantêm suas próprias configurações.

**Builds de release em máquinas com pouca memória:** a [#1196](https://github.com/storytold/lightcraft/issues/1196)
relata processos mortos por falta de memória no link de release no Arch/AUR em uma máquina de 16 GB quando o desktop e a CLI compilam ao mesmo tempo
com depuração completa, thin LTO e uma única unidade de codegen. Os padrões de CI acima não se aplicam ao
`cargo build --release` comum. Comece com um job; dois podem servir se houver memória suficiente:

```sh
CARGO_BUILD_JOBS=1 cargo build --release -p lightcraft -p lightcraft-cli
# Ou: CARGO_BUILD_JOBS=2 cargo build --release -p lightcraft -p lightcraft-cli
```

Se um ambiente de empacotamento ativar depuração completa ou configurações de LTO que consomem muita memória, use
substituições locais ao comando para uma build a partir do código com menos memória:

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --release -p lightcraft -p lightcraft-cli
```

Essas atribuições de shell POSIX afetam só este comando, não a configuração global do Cargo nem os
perfis de release do repositório. Desativar o LTO pode mudar o desempenho e o tamanho do binário; desativar as informações
de depuração reduz o detalhe na depuração. Isto é uma orientação de build, não uma garantia de que qualquer máquina tenha
memória suficiente. Empacotadores devem serializar builds de binários grandes e evitar depuração completa
combinada com LTO e uma única unidade de codegen em máquinas com pouca memória. Um PKGBUILD que exporta
suas próprias configurações de perfil pode substituir variáveis herdadas; ajuste a receita de empacotamento localmente ou
fale com o mantenedor dela, em vez de supor que um prefixo de ambiente no `makepkg` terá precedência.

Testes que precisam de GPU, do corpus, das fontes do craft-fonts ou de um modelo passam sem verificar nada quando
esses itens faltam (o libtest não tem status "ignorado"), então `cargo xtask ci` os lista: os testes registram um pulo
com `lightcraft_testkit::skip!`, e a execução termina com o que a máquina oferecia (sistema, CPUs, RAM, adaptadores
de GPU por backend, corpus, fontes) e cada pulo por motivo. Ele grava `target/ci/report.json` e
`target/ci/summary.md`, um bloco para colar em um PR (`--summary-md` imprime); `--hardware` também roda os
testes de GPU em todo backend que tenha um adaptador de hardware. Nada é enviado.

**Texto em chinês e japonês** precisa do repositório de fontes compartilhado, uma entrada opcional de build (as releases oficiais sempre incluem):

```sh
git clone https://github.com/storytold/craft-fonts ../craft-fonts
CRAFT_FONTS_DIR=../craft-fonts cargo run --release -p lightcraft
```

Sem ele, o LightCraft compila e roda igual, mas o texto em chinês e japonês fica sem glifos. As fontes nunca são enviadas a este
repositório — o padrão do que vai lá fica junto dele: veja o [README do craft-fonts](https://github.com/storytold/craft-fonts#readme).

**Idioma da interface:** **Editar → Idioma** (English, 简体中文, 繁體中文（台灣）, 日本語, Português (Brasil), Español, Deutsch, Русский, Français, Українська, Čeština, ქართული) ou **Configurações → Geral →
Idioma**; a escolha vale na hora e fica salva. Veja [docs/localization.md](docs/localization.md).

**Logs:** o app desktop grava o log na saída de erro padrão e em `logs/lightcraft.log` na pasta de configurações
(Linux `$XDG_CONFIG_HOME/lightcraft/logs/`, por padrão `~/.config/lightcraft/logs/`; macOS
`~/Library/Application Support/LightCraft/logs/`; Windows `%APPDATA%\LightCraft\logs\`), nunca na biblioteca.
**Modo portátil:** um arquivo chamado `portable.txt` (ou `LightCraft.portable`) ao lado do executável move a pasta de
configurações para `LightCraftData` ao lado dele. Uma
inicialização por um menu do desktop ou pela Dock não tem terminal, então anexe esse arquivo a um relato de bug (**Ajuda ▸ Abrir Pasta
de Logs** mostra no gerenciador de arquivos). Cada inicialização move o
log anterior para `lightcraft.1.log` e esse para `lightcraft.2.log`, então o log de uma execução que travou sobrevive à
próxima inicialização; o arquivo para de crescer em 16 MiB, `--version` e `--help` não gravam nada, e execuções com
`LIGHTCRAFT_NO_PREFS` registram só na saída de erro padrão. Por padrão, os crates do próprio LightCraft registram em `info` e todo o resto
em `warn`. `LIGHTCRAFT_LOG=info` ou `debug` funciona como antes (esse nível para os crates do LightCraft, avisos e
erros do resto; qualquer outro valor: só avisos e erros) e tem precedência sobre `RUST_LOG`, que, caso contrário, substitui
o padrão por diretivas no estilo env_logger, como `RUST_LOG=debug` ou `RUST_LOG=warn,lightcraft_pipeline=trace` (uma
diretiva terminada em `*` cobre todo alvo que comece com ela, como em `lightcraft*=debug`). Os panics também são registrados lá,
e continuam em `lightcraft-panics.log` na pasta temporária. O logger está em `apps/lightcraft/src/logging.rs`.

A build web precisa do target `wasm32-unknown-unknown` e da CLI `wasm-bindgen` correspondente
(`cargo xtask web` imprime o comando exato de instalação); veja [docs/web.md](docs/web.md).

O **Nix** compila o app desktop e o `lightcraft-cli` (a build Nix sempre inclui a entrada craft-fonts, então o texto
em japonês tem glifos):

```sh
nix run github:storytold/lightcraft                    # o app desktop
nix build github:storytold/lightcraft                  # → ./result/bin/{lightcraft,lightcraft-cli}
nix develop github:storytold/lightcraft                # toolchain Rust + dependências nativas + fontes
```

No NixOS, rode uma build `cargo` a partir do `nix develop`: fora dele, o app não encontra `libvulkan.so.1`, não acha GPU e
renderiza na CPU, bem mais devagar (ele avisa uma vez na inicialização). `nix run` e `nix build` configuram o caminho sozinhos.

Em uma configuração com flake (NixOS, home-manager, nix-darwin):

```nix
# flake.nix
inputs.lightcraft.url = "github:storytold/lightcraft";
# opcional: compilar com o seu próprio nixpkgs em vez do que o LightCraft fixa
# inputs.lightcraft.inputs.nixpkgs.follows = "nixpkgs";

# depois, em um módulo NixOS ou home-manager (onde `inputs` está no escopo):
nixpkgs.overlays = [ inputs.lightcraft.overlays.default ];   # disponibiliza `pkgs.lightcraft`
environment.systemPackages = [ pkgs.lightcraft ];           # home-manager: home.packages = [ pkgs.lightcraft ];
```

O `nix build` instala o mesmo arquivo desktop, ícones hicolor e metadados AppStream que o .deb/.rpm, e roda
`cargo test --workspace` na fase de verificação (pule com `pkgs.lightcraft.overrideAttrs { doCheck = false; }`).

**Teclado:** <kbd>G</kbd> grade · <kbd>D</kbd> detalhe · <kbd>E</kbd> editar · <kbd>C</kbd> corte · <kbd>M</kbd> máscaras ·
<kbd>Shift</kbd>+<kbd>P</kbd> predefinições · <kbd>\\</kbd> original · <kbd>Y</kbd> antes/depois · <kbd>Z</kbd> zoom ·
<kbd>J</kbd> recorte de tons · <kbd>⌘Z</kbd> desfazer · <kbd>⌘/</kbd> todos os atalhos.

## Como é construído

Um workspace Cargo com o motor em primeiro lugar, feito de crates pequenos e testados, com separação em camadas garantida (`cargo xtask layers`): `geom`,
`color`, `raster`, `tiff` → `raw`, `codecs`, `meta`, `develop` → `pipeline` → `catalog` → `engine` → `ui-egui`. O
frontend egui é um crate substituível; nada abaixo dele sabe que existe uma interface. `mcp` e os apps (`lightcraft`,
`lightcraft-cli`) ficam sobre o `engine`.

## Como contribuir

Humanos e agentes seguem as mesmas regras, então leia o [AGENTS.md](AGENTS.md) primeiro. A versão curta:

- **Clean-room.** Nunca leia binários da Adobe nem código GPL de raw/fotos (darktable, RawTherapee, LibRaw, rawspeed, dcraw…);
  trabalhe a partir de especificações públicas e observação de caixa-preta.
- **Nenhum recurso da Adobe, nunca:** nada de ícones, capturas de tela, predefinições, perfis, LUTs ou fontes de produtos Adobe. Toda
  imagem, ícone e fonte do repositório é original, de domínio público, Creative Commons, OFL ou com licença permissiva, e tem
  uma entrada em [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md) adicionada no mesmo commit. Novas fontes vão para o
  [storytold/craft-fonts](https://github.com/storytold/craft-fonts), não aqui.
- **Rust puro**, separação de crates garantida, tudo é um comando, e `cargo xtask ci` verde antes de todo commit
  (um id de tarefa por commit).
- **Nunca travar.** Código fora de testes retorna erros em vez de dar panic: nada de `unwrap()`, `expect()`, `panic!` ou
  `unsafe`, indexação verificada em tudo que vem de entrada, e um teste de regressão em toda correção de travamento. Detalhes em
  [AGENTS.md](AGENTS.md#never-crash-outranks-feature-work).

Dúvidas, ideias ou um bug que você quer discutir antes? Leve ao [Discord](https://discord.gg/artcraft).

<br>

## Downloads

**Novo no LightCraft?** Baixe pela [página do LightCraft no getartcraft.com](https://getartcraft.com/apps/lightcraft). É o jeito mais fácil de instalar.

**Quer uma build ou formato específico?** No GitHub, a [release mais recente](https://github.com/storytold/lightcraft/releases/latest) tem todas as builds listadas abaixo, e [todas as releases](https://github.com/storytold/lightcraft/releases) tem as versões anteriores e suas notas. `<ver>` nos nomes dos arquivos é o número da versão, e `SHA256SUMS.txt` lista um checksum para cada arquivo.

### Windows

| Build | Instalador | Portátil |
|---|---|---|
| x64 (Intel/AMD 64 bits) | `lightcraft-<ver>-windows-x64.msi` | `lightcraft-<ver>-windows-x64-portable.zip` |
| arm64 (Snapdragon e outros PCs ARM) | `lightcraft-<ver>-windows-arm64.msi` | `lightcraft-<ver>-windows-arm64-portable.zip` |
| x86 (32 bits) | `lightcraft-<ver>-windows-x86.msi` | `lightcraft-<ver>-windows-x86-portable.zip` |

Instaladores e executáveis têm assinatura de código. O instalador pergunta onde instalar (`C:\Program Files\LightCraft` por
padrão; atualizações ficam na pasta que você escolheu) e termina em uma página confirmando que o LightCraft foi instalado, com
opção de abri-lo. Para instalações sem interação: `msiexec /i lightcraft-<ver>-windows-x64.msi /qn INSTALLFOLDER="D:\Apps\LightCraft\"`.

### macOS

| Build | Arquivo | Observações |
|---|---|---|
| App, universal (Apple silicon + Intel) | `lightcraft-<ver>-macos-universal.dmg` | Assinado e notarizado |
| Ferramenta de linha de comando, universal | `lightcraft-cli-<ver>-macos-universal.zip` | Assinada e notarizada |

### Linux

| Formato | x86_64 | aarch64 (ARM64) | Observações |
|---|---|---|---|
| AppImage | `lightcraft-<ver>-linux-x86_64.AppImage` | `lightcraft-<ver>-linux-aarch64.AppImage` | Roda em qualquer lugar; atualiza-se com o [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (arquivos `.zsync`) |
| Flatpak | `lightcraft-<ver>-linux-x86_64.flatpak` | `lightcraft-<ver>-linux-aarch64.flatpak` | Em sandbox; `flatpak install --user <arquivo>` |
| Debian/Ubuntu | `lightcraft-<ver>-linux-x86_64.deb` | `lightcraft-<ver>-linux-aarch64.deb` | |
| Fedora/RHEL/openSUSE | `lightcraft-<ver>-linux-x86_64.rpm` | `lightcraft-<ver>-linux-aarch64.rpm` | |
| Tarball | `lightcraft-<ver>-linux-x86_64.tar.gz` | `lightcraft-<ver>-linux-aarch64.tar.gz` | Descompacte onde quiser |

RISC-V (riscv64): `lightcraft-<ver>-linux-riscv64.tar.gz`, só tarball (glibc 2.39 ou mais recente, por exemplo Ubuntu 24.04+).

Em um desktop Wayland, o LightCraft roda pelo XWayland quando ele está disponível, porque só o X11 dá às
janelas arrastar e soltar arquivos; defina `LIGHTCRAFT_WAYLAND=1` para usar o Wayland nativo (escala fracionada mais nítida, sem soltar arquivos).

### FreeBSD

| Build | Arquivo |
|---|---|
| x86_64 | `lightcraft-<ver>-freebsd-x86_64.tar.gz` |

### Web (WebAssembly)

| Build | Arquivo | Observações |
|---|---|---|
| Site estático | `lightcraft-web-<ver>.zip` | Roda em um navegador moderno; hospede em qualquer servidor estático |

<br>

## Os Crafting Apps

O LightCraft é um dos **Crafting Apps**: ferramentas criativas gratuitas e de código aberto da equipe
[ArtCraft](https://getartcraft.com/), cada uma escrita do zero em Rust e cada uma capaz de
funcionar sozinha.

| | App | Para que serve | Código | Saiba mais |
|:-:|---|---|---|---|
| <img src="https://raw.githubusercontent.com/storytold/photocraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.photocraft.png" alt="" width="32" height="32"> | **PhotoCraft** | Edição de imagens: camadas, máscaras, texto e arquivos PSD de verdade | [GitHub](https://github.com/storytold/photocraft) | [Site](https://getartcraft.com/apps/photocraft) |
| <img src="https://raw.githubusercontent.com/storytold/vectorcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.vectorcraft.png" alt="" width="32" height="32"> | **VectorCraft** | Ilustração vetorial | [GitHub](https://github.com/storytold/vectorcraft) | [Site](https://getartcraft.com/apps/vectorcraft) |
| <img src="https://raw.githubusercontent.com/storytold/filmcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.filmcraft.png" alt="" width="32" height="32"> | **FilmCraft** | Edição de vídeo, cor e som | [GitHub](https://github.com/storytold/filmcraft) | [Site](https://getartcraft.com/apps/filmcraft) |
| <img src="https://raw.githubusercontent.com/storytold/lightcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.lightcraft.png" alt="" width="32" height="32"> | **LightCraft** | **Biblioteca de fotos e revelação de raw · você está aqui** | [GitHub](https://github.com/storytold/lightcraft) | [Site](https://getartcraft.com/apps/lightcraft) |
| <img src="https://raw.githubusercontent.com/storytold/pdfcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.pdfcraft.png" alt="" width="32" height="32"> | **PdfCraft** | Leitura, organização e proteção de PDFs | [GitHub](https://github.com/storytold/pdfcraft) | [Site](https://getartcraft.com/apps/pdfcraft) |
| <img src="https://raw.githubusercontent.com/storytold/effectcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.effectcraft.png" alt="" width="32" height="32"> | **EffectCraft** | Motion graphics e efeitos visuais | [GitHub](https://github.com/storytold/effectcraft) | [Site](https://getartcraft.com/apps/effectcraft) |
| <img src="https://raw.githubusercontent.com/storytold/designcraft/main/assets/app-icon/hicolor/64x64/apps/ai.storyteller.designcraft.png" alt="" width="32" height="32"> | **DesignCraft** | Diagramação e publicação | [GitHub](https://github.com/storytold/designcraft) | [Site](https://getartcraft.com/apps/designcraft) |

E o próprio [**ArtCraft**](https://getartcraft.com/), nosso estúdio de imagem e vídeo com IA para artistas que querem controle de verdade.

<br>

<p align="center">
  <a href="https://discord.gg/artcraft"><img alt="Entre na comunidade ArtCraft no Discord" src="https://img.shields.io/badge/Join%20us%20on%20Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" height="40"></a>
</p>

<h3 align="center">Venha criar com a gente</h3>

<p align="center">
  Nosso Discord é onde artistas de todo tipo se encontram: gente que pinta, fotografa, desenha, edita filmes,
  faz tipografia, e gente que ainda está descobrindo o que gosta de criar. Mostre o que você está fazendo,
  peça ajuda, conte o que está quebrado ou o que você gostaria que essas ferramentas fizessem.
  Qualquer que seja seu meio e há quanto tempo você está nisso, você é bem-vindo aqui.
</p>

<p align="center">
  <a href="https://discord.gg/artcraft"><b>discord.gg/artcraft</b></a> ·
  <a href="https://getartcraft.com/">getartcraft.com</a> ·
  <a href="https://getartcraft.com/apps">Os Crafting Apps</a> ·
  <a href="https://getartcraft.com/apps/lightcraft">LightCraft</a>
</p>

<br>

## Licença e créditos

O LightCraft tem licença dupla [MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à sua escolha.
Copyright (c) 2026 ArtCraft Team e colaboradores do LightCraft. Os avisos obrigatórios estão em [NOTICE](NOTICE).

Fontes, ícones, imagens e outros recursos incluídos mantêm suas próprias licenças abertas; cada um está listado
com autor, fonte e licença em [assets/ATTRIBUTION.md](assets/ATTRIBUTION.md).

As fotografias de demonstração são obras de domínio público, usadas via Wikimedia Commons: Ansel Adams, *Os Tetons e o Rio Snake*
(1942, Arquivos Nacionais dos EUA); Dorothea Lange, *Mãe Migrante* (1936, Biblioteca do Congresso); Bill Anders / NASA,
*Earthrise* (1968); NASA, *The Blue Marble* (1972). A biblioteca de demonstração é gerada proceduralmente pelo LightCraft. Fonte da interface:
Inter (SIL OFL 1.1). As builds feitas com o [craft-fonts](https://github.com/storytold/craft-fonts) (todas as releases oficiais)
também incorporam suas fontes em chinês e japonês (Noto Sans CJK SC, BIZ UDPGothic, BIZ UDMincho, Shippori Mincho; SIL OFL 1.1), listadas no
[ATTRIBUTION.md](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md) dele. Todos os ícones são originais.

O nome, o logotipo e as marcas ArtCraft em [`docs/brand/`](docs/brand/) são marcas registradas da
ArtCraft Team e não estão cobertos por esta licença. Só podem ser usados sem modificação, e apenas como
parte deste repositório e do LightCraft, conforme [`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt).
Forks e versões modificadas devem removê-los.

<sub>Adobe, Photoshop, Illustrator, Premiere Pro, Lightroom, Acrobat, After Effects e InDesign são marcas comerciais ou registradas da Adobe Inc. nos Estados Unidos e/ou em outros países. O LightCraft é um projeto independente e de código aberto, sem afiliação, patrocínio ou endosso da Adobe Inc.; esses nomes são usados só para descrever os fluxos de trabalho com que ele é compatível.</sub>

<p align="center">
  <sub>Feito pela equipe e pela comunidade <a href="https://getartcraft.com/">ArtCraft</a>.</sub>
</p>

## Histórico de estrelas

[![Star History Chart](https://api.star-history.com/svg?repos=storytold/lightcraft&type=Date&legend=top-left)](https://www.star-history.com/?repos=storytold%2Flightcraft&type=date&legend=top-left)

Os painéis Biblioteca, Ferramentas e Predefinições podem ser reagrupados, divididos, deixados flutuando dentro da janela do app, fechados e reabertos. Ferramentas mantém o modo atual Editar/Corte/Máscaras; a visualização da foto e a tira de filme ficam juntas. Arraste o cabeçalho de um painel até uma borda de destino ou outro cabeçalho. O menu de contexto oferece Flutuar painel, Mover para grupo e Fechar painel. Os botões de painel existentes reabrem os painéis no local salvo; Redefinir Layout dos Painéis restaura o layout do app. Painéis flutuantes ficam dentro da janela atual do app.

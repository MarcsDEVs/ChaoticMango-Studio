# AMENBREAK / The Amen — estudo técnico comparativo

Data: 2026-12-04  
Escopo: engenharia reversa **estática e comportamental**, somente leitura, para planejar um plugin independente
(Mango Amen / Mango Break) integrado ao Chaotic Mango / Mango Studio.

Legenda de evidência:

- **OBS** — observado diretamente no binário, metadados, símbolos, strings, recursos ou arquivo MIDI.
- **INF** — inferido a partir de caminhos de código, nomes, fluxo de dados ou convenções; não validado em execução.
- **UNK** — não recuperado / opaco.
- **—** — não encontrado ou não aplicável.

> **Limite legal importante.** O EULA do The Amen (Mastrcode Music) proíbe expressamente
> “modify, adapt, translate, reverse engineer, decompile, disassemble or otherwise attempt to discover the source code”.
> Este estudo, portanto, **não descompila código do The Amen, não extrai samples, presets ou imagens e não tenta
> contornar licença**. Para esse alvo, o estudo ficou restrito a cabeçalhos PE, imports/exports, tabela de recursos,
> strings e ao MIDI fornecido. O AMENBREAK não traz EULA no pacote, mas é tratado como proprietário: nenhum código,
> sample, preset, fonte, imagem ou asset foi copiado. A implementação Mango deve ser clean-room, a partir de
> especificação funcional e de algoritmos públicos, com assets originais.

---

## 1. Resumo executivo

- **AMENBREAK** é um instrumento/slicer moderno em **JUCE 9.0.1**, 64-bit Linux, disponível como **standalone** e
  **VST3 3.8.0**, versão **3.1.11**, vendor **INFINITE DIGITS**. O mesmo conjunto de classes de motor/editor aparece
  nos dois formatos.
- O AMENBREAK tem **61 parâmetros automatizáveis** no layout do host, mais **1 parâmetro inteiro não automatizável**
  (`sequencerNumSteps`), além de estado extra (arquivo carregado, posições de slice, modo AMEN anterior, versão de
  estado). O layout inclui slicing, playback, time-stretch, sequenciador, MIDI, stutter, tape-stop, tunnel, break,
  decimation e presets.
- Os recursos mais distintivos do AMENBREAK são: **detecção de onsets com 7 métodos + consenso**, edição manual de
  slices, 4 modos de playback, **RubberBand R2/R3** com preservação de pitch, sequenciador interno com swing/randomize/
  reroll, **MIDI CC learn**, 8 slots de preset + 8 de CC, importação de **Renoise XRNI** e metadados **OP-1**, exportação
  MIDI e exportação de banco `_core`.
- O AMENBREAK tem **licenciamento online e telemetria**: chave `AMEN-XXXX-XXXX-XXXX-XXXX`, endpoint
  `https://amenbreakvst.com/api/verify-license/`, cache `license.json`, checagem no startup e envio de informações de
  hardware/OS/formato/versão. Os recursos pagos declarados são **stereo playback, pitch-preserved stretch, braindance
  e decimation**; a navegação de arquivos por “tunneling” também aparece condicionada a licença.
- **The Amen** é um **VST2 32-bit Windows** de **2014-08-28**, construído no **SynthEdit** (runtime MFC/VSTGUI),
  DLL PE32 i386 de 15.963.648 bytes. Exporta apenas `main`; o nome interno do módulo é `se_vst.dll`. Não importa
  bibliotecas de rede.
- O The Amen contém um recurso opaco **SE1/165/0 de 11.887.455 bytes** (74,5% do DLL), sem assinaturas RIFF/WAV/PNG
  legíveis; **INF**: aparenta ser o patch SynthEdit empacotado. **Não foi decodificado** e nenhum sample foi extraído.
- O MIDI `Amen Break.mid` é **format 0, 96 PPQ, 120 BPM, 4/4, 1 track, 46 notas cromáticas 36–81**, cada uma uma vez,
  velocities 64, durações de 24 ou 48 ticks, 1.536 ticks = 4 compassos. Isso é consistente com um mapa **1 nota = 1
  slice**, começando em C2 (36) — a mesma base usada na exportação MIDI do AMENBREAK (**36 + índice do slice**,
  velocity 100, nota limitada a 127).
- **O que é comum aos dois**: sample playback por slices, disparo por notas cromáticas, relação com BPM/padrão e
  workflow “carregar break → cortar → mapear → tocar”.
- **O que deve ficar separado**: o provável sample/banco embutido do The Amen, o VST2 32-bit legado, o license/telemetry do
  AMENBREAK, seus presets/imagens/fontes e formatos proprietários. **O que deve ser unificado**: um único motor/editor
  Mango com modo “Studio” (AMENBREAK-like) e modo “Classic” (The Amen-like), usando áudio fornecido pelo usuário ou um
  break original.
- Já existe um esqueleto **`plugins/mango-amen`** no Mango Studio, registrado em `os-app` e no bundle, com 4 macros,
  grid de 32 passos e slicing auto/equal. Ele **não** tem time-stretch, entrada MIDI, modos de playback, edição manual
  de slices, presets/exportação. É um ponto de partida, não o produto final.
- Recomendação de UI: **manter a UI nativa Mango** (`os-ui` + `os-plugkit`), como já decidido em
  `mango-studio/docs/DECISIONS.md` §5 e implementado no editor atual. **Não implementar React** nesta tarefa; se React
  for exigido no futuro, isolá-lo em um companion/preset browser opcional, nunca no editor do plugin.

---

## 2. Escopo, método e limites

### 2.1 O que foi feito

- `file`, `sha256sum`, `readelf -h/-S/-d/-n/-p`, `ldd`, `nm -C`, `objdump -d -C`, `strings -a`, `od`.
- Bundle VST3: listagem de arquivos e leitura de `Contents/Resources/moduleinfo.json`.
- PE: parser próprio em Python para DOS/NT headers, seções, imports, exports, resource tree, VS_VERSIONINFO e
  data directories.
- MIDI: parser próprio em Python (VLQ, running status, meta eventos, note on/off).
- ELF: leitura de `.rodata` e desmontagem de `AmenbreakAudioProcessor::createParameterLayout`, `processBlock`,
  `generateMidiSequenceFile`, `PresetManager::getPresetFile`, `CCPresetManager::getPresetFile`,
  `LicenseManager::validateLicenseOnline`.
- Nenhum binário foi executado; nenhuma rede foi usada; nenhuma licença foi tentada; nenhum sample foi extraído.

### 2.2 Limitações

- O patch SynthEdit do The Amen é opaco; não há como afirmar com certeza quais controles, samples, envelopes ou efeitos
  o patch usa sem decodificá-lo. As conclusões sobre o The Amen são marcadas **INF/UNK**.
- O AMENBREAK tem símbolos, mas não foi executado. Sem áudio de teste e host, não foi possível medir latência, CPU,
  qualidade do stretch, comportamento exato dos modos AMEN 1–16 ou do randomizador BREAK.
- O papel exato do parâmetro `rate` e de algumas unidades (stretch rate, stutter rate, crossfade) não está rotulado no
  binário; onde não há evidência, o relatório marca **INF**.
- O README do AMENBREAK fala em “mixer”, mas o layout de parâmetros não mostra mixer por slice; a afirmação não foi
  tratada como fato.
- O EULA do The Amen proíbe engenharia reversa; a análise foi limitada a metadados e strings. Não há autorização
  implícita para copiar comportamento protegido, sample ou interface. Consulte apoio jurídico antes de distribuir.

---

## 3. Identificação dos artefatos

### 3.1 Tabela de identificação

| Artefato | Caminho | Tamanho | Formato / arquitetura | Toolkit / API | Versão | SHA-256 |
|---|---|---:|---|---|---|---|
| AMENBREAK standalone | `Plugins/AMENBREAK-Linux-Standalone/AMENBREAK` | 20.174.000 B | ELF64 PIE, x86-64, GNU/Linux 3.2+, not stripped | JUCE 9.0.1; app standalone; ALSA | 3.1.11 (strings) | `074b38a3…c9809` |
| AMENBREAK VST3 | `Plugins/AMENBREAK-Linux-VST3/AMENBREAK.vst3/Contents/x86_64-linux/AMENBREAK.so` | 19.983.592 B | ELF64 shared object, x86-64 | JUCE 9.0.1; VST3 SDK 3.8.0 | 3.1.11 (`moduleinfo.json`) | `f33807ce…877f90` |
| The Amen | `Plugins/DB-Force_The_Amen-1.21/The Amen.dll` | 15.963.648 B | PE32 DLL, Intel i386, 5 seções | SynthEdit / MFC / VSTGUI; VST2 | 1.21 (pasta); VS_VERSIONINFO 1.0.0.1 | `cac14a14…f2a841` |
| Amen Break.mid | `Plugins/DB-Force_The_Amen-1.21/Amen Break.mid` | 429 B | SMF format 0, 96 PPQ | MIDI 1.0 | — | `53961ee5…cabdd2` |
| Ícone standalone | `Plugins/AMENBREAK-Linux-Standalone/amenbreak.png` | 15.603 B | PNG 1080×1080, 8-bit RGB | asset de ícone | — | `2fe73d9a…b72` |

Hashes completos no apêndice §11.3.

### 3.2 AMENBREAK — detalhes observados

- **ELF**: `ELF 64-bit LSB pie executable`, `x86-64`, `SYSV`, interpreter `/lib64/ld-linux-x86-64.so.2`,
  BuildID `dde6dfee4b4455f16c84f99b2a0069c79cbfdf1a`, `not stripped`.
- **Compiler**: `.comment` = `GCC: (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0`.
- **JUCE**: string `JUCE v9.0.1`; classes `juce::AudioProcessorValueTreeState`, `juce::AudioDeviceSelectorComponent`,
  `juce::MidiFile`, `juce::AlsaMidiHelpers`, `juce::FileChooser`, `juce::LookAndFeel_V4`, etc.
- **VST3**: `moduleinfo.json`:
  - `Name`: `AMENBREAK`; `Version`: `3.1.11`; `Vendor`: `INFINITE DIGITS`; URL/E-mail vazios.
  - `SDKVersion`: `VST 3.8.0`; categoria `Audio Module Class`; subcategorias `Instrument`, `Synth`; class flags 2;
    cardinality `2147483647`.
  - CIDs: componente `ABCDEF019182FAEB494E4644414D454E`; controller `ABCDEF011234ABCD494E4644414D454E`.
  - `Contents/Resources` contém somente `moduleinfo.json` (1.062 B); **não há samples/presets factory no bundle**.
- **Dependências dinâmicas**:
  - Standalone: `libcurl.so.4`, `libasound.so.2`, `libfontconfig.so.1`, `libfreetype.so.6`,
    `libstdc++.so.6`, `libm.so.6`, `libgcc_s.so.1`, `libc.so.6` (+ transitivas de curl/fontconfig: nghttp2/3, ssl,
    crypto, ldap, krb5, png, etc.).
  - VST3: as mesmas, **sem `libasound`** (áudio/MIDI vêm do host).
  - `libcurl` é usado por `LicenseManager::performHttpRequest` / `validateLicenseOnline`; não é dependência de DSP.
- **Bibliotecas embutidas/estáticas**: RubberBand (R2/R3, formant shift), FLAC 1.5.0 (`reference libFLAC 1.5.0
  20250211`), Ogg/Vorbis, decoder MP3, PNG/JPEG/GIF (JUCE), fontes Monaspace Krypton (SIL OFL) e material de fonte
  Graffiti (EULA própria — não copiar).
- **Símbolos**: ~19.750 símbolos definidos; classes principais:
  `AmenbreakAudioProcessor`, `AmenbreakAudioProcessorEditor`, `BufferLoopPlayer`, `WaveformDisplay`,
  `AutoSliceThread`, `SlicePersistence`, `PresetManager`, `CCPresetManager`, `CCLearnManager`, `LicenseManager`,
  `LicenseDialog`, `OptionsDialog`, `MidiDragButton`, `MainKnobLookAndFeel`, `FilmStripLookAndFeel`,
  `Onsets::SliceAnalyzer`, `RubberBand::R2Stretcher`, `RubberBand::R3Stretcher`, `amen::core` (exportação).
- **Standalone**: README diz “linux standalone”, com drag de áudio, step sequencer, stretch/pitch e “mixer”; `.desktop`
  chama `./AMENBREAK`, ícone `amenbreak.png`, categoria `AudioVideo;Audio`.
- **Data declarada**: README “december 3, 2025”; versão 3.1.11.

### 3.3 The Amen — detalhes observados

- **PE**: `PE32 executable for MS Windows 6.00 (DLL), Intel i386, 5 sections`.
  - `e_lfanew` `0x110`; machine `0x14c`; timestamp `0x53feb5b0` = **2014-08-28 04:53:04 UTC**; optional header
    magic `0x10b`; linker 12.0; image base `0x10000000`; subsystem 3 (Windows CUI); DLL characteristics `0x140`
    (dynamic base, NX compatible); entry point `0x24f4a3`.
  - Seções: `.text` VA `0x1000`, vsize `0x2d120c`; `.rdata` VA `0x2d3000`, vsize `0xb6432`; `.data` VA `0x38a000`,
    vsize `0x18624`; `.rsrc` VA `0x3a3000`, vsize `0xb67cb0`; `.reloc` VA `0xf0b000`, vsize `0x3a70c`.
- **Export table**: 1 função, `main`, ordinal 0, RVA `0xf1af0`; nome interno da DLL `se_vst.dll`. É o entry point
  VST2 clássico do SynthEdit.
- **Imports** (15 DLLs, nenhuma de rede): `WINMM.dll`, `KERNEL32.dll`, `USER32.dll`, `GDI32.dll`, `MSIMG32.dll`,
  `COMDLG32.dll`, `WINSPOOL.DRV`, `ADVAPI32.dll`, `SHELL32.dll`, `COMCTL32.dll`, `SHLWAPI.dll`, `UxTheme.dll`,
  `ole32.dll`, `OLEAUT32.dll`, `IMM32.dll`.
  - `WINMM` importa `PlaySoundW`, `sndPlaySoundW`, `timeGetTime`, `mmioOpenW`, `mmioRead`, `mmioSeek`, `mmioClose`,
    `mmioDescend`, `mmioAscend`, `mmioGetInfo` — I/O de WAV/sample e timing.
  - Não há `WS2_32`, `WININET`, `URLMON`, `WINHTTP` ou equivalente: **nenhuma telemetria/licença online observada**.
- **VS_VERSIONINFO** (genérico do wrapper SynthEdit): `FileDescription` “VST Plugin”, `FileVersion` “1, 0, 0, 1”,
  `InternalName` “VST”, `ProductName` “VST”, `LegalCopyright` “Copyright © 2011”, `ProductVersion` “1, 0, 0, 1”.
  Não há nome “The Amen” nos metadados; o nome vem da pasta/EULA.
- **Recursos**:
  - `SE1/165/0`: **11.887.455 B**, RVA `0x3a3c48`, offset de arquivo `0x397c48`; é o recurso dominante.
    Cabeçalho `03 d8 01 83 58 00 83 00 ff 7c 82 83…`; entropia ≈ 6,435; não há assinaturas `RIFF`, `WAVE`, `fLaC`,
    `OggS`, `ID3`, `PNG` ou `<?xml` no blob. **INF**: aparenta ser um patch SynthEdit empacotado/opaco; **não foi
    decodificado**.
  - Tipos: 3 bitmaps (3 entradas), 25 ícones (type 3), 4 diálogos (type 5), 21 slots de string table (type 6, vazios),
    5 group icons (type 14), 1 versão (type 16), 1 manifest (type 24).
  - Não há WAV/FLAC/OGG/MP3 legíveis no `.rsrc`; os 25 ícones são dados de ícone (type 3), não samples. O blob SE1
    não contém assinaturas de áudio/PNG; qualquer áudio/imagem do patch está dentro dele ou em formato próprio.
- **Toolkit**: SynthEdit 1.x, MFC, VSTGUI; classes RTTI como `CSynthEditAppVST`, `CSynthEditDocVST`,
  `SeVst`, `SeGuiVstGuiBase`, `Ctl_SamplePlay2`, `Ctl_WaveShape`, `Ctl_Env_Edit`, `ug_sample_player2`,
  `ug_wave_player`, `ug_midi_automator`, `ug_filter_biquad`, `ug_delay`, etc. A presença dessas classes é do runtime
  SynthEdit; **não prova** que todas estejam no patch.
- **EULA**: `End User License Agreement.rtf`, “DB-Force The Amen”, copyright Mastrcode Music. Permite uso gratuito
  privado/comercial e compartilhamento; proíbe vender/alugar/sublicenciar e proíbe modificar, adaptar, traduzir,
  fazer engenharia reversa, descompilar ou desmontar. Sem garantia. Ver §5.4.

### 3.4 Amen Break.mid — análise

- `MThd`: format 0, 1 track, division 96 PPQ.
- Meta: track name `Amen Break.mid`; 4/4; tempo 500.000 µs/quarter = **120 BPM**; 1.536 ticks = 4 compassos.
- 46 notas, uma por semitom, **36..81** (C2..A5), cada uma uma vez; canal 0; velocity 64; sem CC, pitch bend ou
  mudança de tempo.
- Durações: 24 ticks (semicolcheia) em 28 notas; 48 ticks (colcheia) em 18 notas; padrão rítmico de 4 compassos.
- **INF**: o arquivo parece um demo de mapa cromático de slices: nota 36 = slice 0, 37 = slice 1, …, 81 = slice 45.
  É a evidência comportamental mais forte do The Amen; não foi copiado para o Mango.

---

## 4. AMENBREAK — funcionalidades e engenharia

### 4.1 Arquitetura interna observada

- **Processor/editor JUCE**: `AmenbreakAudioProcessor` + `AmenbreakAudioProcessorEditor`; estado em
  `juce::AudioProcessorValueTreeState`; editor com `SliderAttachment`/`ButtonAttachment`/`ComboBoxAttachment`.
- **Player**: `BufferLoopPlayer` com `PlayHead`, `SliceInfo`, `triggerSlice`, `advanceSequencerStep`,
  `setSequencerSequence`, `setSequencerEnabled`, `setTimestretchEnabled`, `smoothSwapToNewBuffer`,
  `getEffectiveCrossfadeSamples`, `computeBraindancePanForNewHead`, `advanceVirtualCursor`.
  - O player mantém playheads por slice, crossfade e troca suave de buffer; isso evita cliques ao recarregar/trocar
    sample e ao editar slices.
- **Slicing**: `AutoSliceThread` (fora da audio thread) + `Onsets::SliceAnalyzer` + `WaveformDisplay` +
  `SlicePersistence`.
- **Stretch**: `RubberBand::R2Stretcher` / `R3Stretcher`; `PitchPreserveThread`; `calculateIncrements`;
  `configure, realtime/offline: pitch scale and channels`; `StretchCalculator`.
- **Presets/CC**: `PresetManager`, `CCPresetManager`, `CCLearnManager`; XML.
- **Licença**: `LicenseManager`, `LicenseDialog`, `OptionsDialog`; libcurl.
- **Export**: `amen::core` (`AudioData`, `ExportRequest`, `ExportError`, `buildInfoPayload`) + `ExportThread`;
  `MidiDragButton` + `generateMidiSequenceFile`.

### 4.2 Slicing e detecção de transientes

**OBS**:

- Modos de fatiamento: **AUTO** (detecção de transientes), **EVEN** (divisões iguais) e edição manual.
- Instruções de UI:
  - “Add slice markers with secondary click on the waveform.”
  - “Remove slice markers by double clicking a slice marker.”
  - “Automatically detect and slice audio based on transients.”
  - “Divide audio into equal-sized slices.”
  - “A maximum of 255 slices is supported.”
  - “Each slice start must be less than stop”; “Slice positions must be normalized [0,1]”.
- Métodos de onset no seletor `METHOD`:
  1. HFC (High Frequency Content)
  2. ENERGY
  3. COMPLEX DOMAIN
  4. WEIGHTED PHASE
  5. SPECTRAL DIFFERENCE
  6. MODIFIED KULLBACK-LIEBLER
  7. SPECTRAL FLUX
  8. CONSENSUS (ALL METHODS)
- Ajustes de onset: `OPTIMIZE ONSET POSITIONS`, `OPTIMIZE WINDOW (MS)`, `MIN CONSENSUS CLUSTER SIZE`,
  `USE MINIMUM SPACING FILTER`, `MINIMUM SPACING (MS)`.
- Estado de onset (`OnsetSettings`): `optimize`, `optimizeWindowMs`, `consensusCluster`, `useMinimumSpacing`,
  `minimumSpacingMs`.
- `numSlices` 1..128, default 16 (parâmetro); o estado interno aceita até 255 slices.
- `SlicePersistence`: calcula hash do arquivo, salva estado de slices em `AMENBREAK_SLICE_DIR`, com timer de
  salvamento; `SavedState`.
- `AutoSliceThread` roda a análise fora da thread de áudio; `FilePreloadThread` pré-carrega o próximo arquivo.

**INF**:

- Os 7 métodos são funções clássicas de onset detection (MIR); a implementação pode ser refeita de forma independente
  a partir de literatura pública, sem copiar código.
- O modo CONSENSUS combina os detectores e usa `consensusCluster`/`minimumSpacing` para filtrar; a fórmula exata não foi
  recuperada.
- O AMENBREAK mantém slices por arquivo (hash) fora do projeto; isso é conveniente, mas cria estado global. O Mango deve
  armazenar slices no estado do projeto (com hash para relink), não depender de cache global.

### 4.3 Playback, time-stretch e efeitos

**OBS**:

- Modos de playback (`playbackMode`, default 2 = Looping):
  - `Oneshot Slice`
  - `Oneshot Sample`
  - `Looping`
  - `Pingpong`
- `reverse` (global), `numSlices`, `crossfade` 0–5000 (ms, INF), `outputVolume` −100..+24 dB,
  `outputStereo` (pago), `rate` 0.1–4.0 (papel exato UNK; provável velocidade de reprodução/varispeed).
- Time-stretch:
  - `sourceBPM` 20–300, default 120; `targetBPM` 20–300, default 175.
  - `stretch` 1–100, default 50; `stretchRate` 1–1000, default 30.
  - `timestretchEnabled` bool, default false; `pitchPreserve` bool, default false (pago; “Requires a license. When set
    to PRESERVING you can sync tempo without shifting pitch.”).
  - `timestretchBraindance` 0–100, default 0 (pago); RubberBand R2/R3, formant shift; modo realtime/offline.
- Stutter:
  - `stutterEnabled` bool (default false); `stutterTimes` int 1–64 default 4; `stutterRate` 0.25–32 default 4;
  - `stutterVolStart`/`End` −60..+6 dB default 0; `stutterPitchStart`/`End` −24..+24 st default 0;
  - `stutterXfadeMs` 1–2000 default 3; `stutterBraindance` 0–100 default 0 (pago).
  - `kStutterRates` (tabela de rates) + parâmetro contínuo.
- Tape stop: `tapeStopEnabled` bool default false; `tapeStopOnTime`/`OffTime` 10–4000 ms default 300.
- Tunnel: `tunnelEnabled` bool default false; `tunnelDistance` 1–32 default 1; `tunnelDurationMs` 100–4000 default
  1000; `TunnelTimer`, `beginTunnel`/`endTunnel`; “Requires a license to unlock tunneling file navigation.”
- Decimation: `decimation` int 0–20 default 0 (pago; “Requires a license to enable decimation.”).
- Braindance: `timestretchBraindance`/`stutterBraindance` 0–100 (pago); `computeBraindancePanForNewHead`,
  `resetPanIfBraindanceInactive`.
- Reverse: `reverse` bool; “Enable reverse playback.”
- **Não foram observados** parâmetros de filtro, EQ, reverb, delay, chorus ou compressor. O “BREAK” é um macro de
  performance que escolhe efeitos aleatórios; não é um filtro clássico. Se houver filtro interno, ele não é exposto
  como parâmetro.

**INF**:

- `stutterRate` provavelmente é uma taxa/divisão de repetição (Hz ou múltiplo de 1/8); `stretchRate` provavelmente é
  uma taxa de aplicação/velocidade do stretch, não o ratio de BPM. As unidades não estão rotuladas.
- `crossfade` é tratado como ms por causa de `getEffectiveCrossfadeSamples` e do intervalo 0–5000; confirmar em teste.
- O “tunnel” pode saltar posição dentro do sample e/ou trocar de arquivo; a parte de navegação de arquivos é
  explicitamente licenciada.

### 4.4 Sequenciador, AMEN e MIDI

**OBS**:

- `sequencerEnabled` bool default false; `sequencerNumSteps` inteiro **não automatizável**, aparente 8..128 default 8;
  `sequencerStepDuration` 0.25..16 (x 1/8), default 1.0; `sequencerSwing` 0..100%, default 0.
- `sequencerRandomize` bool default false; `sequencerWithReplacement` bool default false;
  `sequencerRerollBeats` int 1..64 default 8.
- `dawSequencing` escolha `[INTERNAL, MIDI ONLY]`, default INTERNAL.
- `midiSequencing` escolha `[NOTE ON + OFF, NOTE ON ONLY, MIDI CLOCK]`, default NOTE ON + OFF.
- `midiInputChannel` escolha `[OMNI, 1..16]`, default OMNI.
- `amenKnobMode` escolha com 18 itens: `Straight`, `1`..`16`, `Re-rolling`; default `Straight`.
- `amenTrigger` bool default false; `breakTrigger` bool default false; `amenPreviousMode` no estado.
- `setAmenMode(int, bool)`, `regenerateAmenSequence()`, `AMEN REROLL`.
- **MIDI export** (`generateMidiSequenceFile`, endereço `0x102560`):
  - Base note **36** (0x24) e velocity **100** (0x64), lidos de `0x638f40`.
  - Nota = 36 + índice do slice; clamp para 0..127 (índices acima de 91 saturam em 127, colidindo: 36+91=127).
  - Duração derivada do step/tempo; `juce::MidiFile`; nome `amenbreak_sequence.mid`; `MidiDragButton` permite arrastar
    o clip MIDI para a DAW.
- **MIDI CC learn**: `CCLearnManager` com `control`, `ccMappings`, `CCMappings`; UI “MIDI CC MAPPINGS”, separada em
  “KNOBS & SLIDERS” e “BUTTONS & TOGGLES”; “CLEAR ALL MAPPINGS”; presets CC em `cc_preset_<n>.xml`.
- **AMEN**: o knob não é um macro contínuo; é um seletor de modo/sequência (Straight, 1–16, Re-rolling). O botão
  `AMEN REROLL` regenera a ordem. `amenTrigger` permite disparo por MIDI/automação.
- **BREAK**: `breakAmount` 0–100; `breakTrigger`; as permissões `breakAllowReverse`, `breakAllowStutter`,
  `breakAllowTimestretch`, `breakAllowTapestop`, `breakAllowJump`, `breakAllowBraindance`, `breakAllowDecimation`,
  `breakAllowTunnel`, `breakAllowReroll`; probabilidades e durações:
  - `breakReverseProbability` 0..1 default 0.25; `breakStutterProbability` 0.5; `breakStretchProbability` 0.35.
  - `breakReverseDurationMin/Max` 100..3000 ms default 250/1000.
  - `breakStutterStepsMin/Max` 4..16 default 4/8.
  - `breakStretchDurationMin/Max` 100..3000 ms default 300/1200.
  - Defaults de `breakAllow*`: reverse/stutter/timestretch/tapestop/jump/reroll/braindance = true; decimation/tunnel =
    false. `breakAllowDecimation`/`breakAllowTunnel` são os gates pagos/licenciados; `breakAllowBraindance` é true, mas
    os knobs de braindance são pagos.

**INF**:

- `sequencerNumSteps` 8..128/default 8 é inferido da construção customizada `NonAutomatableIntParameter`; o valor é
  usado como contagem de passos do grid. Confirmar em runtime antes de fixar a UI.
- Os 16 modos AMEN são variações de ordem/estratégia de slices; a lógica exata não foi recuperada. O Mango deve criar
  suas próprias variações determinísticas, sem copiar padrões.
- O `breakAmount` provavelmente escala a probabilidade/intensidade agregada dos efeitos permitidos; os nomes
  `*Probability`/`*Duration` sustentam isso, mas a fórmula exata é UNK.
- O mapa MIDI de entrada é inferido como 36 + índice; a exportação usa exatamente essa base, e o MIDI do The Amen usa
  a mesma faixa 36..81.

### 4.5 Presets, estado e arquivos

**OBS**:

- Estado do host: XML sob `AmenbreakParams`; nós `PARAM` (APVTS); propriedades `loadedFile`, `slicePositions`,
  `amenPreviousMode`, `stateFormatVersion`.
- Presets principais: `preset_<n>.xml`; CC presets: `cc_preset_<n>.xml`; **8 slots** (loop 1..8 no editor;
  `PresetManager::getPresetFile` e `CCPresetManager::getPresetFile`).
- Diretórios configuráveis: `AMENBREAK_PRESET_DIR`, `AMENBREAK_CC_PRESET_DIR`, `AMENBREAK_SLICE_DIR`,
  `AMENBREAK_SETTINGS_DIR`; `presets`, `cc_presets`, `cc_preset_`.
- `activePreset`, `activeCCPreset`, `presetIndex`, `INSTANCE_PRESETS`, `MAIN_PRESETS`, `CC_PRESETS`,
  `CC_PRESET_SLOT`; `PRESET`, `INITIALIZE PRESET`.
- Standalone: `.settings`, `license.json`; `Save current state`, `Load a saved state`, `Reset to default state`.
- `SlicePersistence`: hash do arquivo + `SavedState` + timer; `slicePositions` normalizados [0,1]; máximo 255.
- `stateFormatVersion` permite migração; `amenPreviousMode` restaura o modo AMEN.

**INF**:

- O XML de preset é específico do AMENBREAK; não copiar. O Mango deve usar schema próprio, versionado.
- O cache global de slices é um detalhe de UX do original; o Mango deve preferir estado no projeto, com hash para
  relink e cache opcional.

### 4.6 Formatos de áudio, importação e exportação

**OBS**:

- Formatos de entrada no file chooser: `*.wav;*.mp3;*.aiff;*.flac;*.ogg;*.xrni`.
- WAV: cue points e `acid` (tempo/beats) no estilo JUCE/lemon-slicer; `AIFF`, `FLAC`, `Ogg Vorbis`, `MP3`.
- **Renoise XRNI**: ZIP com `Instrument.xml` + samples; erros observados:
  “Failed to open as ZIP archive”, “Instrument.xml not found in archive”, “Could not find <Samples> section in XML”,
  “Could not find </Samples> end tag”, “Not enough slice markers (need at least 2)”, “Could not decode audio sample”.
- **OP-1**: metadados JSON embutidos no arquivo de áudio; `OP1State` com `drum_version`, `octave`, `pitch`,
  `playmode`, `volume`; erros “File too small to contain OP1 metadata”, “Could not find OP1 JSON start/end”.
- **Export `_core` bank**: `Export to _core bank format (.wav + .wav.info x2)`; arquivos `.0.wav`, `.0.wav.info`,
  `.1.wav`, `.1.wav.info`, `.source.wav`; `outputBankFolder is required`; `amen::core::buildInfoPayload`,
  `AudioData`, `ExportError`; `ExportThread`.
- **MIDI**: `amenbreak_sequence.mid`, export via drag; base 36, velocity 100, clamp 127.
- **Presets**: `preset_<n>.xml` / `cc_preset_<n>.xml`.
- **Licença**: `license.json`; endpoint `https://amenbreakvst.com/api/verify-license/`.

**INF**:

- O `_core` é um formato de banco externo (do ecossistema Infinite Digits/“core”); não é um preset Mango. O Mango deve
  começar com WAV/MIDI e, se necessário, definir um formato próprio; não clonar o `_core`.
- O OP-1 import é um diferencial de interoperabilidade; pode ficar para v1.1.
- O XRNI é útil para usuários Renoise; implementar depois do núcleo.

### 4.7 UI, telas e fluxo de trabalho

**OBS** (strings, classes e nomes de controles):

- **Main editor**: waveform display, slice markers, drop de áudio, `LOAD`, `AUTO`, `EVEN`, `SLICES`, `START/STOP`,
  `LISTEN`, `PRESET`, `AMEN REROLL`, botão de export MIDI, indicadores `PROCESSING...`, `STRETCHING!`, `STUTTERING!`,
  `TAPESTOPPING!`, `TUNNELING!`, `REVERSING!`, `CAREFUL!`.
- **Controles principais**: `AMEN` knob, `BREAK` knob, `PITCH PRESERVE`, `STRETCH!`, `STUTTER!`, `TAPESTOP!`,
  `TUNNEL!`, `REVERSE!`; dials `STRETCH RATE`, `STUTTER RATE`, `ON TIME`, `OFF TIME`, `XFADE`, `STRETCH`, `STUTTER`,
  `STUTTER VOL START/END`, `STUTTER PITCH START/END`, `STUTTER X-FADE`, `STUTTER BRAINDANCE`, `TIMESTRETCH
  BRAINDANCE`, `VOLUME`, `SEQUENCER SWING`, `TUNNEL DURATION`, `TUNNEL DISTANCE`, `NUM SLICES`.
- **Playback mode**: `ONESHOT SLICE`, `ONESHOT SAMPLE`, `LOOPING`, `PINGPONG`; `START`, `REVERSE!`.
- **Sequencer**: `STEPS`, `STEP DURATION (x 1/8)`, `REROLL BEATS`, `SEQUENCER WITH REPLACEMENT`,
  `DAW SEQUENCING`, `INTERNAL`, `MIDI ONLY`, `MIDI MODE`, `NOTE ON + OFF`, `NOTE ON ONLY`, `MIDI CLOCK`,
  `MIDI INPUT CHANNEL`, `OMNI`.
- **Onset detection**: `METHOD`, 7 métodos + `CONSENSUS (ALL METHODS)`, `OPTIMIZE ONSET POSITIONS`,
  `OPTIMIZE WINDOW (MS)`, `MIN CONSENSUS CLUSTER SIZE`, `USE MINIMUM SPACING FILTER`, `MINIMUM SPACING (MS)`.
- **Break settings**: `ALLOW REVERSE`, `ALLOW STUTTER`, `ALLOW TIMESTRETCH`, `ALLOW TAPESTOP`, `ALLOW JUMP`,
  `ALLOW BRAINDANCE`, `ALLOW DECIMATION`, `ALLOW TUNNEL`, `ALLOW REROLL`.
- **Stutter settings**: os parâmetros de §4.3; **Sequencer settings**: os parâmetros de §4.4.
- **MIDI CC mappings**: `KNOBS & SLIDERS`, `BUTTONS & TOGGLES`, `CLEAR ALL MAPPINGS`.
- **Options**: `Audio/MIDI Settings...`, `Save current state...`, `Load a saved state...`,
  `Reset to default state`, `DISABLE TOOLTIPS`, `License Key`, `Validate`, `Buy License`, `Close`.
- **File navigator**: `FILE NAVIGATOR`, `Load previous file`, `Load next file`, `Scrub through audio files`,
  `Toggle between simplified and advanced interface`.
- **Licença/gates**: `UNLOCK DECIMATION`, `STEREO OUTPUT`, `UNLOCK STEREO AND PRESERVE`, `UNLOCK BRAINDANCE`,
  “Requires a license to unlock tunneling file navigation.”
- **Presets**: 8 slots, `INITIALIZE PRESET`, `CLEAR ALL MAPPINGS`.
- **Mouse**: secondary click adiciona slice; double click remove; drag no waveform; wheel zoom/scroll; drag/drop de
  arquivos (`filesDropped`, `isInterestedInFileDrag`).
- **Keyboard**: `keyPressed` existe; o mapa exato de atalhos não foi recuperado (strings de teclas são do JUCE).
- **Simplified vs advanced**: o editor alterna entre interface simplificada e avançada (`setMainUIComponentsVisible`).

**INF**:

- O fluxo principal é: carregar sample → AUTO/EVEN → ajustar slices → escolher playback/BPM/stretch → montar
  sequência/AMEN → tocar/performar com BREAK/STUTTER/TAPESTOP/TUNNEL → salvar preset/exportar MIDI/banco.
- O README menciona “mixer”, mas a evidência estática mostra apenas `outputVolume` master e rampas de volume do
  stutter; não há parâmetros de mixer por slice. O “mixer” do README pode ser texto genérico ou um painel não
  automatizável; não projetar um mixer multi-slice só com base nessa frase.

### 4.8 Licenciamento e telemetria

**OBS**:

- `LicenseManager` + `LicenseDialog`; chave no formato `AMEN-XXXX-XXXX-XXXX-XXXX`.
- Endpoint: `https://amenbreakvst.com/api/verify-license/`; `POST` com
  `Content-Type: application/x-www-form-urlencoded`; campos observados: `key`, `hardware_chars`, `release_type`,
  `os`, `format`, `version`, `body_len`, `headers`, `body`.
- Resposta esperada: JSON com `valid` booleano e `state`; mensagens “Server accepted an empty license key”,
  “Server responded with valid=false”, “Server rejected license:”, “No response from server (status …)”,
  “License validation unavailable.”.
- Cache: `license.json`; no startup:
  - “Startup license check: sending telemetry”
  - “Startup telemetry sent (no license).”
  - “Startup license check unavailable; keeping cached license.”
  - “Startup telemetry unavailable; no cached license.”
  - “Startup license check rejected cached key; license removed.”
- Telemetria de hardware: strings `hardware_info=`, `cpu MHz`, `cpu cores`, `physical id`, `flags`, `memory`,
  `release`, `processor`, `os_type`, `plugin_format`, `plugin_version`, `release_type`, `key`, `hardware_chars`.
- Recursos pagos declarados: “stereo playback, pitch-preserved stretch, braindance and decimation effects”; “Also will
  skip this startup screen.” “Requires a license to unlock tunneling file navigation.”
- MuseHub: “Log in to MuseHub and authorize”, `https://www.musehub.com/plugin/amenbreak-vst`.
- **Não copiar, não reproduzir, não contornar.** O Mango Amen deve ser 100% offline e sem telemetria.

### 4.9 Parâmetros observáveis

Os 61 parâmetros abaixo foram recuperados da desmontagem de `createParameterLayout` (`0x623f30`). As faixas/defaults
são **OBS**; unidades e papéis marcados **INF** quando não rotulados. O layout tem ainda `sequencerNumSteps`
(não automatizável, aparente 8..128/default 8).

#### 4.9.1 Global, sample e playback

| ID | Label | Faixa | Default | Notas |
|---|---|---|---:|---|
| `rate` | Rate | 0.1..4.0, step 0.01 | 1.0 | Papel exato UNK; provável velocidade/varispeed |
| `outputVolume` | Output Volume | −100..+24 dB, step 0.1 | 0 dB | Master |
| `decimation` | Decimation | int 0..20 | 0 | Pago; sample-rate/bit reduction (INF) |
| `outputStereo` | Output Stereo | bool | false | Pago; mono por default |
| `reverse` | Reverse | bool | false | Playback reverso global |
| `numSlices` | Num Slices | int 1..128 | 16 | Estado interno aceita 255 |
| `crossfade` | Crossfade | 0..5000, step 1 | 50 | ms (INF) |
| `playbackMode` | Playback Mode | Oneshot Slice / Oneshot Sample / Looping / Pingpong | 2 = Looping | Escolha |
| `sourceBPM` | Sample BPM | 20..300, step 0.1 | 120 | BPM do sample |
| `targetBPM` | Project BPM | 20..300, step 0.1 | 175 | BPM do projeto |
| `pitchPreserve` | Preserve Pitch | bool | false | Pago; RubberBand |
| `stretch` | Stretch | 1..100, step 0.1 | 50 | Quantidade (INF) |
| `stretchRate` | Stretch Rate | 1..1000, step 0.01 | 30 | Unidade UNK |
| `timestretchBraindance` | Timestretch Braindance | 0..100, step 1 | 0 | Pago |
| `timestretchEnabled` | Timestretch Mode | bool | false | Liga stretch |
| `amenKnobMode` | AMEN | Straight / 1..16 / Re-rolling | 0 = Straight | 18 itens |
| `amenTrigger` | Amen Trigger | bool | false | Disparo por MIDI/automação |
| `breakTrigger` | Break Trigger | bool | false | Disparo one-shot |
| `breakAmount` | BREAK | 0..100, step 1 | 0 | Macro de performance |

#### 4.9.2 Break settings

| ID | Label | Faixa | Default | Notas |
|---|---|---|---:|---|
| `breakAllowReverse` | Break Allow Reverse | bool | true | |
| `breakAllowStutter` | Break Allow Stutter | bool | true | |
| `breakAllowTimestretch` | Break Allow Timestretch | bool | true | |
| `breakAllowTapestop` | Break Allow Tapestop | bool | true | |
| `breakAllowJump` | Break Allow Jump | bool | true | |
| `breakAllowReroll` | Break Allow Reroll | bool | true | |
| `breakAllowBraindance` | Break Allow Braindance | bool | true | Braindance em si é pago |
| `breakAllowDecimation` | Break Allow Decimation | bool | false | Pago |
| `breakAllowTunnel` | Break Allow Tunnel | bool | false | Navegação de arquivos paga |
| `breakReverseProbability` | Break Reverse Probability | 0..1, step 0.01 | 0.25 | |
| `breakStutterProbability` | Break Stutter Probability | 0..1, step 0.01 | 0.5 | |
| `breakStretchProbability` | Break Stretch Probability | 0..1, step 0.01 | 0.35 | |
| `breakReverseDurationMin` | Break Reverse Duration Min | 100..3000 ms, step 1 | 250 | |
| `breakReverseDurationMax` | Break Reverse Duration Max | 100..3000 ms, step 1 | 1000 | |
| `breakStutterStepsMin` | Break Stutter Steps Min | 4..16, step 1 | 4 | |
| `breakStutterStepsMax` | Break Stutter Steps Max | 4..16, step 1 | 8 | |
| `breakStretchDurationMin` | Break Stretch Duration Min | 100..3000 ms, step 1 | 300 | |
| `breakStretchDurationMax` | Break Stretch Duration Max | 100..3000 ms, step 1 | 1200 | |

#### 4.9.3 Tunnel, sequencer e MIDI

| ID | Label | Faixa | Default | Notas |
|---|---|---|---:|---|
| `tunnelEnabled` | Tunnel | bool | false | |
| `tunnelDurationMs` | Tunnel Duration (ms) | 100..4000 ms, step 1 | 1000 | |
| `tunnelDistance` | Tunnel Distance | 1..32, step 1 | 1 | Slice/arquivo (INF) |
| `sequencerEnabled` | Sequencer | bool | false | |
| `sequencerNumSteps` | Seq Steps | 8..128 (INF) | 8 (INF) | Não automatizável |
| `sequencerStepDuration` | Step Duration | 0.25..16, step 0.25 | 1.0 | x 1/8 |
| `sequencerSwing` | Swing | 0..100%, step 0.1 | 0 | |
| `sequencerRandomize` | Randomize Order | bool | false | |
| `sequencerWithReplacement` | With Replacement | bool | false | |
| `sequencerRerollBeats` | Reroll Beats | int 1..64 | 8 | |
| `dawSequencing` | DAW Sequencing | INTERNAL / MIDI ONLY | INTERNAL | |
| `midiSequencing` | MIDI Mode | NOTE ON + OFF / NOTE ON ONLY / MIDI CLOCK | NOTE ON + OFF | |
| `midiInputChannel` | MIDI Input Channel | OMNI / 1..16 | OMNI | |

#### 4.9.4 Stutter e tape stop

| ID | Label | Faixa | Default | Notas |
|---|---|---|---:|---|
| `stutterEnabled` | Stutter Enabled | bool | false | |
| `stutterTimes` | Stutter Times | int 1..64 | 4 | |
| `stutterRate` | Stutter Rate | 0.25..32, step 0.25 | 4 | Unidade UNK |
| `stutterVolStart` | Vol Start dB | −60..+6 dB, step 0.1 | 0 | |
| `stutterVolEnd` | Vol End dB | −60..+6 dB, step 0.1 | 0 | |
| `stutterPitchStart` | Pitch Start st | −24..+24 st, step 0.1 | 0 | |
| `stutterPitchEnd` | Pitch End st | −24..+24 st, step 0.1 | 0 | |
| `stutterXfadeMs` | Stutter XFade | 1..2000 ms, step 1 | 3 | |
| `stutterBraindance` | Stutter Braindance | 0..100, step 1 | 0 | Pago |
| `tapeStopEnabled` | Tape Stop | bool | false | |
| `tapeStopOnTime` | Tape Stop On Time | 10..4000 ms, step 1 | 300 | |
| `tapeStopOffTime` | Tape Stop Off Time | 10..4000 ms, step 1 | 300 | |

---

## 5. The Amen — engenharia e comportamento

### 5.1 O que o PE mostra

- DLL VST2 32-bit, 2014, SynthEdit/MFC/VSTGUI, sem imports de rede; ver §3.3.
- O recurso SE1 aparenta ser o patch (INF); o runtime SynthEdit inclui classes genéricas de sample player, waveform,
  MIDI automator, filtros, delays etc. **Não é possível atribuir** esses módulos ao patch sem decodificá-lo.
- O DLL não tem símbolos; não há nomes de parâmetros legíveis; a string table está vazia; o VS_VERSIONINFO é genérico.
- O export `main` é o entry point VST2; o nome interno `se_vst.dll` é o do wrapper SynthEdit.
- Não há VST3, CLAP, Linux, 64-bit ou standalone.

### 5.2 MIDI e comportamento provável

**OBS**:

- `Amen Break.mid`: 46 notas cromáticas 36–81, 120 BPM, 4 compassos, velocity 64; ver §3.4.

**INF**:

- O mapa parece ser **1 nota = 1 slice**, começando em C2 (36). O The Amen provavelmente contém um break já fatiado
  (46 slices) e um player simples; o MIDI é um demo desse mapa.
- O The Amen deve ter um painel SynthEdit com waveform/controles, mas o conteúdo exato é UNK. O runtime tem
  `Ctl_SamplePlay2`, `Ctl_WaveShape`, `Ctl_Env_Edit`, `ug_sample_player2`, `ug_wave_player`, `ug_midi_automator`,
  `ug_filter_biquad`, `ug_delay`; alguns podem estar no patch, outros são apenas runtime.
- Não há evidência de auto-slicing, time-stretch, sequenciador interno, presets XML, MIDI CC learn, telemetria ou
  licença online. O modelo mais provável é: sample/break embutido + mapa cromático + MIDI do host.

**UNK**:

- Número real de slices, se o mapa é fixo ou configurável, se há envelopes/filtros, se o sample é um break completo
  ou vários one-shots, se o painel permite editar slices, se há presets/banks VST2.
- O patch SE1 não foi decodificado por limite legal; não extrair samples/presets.

### 5.3 O que o The Amen agrega ao produto

- **Zero-setup**: abre e toca um break clássico mapeado por teclado; ótimo para “classic mode”.
- **Simplicidade**: sem menus profundos; workflow de 1 nota por slice.
- **Compatibilidade histórica**: VST2 32-bit; não é um caminho técnico para o Mango (decisão §4: sem Wine/yabridge
  no critical path).
- **Conteúdo**: o break embutido é justamente o que **não** pode ser copiado. O Mango deve oferecer um break original
  ou exigir áudio do usuário, com um modo “Classic” que mapeia slices em notas cromáticas.

### 5.4 EULA — resumo e consequência

- Permite: usar de graça;produções privadas/comerciais; compartilhar de graça.
- Proíbe: vender/alugar/leasing/sublicenciar; modificar/adaptar/traduzir; fazer engenharia reversa, descompilar,
  desmontar ou tentar descobrir o código-fonte.
- Sem garantia.
- **Consequência**: o estudo do The Amen fica limitado a metadados/comportamento observável; a implementação Mango deve
  ser clean-room e não pode usar o sample, o patch, os presets ou os assets. Não há autorização para copiar o
  comportamento criativo protegido; consulte jurídico.

---

## 6. Matriz comparativa de funcionalidades

| Funcionalidade | AMENBREAK standalone | AMENBREAK VST3 | The Amen | Evidência |
|---|---|---|---|---|
| API | Standalone | VST3 3.8.0 | VST2 32-bit | OBS |
| Arquitetura | x86-64 ELF | x86-64 ELF | i386 PE DLL | OBS |
| Toolkit/UI | JUCE 9.0.1 + custom LNF | JUCE 9.0.1 | SynthEdit/MFC/VSTGUI | OBS |
| Versão | 3.1.11 | 3.1.11 | 1.21 (pasta); 1.0.0.1 (PE) | OBS |
| Sample loading | Drag/drop + dialog; WAV/MP3/AIFF/FLAC/OGG/XRNI | Idem | Sample embutido (INF) | OBS/INF |
| Slicing automático | Sim; 7 métodos + consenso | Sim | UNK; provavelmente fixo | OBS/UNK |
| Slicing manual | Sim; add/remove markers | Sim | UNK | OBS |
| Slicing igual | Sim (`EVEN`, `numSlices`) | Sim | UNK | OBS |
| Detecção de transientes | Sim; otimização/espaçamento/consenso | Sim | UNK | OBS |
| Grades/step sequencer | Interno 8–128 passos, swing, randomize, replacement, reroll | Idem | Sem sequenciador interno observado; MIDI do host | OBS/INF |
| Pads/partes | Sem pads; 1 sample + slices | Idem | 46 slices cromáticos (INF) | OBS/INF |
| Modos de playback | Oneshot Slice/Sample, Loop, Pingpong | Idem | UNK; provável one-shot/loop | OBS/UNK |
| Time-stretch | RubberBand R2/R3; source/target BPM; pitch preserve pago | Idem | UNK; provavelmente não | OBS/UNK |
| Pitch | ±24 st (stutter), preservação de pitch paga | Idem | UNK | OBS |
| Filtros/FX | Sem filtro/EQ/reverb/delay clássicos observados; reverse, stutter, tape stop, tunnel, decimation, braindance, reroll | Idem | UNK; runtime tem filtros/delays genéricos | OBS/UNK |
| Mixer | `outputVolume` master + stutter vol; README fala “mixer” sem suporte no layout | Idem | UNK; provável volume | OBS/INF |
| Presets | 8 slots + 8 CC; XML; `INITIALIZE PRESET` | Idem | Programas/banks VST2 (INF) | OBS/INF |
| MIDI in | Notas, CC learn, canal/omni, clock | Idem | Notas 36–81; host MIDI | OBS/INF |
| MIDI out/export | `.mid` base 36, velocity 100; drag | Idem | Não observado | OBS |
| Formatos de arquivo | WAV/MP3/AIFF/FLAC/OGG/XRNI; OP-1 JSON; `_core` export | Idem | Sample embutido; sem formatos de usuário observados | OBS/UNK |
| Licenciamento | Online, chave, cache, telemetria; gates pagos | Idem | Freeware EULA; sem rede | OBS |
| Telemetria | Sim (hardware/OS/formato/versão) | Sim (libcurl) | Não observada | OBS |
| 32-bit/64-bit | 64-bit | 64-bit | 32-bit | OBS |
| VST3/CLAP | VST3 | VST3 | VST2 | OBS |
| Conteúdo embutido | Nenhum sample/preset no bundle | Nenhum | SE1 11,9 MB opaco (sample/UI provável) | OBS/INF |

---

## 7. AMENBREAK vs The Amen: o que é igual, exclusivo e como unificar

### 7.1 Igual / sobreposto

- **Modelo mental**: sample → slices → disparo por nota → padrão/performance.
- **Mapa cromático**: AMENBREAK exporta nota 36 + índice; The Amen demo usa 36..81. Base C2 (36) é o ponto comum.
- **Playback de slice**: one-shot/loop, com envelopes/fades para evitar cliques (AMENBREAK explícito; The Amen INF).
- **Relação com tempo**: AMENBREAK tem source/target BPM; The Amen demo é 120 BPM fixo, mas o host pode variar.
- **Uso ao vivo**: AMEN/BREAK no AMENBREAK; no The Amen, o “ao vivo” é tocar notas no teclado.

### 7.2 Exclusivo do AMENBREAK

- Slicing automático avançado com 7 métodos + consenso, otimização e espaçamento mínimo.
- Edição manual de markers, persistência por hash, file navigator/preload.
- 4 modos de playback + crossfade + reverse global.
- Time-stretch/pitch preserve (RubberBand), source/target BPM, braindance.
- Sequenciador interno com swing, randomize, replacement, reroll; MIDI clock; MIDI CC learn.
- Stutter, tape stop, tunnel, decimation, break randomizer, AMEN modes 1–16/Re-rolling.
- 8 presets + 8 CC presets; XML; `_core` export; XRNI/OP-1 import; MIDI drag export.
- VST3 + standalone 64-bit; UI avançada; licença/telemetria.

### 7.3 Exclusivo do The Amen

- **Conteúdo pronto**: provável break embutido já fatiado (INF), com mapa cromático de 46 notas; zero setup.
- **Legado**: VST2 32-bit SynthEdit, compatível com hosts antigos; não é um caminho para o Mango.
- **Simplicidade**: provável painel único, sem edição profunda; workflow “teclado = slices”.
- **Freeware**: EULA gratuita, sem rede; mas proíbe RE e não permite copiar sample/patch.

### 7.4 Decisão de unificação

**Unificar**:

- Um único plugin **Mango Amen** com dois modos de workflow:
  - **Studio**: slicer/sequencer/performance completo (AMENBREAK-like).
  - **Classic**: mapa cromático 36+n, um break carregado, grade simples, sem menus profundos (The Amen-like).
- Um único motor de slices/voices/sequencer/performance; um único estado versionado; uma única UI nativa.
- Compartilhar primitivas com o resto do Mango (`os-dsp`, `os-engine`, `os-smf`, `os-plugkit`), não duplicar.

**Manter separado**:

- O sample/banco embutido do The Amen e qualquer asset dele.
- O VST2 32-bit e qualquer bridge Wine/yabridge no caminho crítico.
- O license/telemetry e os gates do AMENBREAK.
- Presets, imagens, fontes, LUTs, nomes e trade dress dos dois.
- O formato `_core` e o XML de preset do AMENBREAK; o Mango terá schema próprio.
- `Mango Slicer`/`Mango Slicex`/`Lemon Chop` continuam produtos separados; compartilham primitivas, não a UI.

**Nome**:

- Recomendo manter **Mango Amen** (já é o crate/registro) como produto, com subtítulo “Break Slicer & Step
  Instrument”. **Mango Break** pode ser o nome do motor/modo de performance (break engine), não um segundo binário.
- Evitar renomear para “Mango Break” agora: já existe **Mango Beat** (manipulador de tempo), e “Break” pode gerar
  confusão de família. Se o usuário preferir “Mango Break”, usar como alias visual e manter o crate `mango-amen`.

---

## 8. Proposta de arquitetura — Mango Amen

### 8.1 Princípios

1. **Independente e offline**: nenhum código, sample, preset, imagem ou verificação do AMENBREAK/The Amen; nenhuma
   telemetria; nenhum license gate.
2. **Rust no DSP e no estado**, com `nih-plug` para VST3/CLAP e UI nativa Mango.
3. **Reuso máximo do Mango**: `os-engine::sample`, `os-dsp` (transients, stretch, resample, level), `os-smf`,
   `os-plugkit`, `os-ui`, `os-theme`, `os-paths`.
4. **Tempo real seguro**: nada de alocação/lock no audio callback; snapshots imutáveis; vozes pré-alocadas.
5. **Estado portátil**: sample por caminho + hash; slices/pattern/performance no estado do projeto; presets originais.
6. **Compatibilidade de workflow**: mapa 36+n; MIDI export; drag/drop; 8 quick slots; modo Classic/Studio.

### 8.2 Estrutura de código sugerida

O crate `plugins/mango-amen` já existe e está registrado. Expandir para:

```
plugins/mango-amen/
  Cargo.toml
  src/lib.rs           // nih-plug Plugin, params, process, MIDI, linked entry
  src/params.rs        // IDs estáveis, ranges, defaults, grupos de UI
  src/state.rs         // StateV1, migração, sample hash, presets
  src/slicing.rs       // equal/auto/manual, onset methods, zero-cross
  src/sequencer.rs     // grid, swing, randomize, reroll, host sync
  src/performance.rs   // AMEN, BREAK, STUTTER, TAPESTOP, TUNNEL, DECIMATION
  src/voice.rs         // voice pool, playback modes, crossfade, envelopes
  src/stretch.rs       // adaptador para os_dsp::stretch (whole/Stream)
  src/midi.rs          // note map 36+n, CC learn, clock, export
  src/import.rs        // XRNI/OP-1 (v1.1)
  src/export.rs        // WAV/MIDI; formato próprio (não `_core`)
  src/editor/          // UI nativa: waveform, grid, mixer, settings
    mod.rs
    waveform.rs
    grid.rs
    controls.rs
    settings.rs
```

Adicionar ao `os-dsp` (compartilhado, sem depender do plugin):

- `onsets` (ou extensão de `transients`): `Method` enum com HFC, Energy, Complex Domain, Weighted Phase,
  Spectral Difference, Modified KL, Spectral Flux, Consensus; `Settings`; `detect_with`.
- `stretch`: já existe (`whole`, `whole_formant`, `Stream`) com Signalsmith Stretch MIT; usar em vez de RubberBand.
- `resample`: já existe; usar para varispeed/pitch.
- `level`: pan/gain; `channel_filter`/`mixer` se necessário.
- `rt_audit`: já existe; usar nos testes de tempo real.

### 8.3 DSP

#### 8.3.1 Sample bank e slices

```rust
struct Slice {
    start: u32,          // frames
    end: u32,            // frames, exclusivo
    name: String,
    gain_db: f32,
    pan: f32,            // -1..1
    pitch_st: f32,
    reverse: bool,
    loop_mode: LoopMode, // herda do global ou override
}
struct Bank {
    sample: Arc<Sample>, // stereo f32, rate
    hash: [u8; 32],
    slices: Arc<[Slice]>,
}
```

- Decodificar com `os_engine::sample::load_shared` (WAV/FLAC/MP3/OGG/AIFF/WavPack/AAC; mp3/ogg via Symphonia).
- Análise/edição em worker thread; publicar `Arc<Bank>` via `ArcSwap`/`triple_buffer`; áudio lê sem lock.
- Slice positions normalizados [0,1] no estado; converter para frames na publicação.
- Zero-cross snap e fade de 1–5 ms por slice para evitar cliques; crossfade global 0–50 ms default.

#### 8.3.2 Vozes e playback

- Pool fixo de 64 vozes (configurável), sem alocação no `process`.
- Por voz: `bank`, `slice`, `pos`, `rate`, `gain`, `pan`, `reverse`, `loop`, `fade`, `filter`, `stutter` state.
- Modos:
  - `OneShotSlice`: toca `[start,end)` uma vez.
  - `OneShotSample`: toca o sample inteiro uma vez.
  - `Loop`: loopa o slice/sample.
  - `PingPong`: alterna direção.
- Interpolação: linear para v1; cúbica/`os_dsp::resample` para qualidade.
- Envelope: ataque/decay/release curtos por slice; crossfade ao trocar buffer/sample.
- `outputStereo`: mono somando L/R ou stereo; sem gate.
- Limiter de segurança no master; medidor de pico/RMS.

#### 8.3.3 Time-stretch/pitch

- Usar `os_dsp::stretch::whole` para pré-estirar slices quando `sourceBPM`/`targetBPM` mudam (offline, worker).
- Usar `os_dsp::stretch::Stream` para playback em tempo real com pitch preserve; um `Stream` por voz é caro;
  limitar a N vozes com stretch ou usar um `Stream` mestre para o bus.
- Estratégia híbrida recomendada:
  - v1: pré-estirar o slice para o BPM alvo ao carregar/alterar BPM; playback normal; pitch por resample.
  - v1.1: `Stream` por voz para mudanças de tempo ao vivo/pitch preserve contínuo, com limite de vozes.
- `pitch` global ±24 st; `pitchPreserve` liga o stretch; `stretch`/`stretchRate` mapeiam para amount/qualidade.
- Não usar RubberBand (GPL/comercial) se o objetivo é licença limpa; o Mango já tem Signalsmith Stretch MIT.

#### 8.3.4 Sequenciador

- 32 passos na v1; páginas para 64/128 depois.
- Por passo: `on`, `slice`, `pitch`, `reverse`, `probability` (v1.1), `ratchet` (v2).
- `step_duration` em 1/8; `swing` 0–100%; `randomize_order`, `with_replacement`, `reroll_beats`.
- Clock:
  - `dawSequencing = Internal`: usa `ctx.transport().pos_beats`/tempo; sample-accurate.
  - `dawSequencing = MIDI Only`: não gera passos internos; só responde a notas/CC.
  - `midi_sequencing`: Note On+Off / Note On Only / MIDI Clock.
- Trigger de slice por nota 36+n; nota 36 = slice 0; limitar a 127; documentar a saturação acima de 91 slices no
  export MIDI (36+91=127).
- `AMEN`:
  - `Straight`: ordem 0..n-1.
  - `Variation(i)` 1..16: permutações/estratégias determinísticas geradas pelo Mango (não copiar os padrões do
    original).
  - `Reroll`: nova permutação com seed; `AMEN REROLL` regenera.
- `BREAK`:
  - `break_amount` 0..100 mapeia para probabilidade/intensidade.
  - Escolhe entre reverse, stutter, timestretch, tapestop, jump, braindance, decimation, tunnel, reroll, respeitando
    `allow_*` e pesos; durações min/max; seed determinística.
  - `break_trigger` one-shot; `amen_trigger` dispara variação/reroll.
- `STUTTER`: taxa, repetições, rampa de volume/pitch, xfade, braindance; implementar como captura de buffer curto
  + repeats.
- `TAPESTOP`: rampa de rate para 0 e volta; on/off time.
- `TUNNEL`: salto de `distance` slices por `duration`; v1 só dentro do sample; v1.1 troca de arquivo com crossfade.
- `DECIMATION`: redução de sample rate/bit depth; amount 0..20; sem gate.
- `BRAINDANCE`: pan aleatório por nova voz; amount 0..100; sem gate.
- `REROLL`: regenerar ordem do sequenciador; `reroll_beats`.

#### 8.3.5 Mixer/FX

- Master: `outputVolume` −100..+24 dB, mono/stereo, limiter.
- Por slice: `gain_db`, `pan`; meter.
- Stutter: rampas de volume/pitch; xfade.
- Sem reverb/delay/chorus/EQ na v1; o original não os expõe. Se o usuário quiser “mixer” completo, adicionar
  por slice, não por canal.
- Não adicionar “filter” só porque o protótipo atual tem lowpass; o lowpass do protótipo é uma decisão original, não
  uma cópia. Se mantido, rotular como “Mango color” e expor como opção.

### 8.4 Estado e presets

```rust
#[derive(Serialize, Deserialize)]
struct StateV1 {
    version: u32,
    sample: Option<SampleRef>,     // path + sha256 + frames + rate
    slices: Vec<SliceState>,       // normalized start/end + name/gain/pan/pitch/reverse
    pattern: PatternState,         // steps, len, step_div, swing, randomize, replacement
    performance: PerformanceState, // amen_mode, break, stutter, tape, tunnel, decimation, braindance
    midi: MidiState,               // channel, mode, cc mappings
    ui: UiState,                   // simple/advanced, zoom, last page
}
```

- `#[persist]` JSON no nih-plug; schema versionado; migrações explícitas.
- Sample por caminho + SHA-256; se o arquivo sumir, UI pede relink; opção “collect samples” para portabilidade.
- Slice positions normalizados [0,1]; max 255 no estado, 128 na UI v1 (ou 64).
- Presets: 8 quick slots + factory presets originais em código/JSON; user presets em `os_paths` do Mango.
- Não usar cache global obrigatório; cache opcional por hash para reabrir rápido.
- Estado do host: parâmetros automáveis separados do estado grande; não expor 60+ parâmetros só porque o original
  expõe. Expor ~25–35 controles de performance/automação; slices/pattern no `#[persist]`.

### 8.5 UI nativa

- `os-ui::Canvas` + `os_plugkit::gui` (X11/macOS/Windows), `os_theme` palette; 780×590 ou maior; escala HiDPI.
- Telas/painéis:
  - **Main**: waveform com markers, zoom/scroll, playhead; LOAD/drag/drop; AUTO/EQUAL; START/STOP; preset strip;
    AMEN/BREAK/PITCH/STUTTER macros; status.
  - **Slicing**: método de onset, sensibilidade, optimize/window, consensus/spacing, num slices, manual add/remove.
  - **Sequencer**: grid 32 (páginas), step duration, swing, randomize, replacement, reroll, internal/MIDI-only.
  - **Performance**: break settings (allow/probabilities/durations), stutter settings, tape stop, tunnel, decimation,
    braindance.
  - **Mixer**: master, per-slice gain/pan, meter; stutter levels.
  - **MIDI**: channel/omni, mode, CC learn table, clear mappings, export MIDI.
  - **Settings**: tooltips, theme, sample relink, state save/load, about/credits.
- Interação: drag/drop; secondary click add slice; double click remove; drag marker; wheel zoom; keyboard shortcuts
  (space play/stop, arrows navigate, delete remove; documentar); tooltips; undo/redo (v1.1).
- Sem React/webview. Ver §9.

### 8.6 MIDI e host

- `nih_plug::MidiConfig::MidiCCs` para notas + CC; implementar `process_event` (o protótipo atual não consome MIDI).
- Nota 36+n; note-on dispara slice; note-off para (NOTE ON+OFF), ignora (NOTE ON ONLY); canal/omni.
- MIDI clock: 24 PPQN; sync de step; fallback para host transport.
- CC learn: mapear CC → parâmetro; salvar em `MidiState`; UI de learn/clear; sem depender de host.
- Export MIDI via `os_smf`: type 0/1, PPQ 96 ou 480; base 36; velocity 100; duração do step; nome
  `mango_amen_sequence.mid`; drag para DAW via `os_plugkit`/host drag (se disponível) ou botão “Export”.
- Host sync: `ctx.transport().tempo`, `pos_beats`, `playing`; sample-accurate automation; `SAMPLE_ACCURATE_AUTOMATION
  = true`.
- Sem standalone próprio na v1: o Mango Studio é o host. Se necessário, `nih_plug` standalone ou wrapper `os-app`.

### 8.7 Integração com Chaotic Mango/Mango Studio

- O crate `mango-amen` já está em:
  - `mango-studio/Cargo.toml` (workspace);
  - `crates/os-app/Cargo.toml` (linked, `mango-amen`);
  - `crates/os-app/src/plugins.rs` (registro `Mango Amen`);
  - `tools/bundle-plugins/src/main.rs` (bundle VST3/CLAP).
- Usar `linked` para built-in e `nih_export_clap!`/`nih_export_vst3!` para os formatos externos.
- Estado do projeto: `#[persist]` salvo com o projeto; sample path/hash; presets em `os_paths`; sem rede.
- Mixer/canal: stereo output; integrar com o roteamento existente; sem código de device de áudio.
- Browser/drag: usar o drag/drop existente do Mango; `rfd` para file dialog.
- Não criar um segundo sistema de presets; usar o padrão do Mango.
- Coordenação com `Mango Slicer`/`Mango Slicex`/`Lemon Chop`: compartilhar `os-dsp`/`os-engine`; não fundir produtos.

### 8.8 Testes e qualidade

- Unit: slice math (equal, zero-cross, normalize), note map 36+n/clamp, state round-trip/migração, parameter
  ranges/defaults, deterministic RNG, crossfade/fade.
- Golden: sintéticos (sine, click train, noise bursts) para onsets, loop/pingpong, stutter, tape stop; comparar
  RMS/peak/zero-cross/onset positions; nunca usar áudio proprietário.
- Real-time: `rt_audit` sem alloc/lock; benchmark de 64 vozes + stretch; latência.
- Fuzz: parser de estado, XRNI/OP-1, MIDI, slices inválidos.
- Integração: VST3/CLAP no Mango host; salvar/reabrir projeto; sample ausente/relink; preset slots; MIDI export.
- Legal/asset audit: nenhum asset/fonte/preset dos originais; notices MIT/AGPL; sem rede.

### 8.9 Funcionalidades mínimas para a primeira versão

**Must (v1)**:

1. **Load/decode**: WAV/FLAC/MP3/OGG/AIFF via `os-engine::sample`; drag/drop + dialog; waveform; path + hash.
2. **Slicing**: equal (2–64), auto (energy method do `os-dsp::transients`), manual add/remove/move; zero-cross;
   max 255 no estado; undo.
3. **Playback**: 4 modos; reverse global e por slice; crossfade; gain/pan por slice; master volume; limiter.
4. **Pitch/time**: pitch ±24 st; varispeed; pitch-preserved stretch com `os-dsp::stretch` e source/target BPM.
5. **Sequencer**: 32 passos (página única na v1); on/off, slice, pitch, reverse; step duration; swing; host sync;
   internal/MIDI-only.
6. **Performance**: AMEN (Straight/variações/Re-rolling), BREAK (reverse/stutter/timestretch/tapestop/jump com pesos),
   STUTTER, TAPESTOP; seed determinística.
7. **MIDI**: nota 36+n; omni/1–16; Note On+Off/Note On Only; CC learn; export MIDI base 36/velocity 100.
8. **Estado/presets**: StateV1 com sample hash, slices, pattern, performance, MIDI; 8 quick slots; factory presets
   originais.
9. **UI**: nativa, simplificada/avançada, tooltips, escala, drag/drop, keyboard; sem React.
10. **Qualidade**: testes unit/golden/rt; sem assets proprietários; offline.

**v1.1**:

- 7 métodos de onset + consenso/otimização/espaçamento.
- Tunnel com navegação de arquivos, decimation, braindance.
- XRNI/OP-1 import.
- Export WAV de slices/banco em formato próprio (não `_core`).
- MIDI clock; per-step probability/ratchet; páginas de 64/128 passos.
- Undo/redo completo; A/B compare; relink de sample; “collect samples”.

**v2**:

- Multi-sample banks/pads (se o produto pedir).
- Formant/quality modes; offline stretch cache.
- MPE/velocity layers; host automation de mais parâmetros.
- Preset browser com tags; companion app (se React for aprovado).

**Fora de escopo**:

- Qualquer código/asset/preset dos originais.
- License/telemetry/gates.
- VST2 32-bit/Wine/yabridge.
- React no editor (ver §9).
- `_core` clone.

### 8.10 Lacunas do protótipo atual `plugins/mango-amen`

| Área | Hoje | Necessário |
|---|---|---|
| Parâmetros | 4 macros (`amen`, `break`, `pitch`, `stutter`) | ranges/defaults e grupos completos; IDs estáveis |
| Slicing | auto (1 método) + equal; sem edição manual | 7 métodos/consenso; manual add/move/remove; zero-cross |
| Playback | one-shot; sem 4 modos | Oneshot Slice/Sample, Loop, PingPong; crossfade; reverse |
| Time-stretch | ausente | `os_dsp::stretch` (whole/Stream); source/target BPM |
| Sequencer | 32 passos, sem swing/randomize/páginas | swing, randomize, replacement, reroll, host sync |
| MIDI | `MidiConfig::MidiCCs`, mas `process` não consome eventos | `process_event`, nota 36+n, CC learn, clock, export |
| Performance | AMEN/BREAK/STUTTER aproximados | semântica definida; tape/tunnel/decimation; seed |
| Estado | JSON path/mode/count/pattern | StateV1, hash, slices, presets, migração |
| UI | 4 knobs + 32 pads | waveform edit, painéis, mixer, settings, tooltips |
| Export | nenhum | MIDI/WAV; drag |
| Testes | 2 testes | unit/golden/rt/fuzz |

O protótipo é útil como esqueleto de UI/params/engine; a recomendação é **evoluí-lo**, não recomeçar.

---

## 9. React: conflito com a decisão de UI nativa

**Fatos**:

- `mango-studio/docs/DECISIONS.md` §5: “Synth UI: native Mango UI with curated controls plus a full parameter
  browser.”
- `plugins/mango-amen/src/editor.rs` declara explicitamente: “React is intentionally not used; this is the Mango
  software renderer.”
- O editor atual usa `os_plugkit::gui` + `os_ui::Canvas` + `os_theme`, com renderização por software, thread de GUI e
  `Vals` para edição de parâmetros.
- O Mango Studio não tem um host webview/CEF integrado ao `os_plugkit`; adicionar React exigiria uma stack nova
  (WebKitGTK/CEF/Tauri/wry), IPC, build de assets, temas, acessibilidade, empacotamento offline e testes.

**Recomendação**:

1. **Manter a UI nativa Mango para o Mango Amen na v1**. É consistente com a decisão §5, com o resto dos plugins
   Mango, com o renderer já existente e com o requisito offline/vendored.
2. **Não implementar React nesta tarefa**.
3. Se React for um requisito de produto, isolá-lo em um **companion/preset browser** separado, opcional, que fale com
   o plugin por arquivo/CLI/estado — nunca no editor de tempo real. Um webview no editor adiciona latência, memória,
   dependência de runtime, risco de segurança e divergência de tema.
4. Se o usuário insistir em React no editor, tratar como um spike timeboxed com critérios: latência de UI, memória,
   empacotamento offline Linux/Windows/macOS, acessibilidade, drag/drop, HiDPI, tema Mango, e uma decisão formal que
   substitua a §5. Não fazer isso sem aprovação.

---

## 10. Riscos, questões abertas e próximos passos

### 10.1 Riscos

- **Legal**: EULA do The Amen proíbe RE; AMENBREAK é proprietário; “Amen”/“AMENBREAK” podem ter marca/proteção.
  Fazer clean-room, sem assets, com revisão jurídica. Não distribuir samples/presets/imagens.
- **Conteúdo**: o break do The Amen é uma gravação protegida; mesmo freeware, não copiar. O Mango deve usar áudio do
  usuário ou um break original.
- **Escopo**: já existem Mango Slicer, Mango Slicex, Lemon Chop e Mango Beat; o Mango Amen precisa se diferenciar como
  instrumento de performance/sequencer, não como “mais um slicer”.
- **Técnico**: custo de time-stretch por voz; latência; sync de host; saturação de notas acima de 91 slices no MIDI
  export; sample
  path/portabilidade; CPU em 64 vozes.
- **Produto**: nome “Mango Break” vs “Mango Beat”; UI avançada vs simplicidade; presets factory sem conteúdo
  proprietário.
- **Licença de dependências**: `signalsmith-stretch` é MIT; manter notices; não introduzir RubberBand/GPL sem
  decisão consciente. O projeto é AGPL-3.0-or-later; dependências devem ser compatíveis.

### 10.2 Perguntas abertas

| Pergunta | Impacto | Como resolver |
|---|---|---|
| Qual o grafo real do patch The Amen? | Features/precisão do modo Classic | Estudo clean-room com usuários; não decodificar o patch |
| Os 16 modos AMEN são padrões fixos ou algoritmos? | Fidelidade do AMEN | Implementar variações próprias; não copiar |
| Qual o papel de `rate`? | UI/mapeamento | Teste de runtime em host controlado; ou omitir na v1 |
| O README “mixer” existe de fato? | Escopo do mixer | Inspecionar UI em runtime; ou tratar como master/stutter |
| `sequencerNumSteps` é 8..128? | UI do grid | Validar no host; ou usar 1..64 próprio |
| `_core` é formato proprietário? | Export | Preferir WAV/MIDI; não clonar |
| OP-1/XRNI são prioritários? | Escopo v1 | v1.1 |
| React é requisito real? | Arquitetura de UI | Decisão de produto; recomendo nativo |
| Sample do The Amen é licenciável? | Conteúdo | Não usar; break original/usuário |
| Nome/trademark “Amen” | Produto | Busca de marca/jurídico |

### 10.3 Próximos passos sugeridos

1. Aprovar o escopo v1 e a decisão de UI nativa.
2. Extrair uma especificação funcional clean-room (sem código/assets) e revisar juridicamente.
3. Evoluir `plugins/mango-amen`: primeiro params/state/voices/slicing; depois MIDI/sequencer; depois performance.
4. Integrar `os_dsp::stretch` e `os_smf`; adicionar testes golden/rt.
5. Criar presets factory originais e um break de demonstração original (ou usar áudio do usuário).
6. Validar em Mango Studio (linked) e VST3/CLAP; medir CPU/latência.
7. Só então considerar import XRNI/OP-1, tunnel/decimation/braindance e companion React.

---

## 11. Apêndice — evidências e reprodução

### 11.1 Comandos usados

```bash
file ...
sha256sum ...
readelf -h -S -d -n -p ...
ldd ...
nm -C --defined-only ...
objdump -d -C --start-address=... --stop-address=...
strings -a -n 4 ...
python3  # parsers ELF/PE/MIDI
```

Nenhum `gdb`, execução do standalone, curl ou tentativa de licença foi usado.

### 11.2 Endereços e achados-chave

| Achado | Evidência |
|---|---|
| `createParameterLayout` | `0x623f30`; 61 chamadas `make_unique` + `NonAutomatableIntParameter` |
| `sequencerNumSteps` | construção custom em `0x625733`; aparente 8..128/default 8 |
| `generateMidiSequenceFile` | `0x102560`; base 36/velocity 100 em `0x638f40`; clamp 127 em `0x102a0d` |
| `PresetManager::getPresetFile` | `0x108060`; string `preset_` + `.xml` |
| `CCPresetManager::getPresetFile` | `0x1083a0`; string `cc_preset_` + `.xml` |
| 8 slots de preset | loop `cmp $0x9` em `loadPresetSlot` (`0xf67e0`) |
| Licença | `LicenseManager::validateLicenseOnline` `0x10c550`; endpoint no `.rodata` |
| The Amen export | tabela em file offset `0x3849b0`; DLL `se_vst.dll`; export `main` |
| The Amen SE1 | file offset `0x397c48`, 11.887.455 B; entropia 6,435; sem RIFF/PNG |
| The Amen MIDI | 46 notas 36..81, 96 PPQ, 120 BPM, 1.536 ticks |

### 11.3 Hashes completos

```
074b38a350fb0fccfef713957a9ad9b4ad28cbd4810f072d8dc4e9d8a72c9809  AMENBREAK
f33807cef065d01a4adb258fefa2d9bc2235d5470cec7711a4bdaa92b8777f90  AMENBREAK.so
cac14a1431a2fdfee2123f3935a3cd33ae357c15716e79fa8c739f9873f2a841  The Amen.dll
53961ee5e33e28926e7614f70908c827bc887ef4a0b02cccc01ad0c55ecabdd2  Amen Break.mid
2fe73d9ac1f4b59765d1e855afa44077c602a67f99c382c1582282d15b3a0b72  amenbreak.png
```

### 11.4 O que não foi feito

- Não executar o standalone/VST3/DLL.
- Não usar rede, MuseHub, endpoint de licença ou qualquer validação.
- Não decodificar o SE1 do The Amen, não extrair samples/presets/imagens, não descompilar o código do The Amen.
- Não copiar código/símbolos para o Mango; apenas comportamento e nomes funcionais para interoperabilidade.
- Não alterar/mover os binários; este relatório é o único artefato criado.

---

## 12. Conclusão

O AMENBREAK é a referência de **produto completo**: slicer moderno, sequenciador, performance macro, time-stretch,
MIDI, presets e UI avançada — mas com licença/telemetria e assets proprietários que não devem ser reproduzidos. O The
Amen é a referência de **experiência clássica**: um break pronto, mapa cromático simples e imediatismo — mas é um
VST2 32-bit de 2014, com patch opaco e EULA que proíbe RE, e seu conteúdo não pode ser copiado.

O Mango Amen deve unir o **workflow** (slice → mapa cromático → pattern → performance), não os assets. A arquitetura
recomendada é Rust + nih-plug + UI nativa Mango, reusando `os-engine`, `os-dsp` (incluindo Signalsmith Stretch),
`os-smf`, `os-plugkit` e `os-ui`; com modo Studio (AMENBREAK-like) e Classic (The Amen-like), estado versionado,
MIDI 36+n, presets originais, zero rede/telemetria e zero conteúdo proprietário. O protótipo `plugins/mango-amen` já
é o lugar certo para evoluir; a prioridade é fechar slicing/edição, playback, time-stretch, MIDI e estado antes de
adicionar os extras.

---

## 13. Implementation status — Mango Amen (first slice)

O esqueleto `plugins/mango-amen` foi implementado como instrumento nih-plug independente e integrado ao app:

- Carregamento de WAV/AIFF/FLAC/MP3/OGG pelo carregador do Mango.
- Slicing automático pelo detector de transientes do `os-dsp` ou divisão igual (2–32 slices), com
  zero-cross e limite de 32.
- Sequenciador de 32 passos em colcheias, no tempo do host, com passo ligado/desligado, índice de
  slice e edição de slice pelo botão direito.
- Macros AMEN, BREAK, PITCH e STUTTER; reverse, stutter/ratchet, tape-stop, decimação, low-pass
  (“tunnel”) e variação de slices.
- Estado JSON persistente (caminho, modo, número de slices e pattern); editor nativo Mango com
  waveform, limites dos slices, botões AUTO/EQUAL, knobs e grid de 32 passos.
- Exportação MIDI do pattern atual como SMF tipo 0.
- Entrada na lista de plugins embutidos e no bundle do app.

Limitações desta primeira fatia: ainda não há marcadores manuais de slice, edição por passo de
pitch/reverse, rampas completas de stutter (pitch/volume/xfade), matriz completa de probabilidades
do BREAK, presets de fábrica, modo Classic dedicado, standalone ou time-stretch com RubberBand.
Esses itens seguem a especificação da seção 8 e não usam código/assets dos plugins originais.

Testes do motor: divisão igual cobre o sample e o pattern default tem quatro passos no primeiro
tempo. O app compila com o plugin na lista embutida; a suíte completa do workspace permanece verde.

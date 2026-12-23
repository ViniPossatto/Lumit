# Continuar em outro computador

Esta branch guarda o plano e as instruções do menu flutuante de propriedades. Ela existe só no fork.
O plano está em [PLANO.md](PLANO.md): as sete etapas estão feitas e o PR está aberto.

## Onde paramos (23/12/2026)

**PR:** https://github.com/luminalmvm/Lumit/pull/1113, para a `nightly`, pronto para revisão, com os oito prints.

**Correções vão na `feature/hold-for-properties`**, que é a branch do PR. A `wip/hold-for-properties` guarda esta pasta e
os commits antigos, sobre uma `nightly` mais velha. Não corrigir código nela nem juntar uma na outra.

```
git fetch origin
git switch feature/hold-for-properties
gh pr checks 1113 -R luminalmvm/Lumit
```

O que falta:

1. Ver os testes do GitHub. Quando paramos, 5 tinham passado, 9 estavam rodando e nenhum tinha falhado.
2. Se algum falhar, ler o log (`gh run view --job <número> --log-failed -R luminalmvm/Lumit`) e ver se a mesma falha aparece
   em outros PRs da `nightly` com o mesmo erro. No #1107 ao #1110 falhava "dependency hygiene"; no nosso passou.
3. Responder à revisão. O usuário aprova antes de qualquer envio.

Além do plano, o PR ganhou uma mini timeline no topo do menu (`FxTimeStrip`, em `panels/fx_key_strip.dart`). Ela cobre só o
tempo da layer, marca as chaves das linhas mostradas e move o playhead.

Limites conhecidos, já ditos ao usuário:

- Com várias layers, só Transform, efeitos, estilos, máscaras e Volume mudam em todas. O resto e as expressões mudam a primeira.
- Position digitada dá o mesmo número a todas, mesmo com parents diferentes.
- O overlay da NVIDIA (`Alt+Z`) faz as teclas de propriedade pararem. Causa desconhecida. Ler o `Alt` direto do Windows em
  `chordText` não resolveu e foi desfeito. O usuário decidiu deixar assim.

Testes descartáveis do menu em `handoff/testes/`: copiar para `flutter_ui/test/frb/` sem o `.txt`, definir `SHOT_OUT` com uma
pasta para as imagens (sem isso eles falham) e apagar depois. `tmp_perf_test.dart` mede o arraste e a abertura.

## O que não vai para o Lumit

**Nada da pasta `handoff/` entra no PR:**

- `handoff/README.md`: este arquivo
- `handoff/PLANO.md`: o plano
- `handoff/run_tests.py`: roda os testes escolhidos, quatro por vez
- `handoff/tmp_shots_test.dart.txt`: modelo de teste descartável que tira imagens
- `handoff/testes/`: os testes descartáveis do menu

Também ficam fora: testes descartáveis (`flutter_ui/test/frb/tmp_*_test.dart`), imagens e qualquer arquivo gerado que
mude sozinho, como `flutter_ui/macos/Podfile.lock`.

Regra dos commits: um commit nunca mistura `handoff/` com código. Assim o PR sai limpo:

```
git remote add upstream https://github.com/luminalmvm/Lumit.git
git fetch upstream
git switch -c feature/hold-for-properties upstream/nightly
git cherry-pick <só os commits de código>
git diff --stat upstream/nightly
```

A última linha não pode mostrar `handoff/`. O PR vai de `feature/hold-for-properties` para a `nightly` do Lumit.

## Começar no Windows

```
git clone https://github.com/ViniPossatto/Lumit.git
cd Lumit
git switch wip/hold-for-properties
```

1. Instalar o que está em `docs/GUIDE.md`, parte Windows: Rust pelo rustup, FFmpeg 8 shared, LLVM 18, Flutter estável
   e o Visual Studio com C++ para desktop. O FFmpeg precisa estar no `PATH`. `scripts/win-dev-env.ps1` ajuda.
2. `cargo build -p lumit_bridge`: gera `target/debug/lumit_bridge.dll`, que os testes carregam.
3. Em `flutter_ui`: `flutter pub get`, `flutter gen-l10n` e `flutter run -d windows`.

**Separar dos dados do Lumit instalado.** Sem isto, os testes e o app de teste gravam na mesma pasta do Lumit de uso
diário. No PowerShell, antes de rodar qualquer um deles:

```
$env:LUMIT_USER_DIRS = "$env:TEMP\lumit-dev-data"
```

Testes: `python handoff/run_tests.py "timeline-panel|FoldRow"`, com uma expressão que apareça dentro dos arquivos de
teste. Nunca a suíte inteira de uma vez.

## Para o Claude que continuar

Leia `AGENTS.md`, `docs/GUIDE.md`, `DESIGN.md`, este arquivo e o `PLANO.md` antes de escrever código.

Combinados com o usuário:

- Conversa em português. Código, commits, PR, textos do app e manual em inglês britânico.
- Um PR por funcionalidade. Se o pedido quebrar algo ou o projeto não permitir, não fazer e avisar.
- O usuário testa à mão antes do PR. Enviar branch e abrir PR só com aprovação dele.
- Manter uma lista, fora do projeto, de tudo o que for baixado ou instalado, para apagar depois.
- Nada pessoal em arquivo, commit ou PR. Este fork é público.
- PR que muda a aparência leva imagens de antes e depois, em Studio e Lantern. Quem anexa é o usuário.

Regras do Lumit que mais pegam:

- Funcionalidade nova sai da `nightly`. Nunca juntar a `main` numa branch da `nightly`.
- Sem comentários novos: `python scripts/comments.py check` precisa dizer "at baseline".
- Texto só em `flutter_ui/lib/l10n/app_en.arb`, com `@chave` e descrição. Cor só pelo tema.
- Teste só quando for essencial. Se o comportamento mudar, atualizar o teste que já cobre.
- Nenhuma chamada ao engine durante o build de um widget.

## Onde mexer

Tudo em `flutter_ui/lib`. Os nomes são da `nightly` de 22/12/2026.

- `panels/timeline_panel_frb.dart`
  - `_onKey`: recebe as teclas. Hoje só trata `KeyDownEvent`; o "segurar" precisa também de `KeyUpEvent`.
  - `_reveal`: o toque de P, S, R, T, A, E e M. Funciona como liga e desliga.
  - `_revealTap`: o toque de U, que conta toques em até meio segundo.
  - `_revealPaths`: diz quais linhas cada ação abre.
- `shell/app_shell.dart`, `_onKey`: o outro caminho das teclas. Conferir que a tecla não roda duas vezes.
- `panels/timeline_layer_rows_frb.dart`, `FoldRow`: a linha com valor, cronômetro e ◄ ◆ ►.
- `panels/layer_fold_frb.dart`: `layerFoldRows` monta as linhas, `revealFoldRows` com `RevealFilter.keyframed` deixa só as
  que têm keyframes, e `asOneUndoStep` junta tudo num desfazer.
- `widgets/controls/popups.dart`, `showLumitPopup`: já cuida de clique fora, `Esc` e animação de saída.
- `widgets/controls/motion.dart`, `Entrance`, e `theme/motion.dart`: `popup` é o movimento dos menus e `pop` o dos pulinhos. No
  nível Full, `pop` passa do ponto no Lantern (`_landSoft`), mas não no Studio (`_out`). O follow-through nos dois estilos
  pede um movimento próprio em `theme/motion.dart`, parado no None e quase instantâneo no Minimal.
- `widgets/controls/value_field.dart`, `ValueEditScope`: avisa se a edição foi digitada ou arrastada. É a mesma distinção que o
  plano pede para várias layers. `editPickedKeys`, em `panels/keyframe_controls_frb.dart`, já a usa para vários keyframes.

Pontos difíceis:

- `showLumitPopup` fecha o menu aberto quando outro abre. A segunda tecla deve mudar o conteúdo do menu, não abrir outro.
- Os campos de valor podem abrir menus próprios. Eles precisam nascer de dentro do menu flutuante para não fechá-lo.
- No arraste com várias layers, as outras também precisam aparecer se movendo no Viewer antes de soltar.
- O clique fora também chega ao que está embaixo. É o comportamento de todo menu do Lumit.

Antes do PR, rodar `timeline_alignment_test`, `bridge_call_budget_test` e `rebuild_budget_test`, todos em `flutter_ui/test/frb`.
No Mac, `rebuild_budget_test` já falhava num teste ("a scrub redraws the playhead and little else") na `nightly` sem
mudança nossa.

## PRs já abertos

Todos abertos em 22/12/2026, sem depender desta branch:

- Para a `main`: #1092, #1099, #1100, #1101, #1102, #1103.
- Para a `nightly`: #1093, #1094, #1095, #1096, #1104, #1105, #1106, #1107, #1108, #1109, #1110.

O que ficou combinado sobre eles:

- Quando #1096 ou #1106 entrar, o outro precisa de um pequeno ajuste de imports.
- #1105 e #1110 mexem no mesmo parágrafo do manual (`use/settings.mdx`). O segundo a entrar precisa de ajuste.
- #1106 mexe nas mesmas linhas da Timeline e #1109 nas colunas. Pode haver conflito pequeno com esta funcionalidade.
- Esta branch sai da `nightly` pura, então o app compilado dela não tem as mudanças desses PRs.
- `feature/mac-quality-of-life`, também só no fork, junta todos esses PRs. Serve para compilar um app de teste com tudo. Nunca
  vira PR. Para testar esta funcionalidade junto com o resto, trazer os commits de código para ela com `git cherry-pick`.
  Ela muda o Rust, então pede um `cargo build -p lumit_bridge` novo ao entrar e ao sair dela.

Depois desta funcionalidade, a próxima da lista é investigar a issue #1011 (efeitos que não fazem nada).

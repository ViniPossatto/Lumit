# Segurar P, S, R, T, M, E ou U abre um menu flutuante da propriedade

## Como vai funcionar
- **Toque rápido:** continua abrindo a propriedade na Timeline, mas passa a agir ao soltar a tecla (hoje age ao apertar). Sem isso, segurar também mexeria na Timeline.
- **Segurar 250 ms:** abre o menu perto do mouse, sem mexer na Timeline. Se o mouse estiver fora da janela, abre sobre a Timeline.
- **Soltar a tecla:** o menu fica aberto. Fecha com clique fora ou `Esc`.
- **Segurar outra tecla com o menu aberto:** acrescenta a linha dela (S, depois R).
- **Segurar de novo uma tecla que já está no menu:** tira a linha dela. Se era a única, o menu fecha.
- **Cada linha:** nome, valor editável, cronômetro para ligar a animação e ◄ ◆ ► para criar ou remover o keyframe no tempo atual.
- **P, S, R, T e A:** a propriedade da layer (A é Anchor point). Em layer 3D, R mostra as três rotações.
- **M:** o Path de cada máscara, só com cronômetro e keyframe. **E:** só os parâmetros de efeitos com keyframes. **U:** tudo o que tem keyframes.
- **Nada para mostrar:** uma linha curta avisa. Sem layer selecionada, o menu não abre.
- O menu segue a ação, não a letra: se o atalho for trocado em Settings, ele acompanha.

## Várias layers selecionadas (decidido)
- O menu mostra o valor da primeira selecionada e diz quantas layers estão selecionadas.
- **Arrastar o valor:** soma a mesma diferença em cada layer. Exemplo: +50 em X move todas 50, cada uma a partir de onde está.
- **Clicar e digitar:** todas vão para aquele valor. Em Position, é o anchor point de cada layer que chega ao ponto.
- **Cronômetro e ◆:** valem para todas as selecionadas (sugestão, confirmar no teste).
- Um único desfazer para tudo. Layers travadas ou sem aquela propriedade ficam de fora.
- Entra depois que o menu funcionar com uma layer, mas no mesmo PR.

## Animação
- Entrada em pop de escala com follow-through (passa um pouco do tamanho e assenta). Saída com o mesmo espírito, mais curta.
- Linhas que entram ou saem abrem e fecham espaço com suavidade.
- O nível de animação do Lumit manda: Full tem o pop, Minimal é quase instantâneo e None não anima.

## Como vou construir
- Um arquivo novo para o menu e outro para o "toque ou segurar". `timeline_panel_frb.dart` só recebe a ligação.
- Reaproveito as linhas da Timeline (`FoldRow`) e o popup do Lumit (`showLumitPopup`). Não prevejo mudança em Rust.

## Cuidados
- Campos de texto, janelas abertas e o editor de nós continuam donos das próprias teclas.
- Trocar de janela com a tecla presa cancela a espera, e a repetição automática da tecla é ignorada.
- `U` duas ou três vezes seguidas precisa continuar funcionando. Layer travada aparece só para leitura.
- O menu acompanha o playhead, e fecha se a layer for apagada ou a seleção mudar.

## Etapas
1. Toque ou segurar, com o menu para P, S, R, T e A.
2. M, E e U, várias teclas juntas e tirar a linha segurando de novo.
3. Várias layers selecionadas.
4. Animação, Studio e Lantern, manual (Timeline, Transform e Keyframes) e imagens.
5. Teste à mão do usuário.
6. Passada de bugs e otimização, com medição da abertura e do arraste de valor.
7. PR para a `nightly`, só com aprovação do usuário.

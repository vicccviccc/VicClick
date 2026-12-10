# Testes no Windows

Antes de usar em outros aplicativos, teste com uma janela vazia e não sensível.

1. Abra o programa e confira os três temas.
2. Teste 10 cliques simples com intervalo de 200 ms e depois clique duplo.
3. Teste posição fixa, incluindo um segundo monitor.
4. Verifique F6 e F12 com a janela em segundo plano.
5. Abra o Recorder, grave movimentos e cliques e reproduza uma vez.
6. Salve e reabra a macro JSON; tente abrir também um JSON inválido.
7. Encerre uma reprodução durante uma entrada mantida e confira se ela foi solta.
8. Feche o gravador durante a gravação; a captura deve parar.
9. Verifique que a gravação de teclas fica desabilitada por padrão.
10. Salve preferências, reabra o aplicativo e confira o tema e os atalhos.

Os testes automatizados validam o modelo de dados e o tamanho das estruturas Win32. Não substituem estes testes interativos.

11. Teste a mesma macro em uma janela de texto com entrada padrão e legada. Confira o pressionamento e a soltura das teclas e o F12. O modo legado deve voltar a ficar desligado após fechar o Recorder.
12. Grave intervalos distintos entre ações e reproduza em 0,5×, 1× e 2×. Verifique se o tempo entre eventos não é comprimido.

# VicClick

AutoClicker e gravador de macros para Windows, feito em Rust.

## Funções

- Intervalo de cliques, variação opcional, botão e tipo de clique.
- Repetição contínua ou limitada, posição atual ou fixa.
- Gravador de macros com reprodução, velocidade e arquivos JSON.
- Tema clássico, escuro e rota pixel art.
- Atalhos configuráveis e janela sempre visível.

## Atalhos padrão

| Tecla | Função |
|---|---|
| F6 | Iniciar/parar cliques |
| F7 | Gravar/parar gravação |
| F8 | Reproduzir/parar macro |
| F12 | Parada de emergência |

F7 e F8 só iniciam operações com o gravador aberto. F12 é reservado.

## Compilar

No Windows, instale Rust estável e as ferramentas C++ do Visual Studio (MSVC e Windows SDK).

```powershell
cargo test
cargo build --release
```

O executável fica em `target/release/vicclick.exe`. O GitHub Actions também gera um artefato para testes.

## Uso e limitações

O aplicativo usa SendInput. Alguns programas bloqueiam entradas simuladas, especialmente janelas elevadas. A gravação usa amostragem periódica; eventos muito rápidos podem não ser capturados. A roda do mouse não é gravada nesta versão.

Não há conta, servidor próprio ou envio de gravações. As macros são salvas somente quando solicitado. A captura de teclas é opcional, fica desligada ao abrir o aplicativo e só ocorre durante uma gravação iniciada pelo usuário. Nunca grave senhas. Use somente em atividades autorizadas.

O cenário de rota é original, inspirado em RPGs de portáteis, sem sprites ou logos oficiais.

A reprodução de teclas usa scan codes pela API SendInput quando disponíveis. Isso não garante compatibilidade com todos os programas e não altera as restrições de entrada do Windows.

O gravador tem um modo opcional de entrada legada para aplicações desktop autorizadas (`keybd_event` e `mouse_event`). O padrão continua sendo SendInput; o modo legado não confirma a entrega das entradas, e não é salvo nas preferências. Os intervalos da macro são preservados mesmo com atrasos de agendamento; a duração real pode aumentar ligeiramente.

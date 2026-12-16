# ARA 107 — Git do Zero

![Demonstração do ARA 107](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: grafo de commits com branch em vermelho neon">

**Versionamento essencial para quem está começando — commit, branch e merge clicando, sem medo de quebrar nada.**

O Git parece mágica até você enxergar o desenho: cada **commit** é uma foto dos
arquivos, cada **branch** é um ponteiro para uma foto e o **merge** junta duas
linhas do tempo. O ARA 107 é um repositório simulado em memória, fiel a essas
ideias, onde você pratica a história inteira — primeiro commit, branch de
experimento, commits dos dois lados e merge — com cada passo explicado em
português. Nenhum Git de verdade e nenhum arquivo seu são tocados.

## O que ele faz

- **Mesa de trabalho, área de preparo e foto** — `escrever` mexe na mesa,
  `add` diz "isto vai na foto" e `commit` guarda a foto para sempre, com
  mensagem e hash curto de 7 dígitos (determinístico).
- **Branches de verdade** — `branch` cria a linha paralela sem copiar nada,
  `checkout` remonta a mesa com a foto da outra branch e recusa trocar com
  mudanças não guardadas, explicando o porquê.
- **Merge de três vias** — junta os dois lados a partir do ancestral comum,
  reconhece o *fast-forward* (só avançar o ponteiro) e **detecta conflito**
  quando os dois lados mudam o mesmo arquivo de jeitos diferentes — sem juntar
  nada até você decidir.
- **`status` e `log`** — arquivos novos, modificados, apagados e preparados;
  histórico do mais novo ao mais antigo, como o `git log`.
- **Ações em JSON** — a história inteira é uma lista de ações
  (`escrever`, `add`, `commit`, `branch`, `checkout`, `merge`, `apagar`),
  fácil de montar, salvar e repetir: mesma lista, mesmo resultado.

## Demonstração (valores conferidos)

A demo embutida conta uma história completa (referência 2026-12-16): primeiro
commit com o README (`0daaf61`), receita do bolo (`2fcb43e`), branch `ideias`
com a ideia da cobertura (`693bfd6`), lista de compras na `main` (`78065f3`) e
o merge que junta tudo (`e83dcc6`, dois pais).

```console
$ ./bin/ara107 demo
```

Resultado: **5 commits, 2 branches** e 4 arquivos na mesa ao final
(`README.md`, `receita.txt`, `ideias.txt`, `lista.txt`).

![Interface: grafo de commits em grafite com vermelho neon](assets/print.png)

![Gráfico: commits por branch na demonstração](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem crates externas — nada é baixado.

```bash
./bin/ara107 demo                                   # história de demonstração
./bin/ara107 executar exemplo/acoes-exemplo.json    # roda a lista de ações
./bin/ara107 executar exemplo/acoes-exemplo.json --json
./bin/ara107 grafico                                # gera assets/grafico.svg
./bin/ara107 serve                                  # grafo web em 127.0.0.1:1070
./bin/ara107 --version
```

Na interface web, o **grafo de commits** é o herói: cada círculo é um commit,
as linhas mostram de quem cada foto nasceu e o círculo cheio é o merge. Os
botões **Novo commit**, **Criar branch e entrar** e **Voltar à main e fazer
merge** continuam a história clicando — ou recomece do zero e monte a sua.

## API local

Servidor só em `127.0.0.1:1070`, sem estado guardado — o cliente manda a lista
de ações e o servidor repete a história inteira:

| Rota | Método | O que devolve |
| --- | --- | --- |
| `/` | GET | interface do grafo de commits |
| `/api/health` | GET | `{"ok":true,"agente":"ara107","porta":1070,…}` |
| `/api/demo` | GET | história da demo: eventos, grafo, status e log |
| `/api/simular` | POST | `{"acoes":[…]}` → eventos, grafo, status e log |

## Testes

```bash
make check   # testes + gráfico byte a byte + demo + exemplo
```

12 testes de integração (commit, preparo, isolamento entre branches, checkout
com mesa suja, merge de três vias, fast-forward, conflito, status, JSON,
demo/gráfico determinísticos e servidor), todos offline.

## Privacidade

Local e privado por desenho: servidor só em `127.0.0.1`, sem CDN, sem
telemetria e sem tocar o disco — o repositório é simulado em memória e some
quando a sessão acaba.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

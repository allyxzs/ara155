<p align="center"><img src="assets/demo.gif" alt="ARA 155 Espanhol Essencial em ação" width="880"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 155" width="96"></p>

# ARA 155 · Espanhol Essencial

> **O espanhol parece português — até a *embarazada* aparecer.**

Agente local e privado da família ARA (Fundamentos & Aprendizado) com as
primeiras frases em espanhol e os **20 falsos amigos** que mais derrubam
brasileiros: *vaso* é copo, *rato* é um momento, *exquisito* é delicioso e
*oficina* é escritório. Cada falso amigo vem com o que ele **parece**, o que
ele **significa**, um exemplo com tradução, tema e nível de perigo. O quiz
coloca a armadilha entre as opções de propósito — para você nunca mais cair.

![Interface do ARA 155](assets/print.png)

## O que ele faz

- **12 primeiras frases** com tradução e pronúncia aproximada.
- **20 falsos amigos** curados (casa, comida, trabalho, pessoas, tempo…),
  com exemplo real de uso e nível de perigo 1–3.
- **Duelo “parece × significa”** na interface web, cartão a cartão.
- **Quiz determinístico** de 8 perguntas; a opção-armadilha está sempre lá.
  A correção devolve placar, percentual, nível e os ids para revisar.
- **Busca sem acento** (`falsos gravida` acha *embarazada*).
- **Gráfico SVG** gerado pelo próprio código, byte a byte determinístico.
- Rust só com a biblioteca padrão: zero crates, zero rede.

![Falsos amigos por tema](assets/grafico.svg)

## Exemplo conferido (demo)

`./bin/ara155 demo` roda offline com dados fixos (data de referência
2026-12-16). Trecho real da saída:

```json
{
  "agente": "ara155",
  "total_frases": 12,
  "total_falsos_amigos": 20,
  "falso_amigo_exemplo": {
    "id": 1,
    "espanhol": "embarazada",
    "parece": "embaraçada / envergonhada",
    "significa": "grávida",
    "exemplo": "Mi hermana está embarazada.",
    "traducao": "Minha irmã está grávida.",
    "tema": "pessoas",
    "perigo": 3
  },
  "resultado_exemplo": {
    "acertos": 7,
    "total": 8,
    "percentual": 88,
    "nivel": "não cai mais nas armadilhas",
    "revisar": [
      15
    ]
  }
}
```

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```sh
./bin/ara155 demo                            # demonstração offline
./bin/ara155 frases                          # as 12 primeiras frases
./bin/ara155 falsos vaso                     # busca um falso amigo
./bin/ara155 quiz exemplo/quiz-exemplo.json  # corrige o quiz do exemplo
./bin/ara155 grafico assets/grafico.svg      # regenera o gráfico
./bin/ara155 serve                           # web em http://127.0.0.1:1550
make check                                   # testes + gráfico + demo + quiz
```

O arquivo do quiz é um JSON simples:
`{"respostas": {"1": "grávida", "3": "copo"}}` (id → texto da opção, ou
índice 0–3).

## API local

Servidor apenas em `127.0.0.1:1550`:

| Rota | Descrição |
|---|---|
| `GET /` | interface web (duelo + quiz) |
| `GET /api/health` | `{"ok": true, "agente": "ara155", "porta": 1550}` |
| `GET /api/demo` | frases, falsos amigos, quiz e resultado de exemplo |
| `POST /api/quiz` | `{"respostas": {...}}` → placar e revisão |

## Testes

```sh
cargo test
```

Cobrem os dados (clássicos conferidos um a um), busca sem acento, quiz
determinístico com armadilha, correção por texto e índice, parser de
respostas, demo/gráfico byte a byte, o exemplo do repositório e o servidor
(health/demo/página/POST/404) em porta efêmera.

## Privacidade

Local e privado por desenho: sem rede externa, sem CDN, sem telemetria, sem
conta. O servidor escuta só em `127.0.0.1`. As pronúncias são aproximações
para brasileiros; o espanhol varia por país e este agente é um ponto de
partida, não um curso completo.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).

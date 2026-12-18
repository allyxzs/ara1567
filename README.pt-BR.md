# ARA 1567 · Caderno de Direitos Musicais

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1567 Caderno de Direitos Musicais demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1567 logo" width="96" align="left">

**Cada sulco contabilizado: divisões, registro e estimativas de royalties.**

Music royalties and rights notebook — sulcos de direitos do vinil · só local. Tudo roda na sua máquina: só biblioteca padrão, zero dependências, sem telemetria, sem rede externa, sem CDN. Suas entradas nunca saem de `127.0.0.1`.

<br clear="left">

![A página local](assets/print.png)

## O que faz

- Validação de splits: participações devem somar 100% ou a faixa é bloqueada, com estimativa por autor.
- Modelo simplificado de royalties: streams × seu valor + sincronização, metade edição / metade master, master pela sua participação.
- Nota de prontidão por registro, ISRC, editora e master — as lacunas de papelada que atrasam pagamento, nomeadas.
- **Trilingual interface** — complete EN (default) / PT / ES page with a visible selector and the preference saved in `localStorage`; READMEs in the three languages.

![Notas da demo determinística, geradas pelo próprio agente](assets/grafico.svg)

## Exemplo real (demo determinística)

```console
$ ./bin/ara1567 demo
ARA 1567 — Music Rights Notebook (demo, 2026-12-18)
- Unfinished Splits (fictional)  score 15  blocked  est. 223.13  [shares_not_100, not_registered, missing_isrc, no_publisher]
- Bedroom Demo (fictional)  score 50  review  est. 0  [not_registered, missing_isrc, no_publisher, zero_streams]
- Label Release (fictional)  score 85  review  est. 6277.6  [low_master_share]
- Co-write Ballad (fictional)  score 85  review  est. 1353  [no_publisher]
- Midnight Groove (fictional)  score 100  ready  est. 1512
- Sync Placement Song (fictional)  score 100  ready  est. 7540
6 items · average 72.5 · flagged 4 · top Sync Placement Song (fictional) · total estimated 16905.73
next: fix_splits, register_work, add_isrc, confirm_publisher, audit_statements, seek_counsel
```

Input format: `{"tracks":[...]}` — cada uma com `id`, `title`, `streams`, `ratePerStream`, `syncFee` opcional, `masterSharePct`, `registered`, `isrc`, `publisher` e `writers:[{name,sharePct}]`.

```console
./bin/ara1567 audit exemplo/tracks.json
./bin/ara1567 audit exemplo/tracks.json --json
```

## Como rodar

Requires Rust / Cargo (stable). Sem instalação, sem dependências, sem conta. O servidor escuta só em `127.0.0.1:15670`.

```console
./bin/ara1567 demo            # offline deterministic demo (fictional data, 2026-12-18)
./bin/ara1567 audit exemplo/tracks.json
./bin/ara1567 grafico         # deterministic SVG chart
./bin/ara1567 serve           # http://127.0.0.1:15670/
./bin/ara1567 --version
make test
make check                   # tests + chart diff + demo + example
```

CLI accepts `--lang en|pt|es` for its title line; the page and READMEs cover the three languages fully.

## API local

| Rota | Descrição |
|---|---|
| `GET /` | Página trilíngue (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1567","porta":15670}` |
| `GET /api/demo` | Deterministic demo analysis |
| `POST /api/audit` | Main analysis (JSON body as above) |

Entrada inválida retorna HTTP 400 com mensagem `error` clara.

## Testes

```console
make test
```

11 testes cobrem as regras do núcleo, validação, demo e gráfico determinísticos, o contrato HTTP e a regra trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor + preferência salva + inglês padrão no HTML servido, e os três READMEs se linkando).

## Privacidade

Tudo roda na sua máquina: só biblioteca padrão, zero dependências, sem telemetria, sem rede externa, sem CDN. Suas entradas nunca saem de `127.0.0.1`.

## Limites honestos

As estimativas são um modelo educacional simplificado, não são contabilidade nem aconselhamento jurídico. Valores reais, regras das sociedades e contratos decidem o pagamento; confirme com sua sociedade, editora e assessoria jurídica qualificada.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.

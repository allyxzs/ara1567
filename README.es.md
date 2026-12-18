# ARA 1567 · Cuaderno de Derechos Musicales

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1567 Cuaderno de Derechos Musicales demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1567 logo" width="96" align="left">

**Cada surco contabilizado: repartos, registro y estimaciones de regalías.**

Music royalties and rights notebook — surcos de derechos del vinilo · solo local. Todo funciona en tu máquina: solo biblioteca estándar, cero dependencias, sin telemetría, sin red externa, sin CDN. Tus entradas nunca salen de `127.0.0.1`.

<br clear="left">

![La página local](assets/print.png)

## Qué hace

- Validación de repartos: las participaciones deben sumar 100% o la pista se bloquea, con estimación por autor.
- Modelo simplificado de regalías: reproducciones × tu valor + sincronización, mitad edición / mitad máster, máster según tu participación.
- Nota de preparación por registro, ISRC, editora y máster: las lagunas de papeleo que retrasan el pago, nombradas.
- **Trilingual interface** — complete EN (default) / PT / ES page with a visible selector and the preference saved in `localStorage`; READMEs in the three languages.

![Puntuaciones de la demo determinista, generadas por el propio agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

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

Input format: `{"tracks":[...]}`: cada una con `id`, `title`, `streams`, `ratePerStream`, `syncFee` opcional, `masterSharePct`, `registered`, `isrc`, `publisher` y `writers:[{name,sharePct}]`.

```console
./bin/ara1567 audit exemplo/tracks.json
./bin/ara1567 audit exemplo/tracks.json --json
```

## Cómo ejecutar

Requires Rust / Cargo (stable). Sin instalación, sin dependencias, sin cuenta. El servidor escucha solo en `127.0.0.1:15670`.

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

| Ruta | Descripción |
|---|---|
| `GET /` | Página trilingüe (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1567","porta":15670}` |
| `GET /api/demo` | Deterministic demo analysis |
| `POST /api/audit` | Main analysis (JSON body as above) |

La entrada inválida devuelve HTTP 400 con un mensaje `error` claro.

## Pruebas

```console
make test
```

11 pruebas cubren las reglas del núcleo, la validación, la demo y el gráfico deterministas, el contrato HTTP y la regla trilingüe (diccionarios EN/PT/ES con las mismas claves, selector + preferencia guardada + inglés por defecto en el HTML servido, y los tres README enlazándose).

## Privacidad

Todo funciona en tu máquina: solo biblioteca estándar, cero dependencias, sin telemetría, sin red externa, sin CDN. Tus entradas nunca salen de `127.0.0.1`.

## Límites honestos

Las estimaciones son un modelo educativo simplificado, no son contabilidad ni asesoramiento jurídico. Los valores reales, las reglas de las sociedades y los contratos deciden el pago; confirma con tu sociedad, editora y asesoría jurídica cualificada.

## Licencia

MIT: ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.

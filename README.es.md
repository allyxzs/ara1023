# ARA 1023 — Guardián de Calidad del Aire

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Un escudo atmosférico: riesgos de humo, polvo, ozono y tráfico con prevención.

## Qué hace
Puntúa cuatro riesgos del aire (humo, polvo, ozono, tráfico) en semáforos, los combina en un nivel general de escudo y arma una lista de prevención.

## Ejemplo (demo)
```bash
./bin/ara1023 demo
./bin/ara1023 guardian exemplo/risks.json
```
```text
{
  "date":"2026-12-17",
  "risks":[{
  "id":"smoke",
  "score":7,
  "level":"red"
},
  {
  "id":"dust",
  "score":4,
  "level":"yellow"
},
  {
  "id":"ozone",
  "score":6,
  "level":"yellow"
},
  {
  "id":"traffic",
  "score":8,
  "level":"red"
}],
  "overall_score":7,
  "overall_level":"red",
  "sensitive":true,
  "prevention":["check_official",
  "close_windows",
  "run_filter",
  "mask_out",
  "avoid_traffic",
  "hydrate"]
}
```

![Captura de la interfaz](assets/print.png)

## Gráfico generado por el propio código
![grafico](assets/grafico.svg)

## Cómo ejecutar
```bash
./bin/ara1023 serve   # http://127.0.0.1:10230
./bin/ara1023 --version
make check
```
Rust, standard library only, zero dependencies. Interface in English, Portuguese and Spanish (selector, saved preference, English by default).

## API
- `GET /api/health` → `{"ok":true,"agente":"ara1023","porta":10230}`
- `GET /api/demo`
- `POST /api/guardian` with the JSON shape of `exemplo/risks.json`

## Pruebas
```bash
make test
make check   # tests + deterministic grafico.svg diff + demo + example
```

## Privacidad
Local and private: binds only `127.0.0.1:10230`, no external network, no CDN, no telemetry.

## Límites honestos
Límites honestos: estimaciones educativas y locales a partir de los datos que usted aporta. No reemplaza a organismos oficiales de calidad del aire, orientación médica ni de emergencia. Los datos de la demo son ficticios y fijos (2026-12-17). Nada sale de su máquina.

## Licencia
MIT © 2026 allyxzs

# ARA 1023 — Guardião de Qualidade do Ar

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Um escudo atmosférico: riscos de fumaça, poeira, ozônio e tráfego com prevenção.

## O que faz
Pontua quatro riscos do ar (fumaça, poeira, ozônio, tráfego) em semáforos, combina num nível geral de escudo e monta uma lista de prevenção.

## Exemplo (demo)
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

![Print da interface](assets/print.png)

## Gráfico gerado pelo próprio código
![grafico](assets/grafico.svg)

## Como rodar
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

## Testes
```bash
make test
make check   # tests + deterministic grafico.svg diff + demo + example
```

## Privacidade
Local and private: binds only `127.0.0.1:10230`, no external network, no CDN, no telemetry.

## Limites honestos
Limites honestos: estimativas educativas e locais a partir dos dados que você fornece. Não substitui órgãos oficiais de qualidade do ar, orientação médica ou de emergência. Dados da demo são fictícios e fixos (2026-12-17). Nada sai da sua máquina.

## Licença
MIT © 2026 allyxzs

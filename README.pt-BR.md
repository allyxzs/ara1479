[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

# ARA 1479 — Gravitational Waves Lab

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Ouça dois buracos negros em espiral — chirp, fusão e ringdown.

**laboratório de demonstração de chirp e fusão de ondas gravitacionais** · Rust · local-first · `127.0.0.1:14790` · EN/PT/ES

## O que faz

- Massa chirp, frequência ISCO e massa final de uma fusão binária
- Estimativa da deformação de pico a qualquer distância (escala 1/D)
- Amostras determinísticas da forma de onda chirp (inspiral → fusão → ringdown)
- SNR de brinquedo para sentir por que distância e massa importam

## Demo (saída real)

```bash
./bin/ara1479 demo
```

```json
{
  "headline": {
    "chirp_mass": 28.096,
    "isco_hz": 67.69,
    "peak_strain": "1.0000e-21",
    "final_mass": 61.75,
    "toy_snr": 24.0
  }
}
```

![Print da interface escura premium](assets/print.png)

## Gráfico gerado pelo agente

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1479 serve          # http://127.0.0.1:14790
./bin/ara1479 demo
./bin/ara1479 analyze exemplo/events.json
./bin/ara1479 grafico assets/grafico.svg
./bin/ara1479 --version
make check
```

Comando principal no exemplo incluído: `./bin/ara1479 analyze exemplo/events.json`.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1479","porta":14790}`
- `GET /api/demo` — deterministic offline demo
- `POST /api/analyze` — JSON body with the panel fields; returns the computed results

The web UI is complete in English, Portuguese and Spanish (selector + saved
preference, English by default).

## Testes

```bash
make check
```

Tests cover the core math, the HTTP API and the three languages (same i18n
keys in EN/PT/ES, linked READMEs), plus a byte-for-byte `grafico.svg` diff.

## Privacidade

Local and private: the server binds only to `127.0.0.1:14790`, standard
library only, zero dependencies, no CDN, no telemetry, nothing leaves your
machine.

## Limites honestos

Modelos educativos de brinquedo, com fórmulas de livro-texto e dados fictícios fixos na demo. Não substitui instrumentos profissionais, dados oficiais (COBE/WMAP/Planck, LIGO/Virgo/KAGRA, IceCube, Pierre Auger) nem aconselhamento de especialistas.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).

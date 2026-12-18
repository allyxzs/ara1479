[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

# ARA 1479 — Gravitational Waves Lab

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Escucha dos agujeros negros en espiral: chirp, fusión y ringdown.

**laboratorio de demostración de chirp y fusión de ondas gravitacionales** · Rust · local-first · `127.0.0.1:14790` · EN/PT/ES

## Qué hace

- Masa chirp, frecuencia ISCO y masa final de una fusión binaria
- Estimación de la deformación pico a cualquier distancia (escala 1/D)
- Muestras deterministas de la forma de onda chirp (inspiral → fusión → ringdown)
- SNR de juguete para sentir por qué importan distancia y masa

## Demo (salida real)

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

![Captura de la interfaz oscura premium](assets/print.png)

## Gráfico generado por el agente

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1479 serve          # http://127.0.0.1:14790
./bin/ara1479 demo
./bin/ara1479 analyze exemplo/events.json
./bin/ara1479 grafico assets/grafico.svg
./bin/ara1479 --version
make check
```

Comando principal con el ejemplo incluido: `./bin/ara1479 analyze exemplo/events.json`.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1479","porta":14790}`
- `GET /api/demo` — deterministic offline demo
- `POST /api/analyze` — JSON body with the panel fields; returns the computed results

The web UI is complete in English, Portuguese and Spanish (selector + saved
preference, English by default).

## Pruebas

```bash
make check
```

Tests cover the core math, the HTTP API and the three languages (same i18n
keys in EN/PT/ES, linked READMEs), plus a byte-for-byte `grafico.svg` diff.

## Privacidad

Local and private: the server binds only to `127.0.0.1:14790`, standard
library only, zero dependencies, no CDN, no telemetry, nothing leaves your
machine.

## Límites honestos

Modelos educativos de juguete, con fórmulas de libro de texto y datos ficticios fijos en la demo. No sustituye instrumentos profesionales, datos oficiales (COBE/WMAP/Planck, LIGO/Virgo/KAGRA, IceCube, Pierre Auger) ni asesoramiento experto.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).

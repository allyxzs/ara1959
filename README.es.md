# ara1959 · Planificador de Proteína Vegetal

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Un bol de proteína por secciones: fuentes, grupos y cómo suman hasta tu meta.**

## Qué hace

Suma la proteína vegetal de los alimentos y valores de etiqueta que ingresas, detalla el total por alimento y por grupo (legumbre, soja, grano, fruto seco y más), lo compara con una meta definida por ti y señala combinaciones como legumbre + grano y la variedad de grupos.

## Demo (determinista, sin conexión)

```bash
./bin/ara1959 demo
./bin/ara1959 protein exemplo/protein.json
```

```json
{
  "total_protein_g": 62.3,
  "foods": 5,
  "groups": 4,
  "target_protein_g": 60,
  "target_pct": 103.8,
  "items": [
    {
      "name": "Lentils cooked",
      "group": "legume",
      "grams": 250,
      "protein_g": 22.5,
      "share_pct": 36.1
    },
    {
      "name": "Tofu",
      "group": "soy",
      "grams": 150,
      "protein_g": 12,
      "share_pct": 19.3
    },
    {
      "name": "Quinoa cooked",
      "group": "grain",
      "grams": 200,
      "protein_g": 8.8,
      "share_pct": 14.1
    },
    {
      "name": "Peanut butter",
      "group": "nut-seed",
      "grams": 32,
      "protein_g": 8,
      "share_pct": 12.8
    },
    {
      "name": "Edamame",
      "group": "soy",
      "grams": 100,
      "protein_g": 11,
      "share_pct": 17.7
    }
  ],
  "by_group": [
    {
      "group": "legume",
      "protein_g": 22.5
    },
    {
      "group": "soy",
      "protein_g": 23
    },
    {
      "group": "grain",
      "protein_g": 8.8
    },
    {
      "group": "nut-seed",
      "protein_g": 8
    }
  ],
  "notes": [
    "legume + grain pairing present: a classic way to broaden amino-acid coverage across the day",
    "protein comes from 4 groups: variety helps cover different nutrients",
    "target is your own number: this planner only does the arithmetic"
  ]
}
```

![Screenshot](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1959 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1959 serve        # http://127.0.0.1:19590
./bin/ara1959 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1959","porta":19590}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/protein` | cálculo principal, cuerpo JSON como `exemplo/protein.json` |

Todos los endpoints son JSON local; nada sale de tu máquina. El servidor escucha solo en 127.0.0.1.

## Pruebas

```bash
make check
```

Las pruebas cubren la matemática de proteína y totales por grupo, notas de combinación, errores de validación, la página trilingüe (diccionarios EN/PT/ES, selector, preferencia guardada) y los tres README enlazados.

## Privacidad

Local-first: sin cuentas, sin telemetría, sin llamadas de red externas, cero dependencias (solo biblioteca estándar). Tus datos quedan en tu máquina.

## Límites honestos

Información general solamente — no es consejo médico ni nutricional individual, y no define tu meta. Las necesidades de proteína varían por persona, actividad y salud; habla con un profesional cualificado sobre tu dieta. Los valores vienen de las etiquetas ingresadas, revísalos.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).

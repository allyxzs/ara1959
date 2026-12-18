# ara1959 · Planejador de Proteína Vegetal

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Uma tigela de proteína por seções: fontes, grupos e como somam até a sua meta.**

## O que faz

Soma a proteína vegetal dos alimentos e valores de rótulo que você informa, detalha o total por alimento e por grupo (leguminosa, soja, grão, oleaginosa e outros), compara com uma meta definida por você e aponta combinações como leguminosa + grão e a variedade de grupos.

## Demo (determinística, offline)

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

Gráfico gerado pela própria ferramenta (`./bin/ara1959 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1959 serve        # http://127.0.0.1:19590
./bin/ara1959 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês por padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1959","porta":19590}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/protein` | cálculo principal, corpo JSON como `exemplo/protein.json` |

Todos os endpoints são JSON local; nada sai da sua máquina. O servidor escuta só em 127.0.0.1.

## Testes

```bash
make check
```

Os testes cobrem a matemática de proteína e totais por grupo, notas de combinação, erros de validação, a página trilíngue (dicionários EN/PT/ES, seletor, preferência salva) e os três READMEs linkados.

## Privacidade

Local-first: sem contas, sem telemetria, sem chamadas de rede externas, zero dependências (só biblioteca padrão). Seus dados ficam na sua máquina.

## Limites honestos

Informação geral apenas — não é conselho médico nem nutricional individual, e não define a sua meta. Necessidades de proteína variam por pessoa, atividade e saúde; fale com um profissional qualificado sobre a sua dieta. Os valores vêm dos rótulos informados, confira-os.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

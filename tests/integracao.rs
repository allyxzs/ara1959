use ara1959::grafico::grafico_svg;
use ara1959::nucleo::{demo_input, parse_input, plan, run_json};
use ara1959::web::{handle, health_json, PAGINA};

#[test]
fn demo_totals() {
    let r = plan(&demo_input()).unwrap();
    assert_eq!(r.total_protein_g, 62.3);
    assert_eq!(r.foods, 5);
    assert_eq!(r.groups, 4);
    assert_eq!(r.target_pct, 103.8);
}

#[test]
fn items_and_groups() {
    let r = plan(&demo_input()).unwrap();
    assert_eq!(r.items[0].protein_g, 22.5);
    assert_eq!(r.items[0].share_pct, 36.1);
    let soy = r.by_group.iter().find(|(g, _)| g == "soy").unwrap();
    assert_eq!(soy.1, 23.0);
    assert!(r.notes.iter().any(|n| n.contains("legume + grain")));
    assert!(r.notes.iter().any(|n| n.contains("only does the arithmetic")));
}

#[test]
fn parse_example_file() {
    let src = include_str!("../exemplo/protein.json");
    assert_eq!(parse_input(src).unwrap().foods.len(), 5);
    assert!(run_json(src).unwrap().contains("\"total_protein_g\": 62.3"));
}

#[test]
fn validation_errors() {
    assert!(run_json("{\"foods\":[]}").is_err());
    assert!(run_json("{\"foods\":[{\"name\":\"X\",\"grams\":0,\"protein_per_100g\":5}]}").is_err());
    assert!(run_json("{\"foods\":[{\"name\":\"X\",\"grams\":10,\"protein_per_100g\":150}]}").is_err());
    assert!(run_json("{}").is_err());
}

#[test]
fn health_and_api() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1959\",\"porta\":19590}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200);
    assert!(body.contains("total_protein_g"));
    let (code, _, _) = handle("POST", "/api/protein", include_str!("../exemplo/protein.json"));
    assert_eq!(code, 200);
    let (code, _, _) = handle("POST", "/api/protein", "{}");
    assert_eq!(code, 400);
}

#[test]
fn grafico_is_deterministic_svg() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.contains("<svg") && a.contains("Lentils cooked") && a.contains("22.5"));
}

#[test]
fn page_is_trilingual_with_disclaimer() {
    for needle in ["Plant-Based Protein Planner", "Planejador de Proteína Vegetal",
                   "Planificador de Proteína Vegetal", "data-lang=\"en\"", "data-lang=\"pt\"",
                   "data-lang=\"es\"", "localStorage", "ara1959-lang",
                   "not medical or individual nutrition advice",
                   "não é conselho médico nem nutricional individual",
                   "no es consejo médico ni nutricional individual"] {
        assert!(PAGINA.contains(needle), "missing {needle}");
    }
    for key in ["title", "slogan", "inputLabel", "run", "resultLabel", "disclaimer", "footer", "stat1", "stat4"] {
        assert_eq!(PAGINA.matches(&format!("\"{key}\":")).count(), 3, "key {key}");
    }
}

#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{f}");
        assert!(text.contains("assets/demo.gif"), "{f}");
    }
}

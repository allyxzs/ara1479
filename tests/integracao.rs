use ara1479::nucleo::*;
use ara1479::web::{handle, PAGE};

#[test]
fn chirp_mass_gw150914_like() {
    assert!((chirp_mass(36.0, 29.0) - 28.1).abs() < 0.3);
}
#[test]
fn isco_scales_inverse_mass() {
    assert!((isco_hz(36.0, 29.0) - 67.7).abs() < 0.5);
    assert!(isco_hz(10.0, 10.0) > isco_hz(50.0, 50.0));
}
#[test]
fn strain_falls_with_distance() {
    assert!((peak_strain(36.0, 29.0, 410.0) - 1e-21).abs() < 1e-23);
    assert!(peak_strain(36.0, 29.0, 820.0) < peak_strain(36.0, 29.0, 410.0));
}
#[test]
fn final_mass_radiates() {
    assert!((final_mass(36.0, 29.0) - 61.75).abs() < 0.01);
}
#[test]
fn waveform_sweeps_up() {
    let w = waveform(240);
    assert_eq!(w.len(), 240);
    let early = w[..40].iter().fold(0.0f64, |a, b| a.max(b.abs()));
    let late = w[160..210].iter().fold(0.0f64, |a, b| a.max(b.abs()));
    assert!(late > early * 3.0);
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("chirp"));
}
#[test]
fn api_health_demo_analyze() {
    let (code, _, body) = handle("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"agente\":\"ara1479\""));
    assert!(body.contains("14790"));
    let (_, _, demo) = handle("GET", "/api/demo", "");
    assert!(demo.contains("headline"));
    let (code, _, out) = handle("POST", "/api/analyze",
        "{\"m1\":36,\"m2\":29,\"distance_mpc\":410}");
    assert_eq!(code, 200);
    assert!(out.contains("chirp_mass"));
    let (code, _, _) = handle("POST", "/api/analyze", "{\"m1\":-1}");
    assert_eq!(code, 400);
}
#[test]
fn i18n_three_dicts_same_keys() {
    for lang in ["\"en\":", "\"pt\":", "\"es\":"] {
        assert!(PAGE.contains(lang), "missing {}", lang);
    }
    // every UI key appears exactly once per language (3 times total)
    for key in ["tagline", "run", "results", "chirp", "isco", "strain", "local_note"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {}", key);
    }
    for token in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                  "localStorage", "ara1479-lang"] {
        assert!(PAGE.contains(token), "missing {}", token);
    }
}
#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for fn_ in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, fn_)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(other), "{} missing {}", fn_, other);
        }
    }
}

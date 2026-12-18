//! ARA 1479 Gravitational Waves Lab — core math, std only.

pub fn chirp_mass(m1: f64, m2: f64) -> f64 {
    (m1 * m2).powf(0.6) / (m1 + m2).powf(0.2)
}

/// ISCO gravitational-wave frequency for total mass M (solar masses): ~4400/M Hz.
pub fn isco_hz(m1: f64, m2: f64) -> f64 { 4400.0 / (m1 + m2) }

/// Peak strain, toy scaling anchored on GW150914-like event
/// (36+29 Msun at 410 Mpc -> h ~ 1e-21).
pub fn peak_strain(m1: f64, m2: f64, distance_mpc: f64) -> f64 {
    let mc = chirp_mass(m1, m2);
    let mc_ref = chirp_mass(36.0, 29.0);
    1.0e-21 * (mc / mc_ref).powf(5.0 / 3.0) * (410.0 / distance_mpc)
}

pub fn final_mass(m1: f64, m2: f64) -> f64 { (m1 + m2) * 0.95 } // ~5% radiated

pub fn toy_snr(m1: f64, m2: f64, distance_mpc: f64) -> f64 {
    24.0 * (peak_strain(m1, m2, distance_mpc) / 1.0e-21)
}

pub fn analyze(m1: f64, m2: f64, distance_mpc: f64) -> String {
    format!(
        "{{\"m1\":{},\"m2\":{},\"distance_mpc\":{},\"chirp_mass\":{:.3},\"isco_hz\":{:.2},\"peak_strain\":{:.4e},\"final_mass\":{:.2},\"toy_snr\":{:.2},\"radiated_mass\":{:.2}}}",
        m1, m2, distance_mpc, chirp_mass(m1, m2), isco_hz(m1, m2),
        peak_strain(m1, m2, distance_mpc), final_mass(m1, m2),
        toy_snr(m1, m2, distance_mpc), (m1 + m2) * 0.05)
}

/// Deterministic chirp waveform samples: inspiral sweep, merger, ringdown.
pub fn waveform(samples: usize) -> Vec<f64> {
    (0..samples).map(|i| {
        let t = i as f64 / (samples - 1) as f64;
        let freq = 4.0 + 46.0 * t.powf(2.6);
        let amp = if t < 0.86 { 0.08 + 0.92 * (t / 0.86).powf(2.2) }
                  else { (-(t - 0.86) * 22.0).exp() };
        amp * (2.0 * std::f64::consts::PI * freq * t * 0.32).sin()
    }).collect()
}

pub fn demo_json() -> String {
    format!(
        "{{\"agente\":\"ara1479\",\"reference\":\"fixed fictional demo, 2026-12-18\",\"headline\":{},\"events\":[{},{}]}}",
        analyze(36.0, 29.0, 410.0), analyze(14.2, 7.5, 320.0), analyze(30.0, 30.0, 1000.0))
}

pub fn grafico_svg() -> String {
    let wave = waveform(240);
    let pts: Vec<String> = wave.iter().enumerate()
        .map(|(i, y)| format!("{:.1},{:.1}", 60.0 + i as f64 * 2.8, 210.0 - y * 130.0))
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"400\" viewBox=\"0 0 760 400\">\
<rect width=\"760\" height=\"400\" fill=\"#0b1322\"/>\
<text x=\"60\" y=\"42\" fill=\"#22d3ee\" font-family=\"sans-serif\" font-size=\"22\">ARA 1479 — chirp waveform (inspiral, merger, ringdown)</text>\
<line x1=\"60\" y1=\"210\" x2=\"732\" y2=\"210\" stroke=\"#164e63\"/>\
<polyline points=\"{}\" fill=\"none\" stroke=\"#22d3ee\" stroke-width=\"2.5\"/>\
<text x=\"60\" y=\"372\" fill=\"#9db4cf\" font-family=\"sans-serif\" font-size=\"14\">time → · frequency and amplitude sweep up to merger (toy model)</text></svg>\n",
        pts.join(" "))
}

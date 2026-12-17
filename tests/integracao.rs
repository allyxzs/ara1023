
use ara1023::{demo_json, grafico_svg, guardian, guardian_json, level, web};
use std::collections::BTreeSet;

#[test]
fn demo_shield() {
    let j = demo_json();
    assert!(j.contains("\"overall_level\":\"red\"") || j.contains("\"overall_level\":\"yellow\""));
    assert!(j.contains("mask_out") || j.contains("close_windows"));
    assert!(j.contains("\"id\":\"traffic\",\"score\":8"));
}
#[test]
fn levels() { assert_eq!(level(2), "green"); assert_eq!(level(5), "yellow"); assert_eq!(level(9), "red"); }
#[test]
fn invalid_scores() { assert!(guardian(11, 0, 0, 0, false).is_err()); assert!(guardian_json("{}").is_err()); }
#[test]
fn json_input() {
    let j = guardian_json("{\"smoke\":1,\"dust\":2,\"ozone\":3,\"traffic\":4,\"sensitive\":false}").unwrap();
    assert!(j.contains("\"overall_score\":2"));
}
#[test]
fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("ARA 1023")); }
#[test]
fn trilingual() {
    for s in ["localStorage", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(web::PAGINA.contains(s), "{}", s);
    }
    // extract I18N JSON and compare key sets per language (simple scan)
    let start = web::PAGINA.find("const I18N=").unwrap() + "const I18N=".len();
    let end = web::PAGINA[start..].find(";\n").unwrap() + start;
    let dict = &web::PAGINA[start..end];
    let keys = |lang: &str| -> BTreeSet<String> {
        let ls = dict.find(&format!("\"{}\": {{", lang)).unwrap();
        let seg = &dict[ls..];
        let le = seg.find("}, \"").unwrap_or(seg.len());
        let seg = &seg[..le];
        let mut set = BTreeSet::new();
        let mut rest = seg;
        while let Some(i) = rest.find('"') {
            let r = &rest[i + 1..];
            if let Some(j) = r.find('"') {
                let k = &r[..j];
                if r[j..].starts_with("\":") { set.insert(k.to_string()); }
                rest = &r[j + 1..];
            } else { break; }
        }
        set.remove(lang);
        set
    };
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let b = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{}", f));
        assert!(b.contains("README.pt-BR.md") && b.contains("README.es.md"));
    }
}

//! Smoke-Test: Die drei Pfadabhängigkeiten des Test-Workspace müssen
//! auflösbar und linkbar sein. Scheitert der Build oder das Linken einer
//! der Crates, ist dieser Test rot.

#[test]
fn workspace_crates_are_linked() {
    use calc_backend as _;
    use calc_core as _;
    use calc_frontend as _;
}

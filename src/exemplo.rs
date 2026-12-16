//! Suíte de demonstração embutida: o mesmo arquivo de exemplo/suite.json
//! (loja virtual fictícia, data de referência fixa), avaliado de forma
//! determinística e offline.

use crate::nucleo::{avaliar, suite_de_json, Boletim, Suite};

pub const SUITE_DEMO_JSON: &str = include_str!("../exemplo/suite.json");

pub fn suite_demo() -> Suite {
    suite_de_json(SUITE_DEMO_JSON).expect("a suíte de demonstração embutida é válida")
}

pub fn boletim_demo() -> Boletim {
    avaliar(&suite_demo())
}

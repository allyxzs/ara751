//! Testes de integração do ARA 751: âncoras da demo, notas por teste e
//! por disciplina, redundância, JSON, rotas do servidor e CLI.

use std::process::Command;

use ara751::exemplo::{boletim_demo, suite_demo, SUITE_DEMO_JSON};
use ara751::grafico::{grafico_de, grafico_svg};
use ara751::json::{analisar, boletim_json, campo_string, Valor};
use ara751::nucleo::{
    avaliar, carimbo_de, conceito, nome_generico, nota_do_teste, percentil95, relatorio_texto,
    suite_de_json, Suite, Teste,
};
use ara751::web::{pagina, rotear};

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05
}

fn teste(nome: &str, duracao_ms: f64, asserts: u32) -> Teste {
    Teste {
        nome: nome.to_string(),
        arquivo: "tests/x.rs".to_string(),
        duracao_ms,
        asserts,
        ramos_cobertos: 9,
        ramos_total: 10,
        flaky: false,
        assinatura: String::new(),
    }
}

#[test]
fn demo_ancoras() {
    let b = boletim_demo();
    assert_eq!(b.suite, "loja-virtual");
    assert_eq!(b.data_referencia, "2026-12-16");
    assert_eq!(b.total_testes, 16);
    assert_eq!(b.duracao_total_ms, 16015.0);
    assert_eq!(b.duracao_p95_ms, 5400.0);
    assert_eq!(b.asserts_total, 48);
    assert!(perto(b.asserts_media, 3.0));
    assert_eq!((b.sem_assert, b.fracos), (3, 5));
    assert_eq!((b.lentos, b.muito_lentos), (7, 3));
    assert_eq!((b.redundantes, b.instaveis), (2, 2));
    assert!(perto(b.cobertura_ramos.unwrap(), 236.0 / 380.0));
    assert!(perto(b.nota_final, 6.94), "nota final {}", b.nota_final);
    assert_eq!(b.conceito, "C");
    assert_eq!(b.carimbo, "RECUPERAÇÃO");
    assert_eq!(b.economia_potencial_ms, 11105.0);
    assert_eq!(b.grupos_redundantes.len(), 1);
    assert_eq!(b.grupos_redundantes[0].testes.len(), 3);
    assert_eq!(b.grupos_redundantes[0].economia_ms, 1605.0);
}

#[test]
fn demo_disciplinas() {
    let b = boletim_demo();
    let notas: Vec<f64> = b.disciplinas.iter().map(|d| d.nota).collect();
    assert_eq!(b.disciplinas.len(), 5);
    assert!(perto(notas[0], 6.61), "assertividade {}", notas[0]);
    assert!(perto(notas[1], 5.67), "velocidade {}", notas[1]);
    assert!(perto(notas[2], 8.75), "unicidade {}", notas[2]);
    assert!(perto(notas[3], 6.21), "cobertura {}", notas[3]);
    assert!(perto(notas[4], 7.5), "estabilidade {}", notas[4]);
    assert_eq!(b.disciplinas[0].nome, "Assertividade");
    assert_eq!(b.disciplinas[4].nome, "Estabilidade");
}

#[test]
fn demo_testes_expostos() {
    let b = boletim_demo();
    let por_nome = |nome: &str| b.testes.iter().find(|t| t.teste.nome == nome).unwrap();
    let email = por_nome("envia_email_confirmacao");
    assert_eq!(email.nota, 0.0);
    for rotulo in ["sem-assert", "muito-lento", "instavel", "baixa-cobertura"] {
        assert!(email.rotulos.contains(&rotulo), "faltou {rotulo}");
    }
    assert_eq!(por_nome("teste1").nota, 2.5);
    assert!(por_nome("teste1").rotulos.contains(&"nome-generico"));
    assert_eq!(por_nome("soma_itens_do_carrinho").nota, 10.0);
    assert!(por_nome("frete_gratis_acima_de_200")
        .rotulos
        .contains(&"redundante"));
    assert!(!por_nome("calcula_frete_por_cep")
        .rotulos
        .contains(&"redundante"));
    assert_eq!(b.testes.iter().filter(|t| t.nota < 7.0).count(), 9);
}

#[test]
fn demo_relatorio_contem_valores() {
    let r = relatorio_texto(&boletim_demo(), "exemplo/suite.json");
    assert!(r.contains("Nota final: 6,9/10 (conceito C) — RECUPERAÇÃO"));
    assert!(r.contains("16 testes"));
    assert!(r.contains("cobertura de ramos: 62,1%"));
    assert!(r.contains("envia_email_confirmacao"));
    assert!(r.contains("Economia potencial total: 11.105 ms"));
}

#[test]
fn nota_do_teste_descontos() {
    assert_eq!(nota_do_teste(&teste("teste_bom_e_rapido", 50.0, 5), false).0, 10.0);
    assert_eq!(nota_do_teste(&teste("sem_assert_nenhum", 50.0, 0), false).0, 5.0);
    assert_eq!(nota_do_teste(&teste("um_assert_so", 50.0, 1), false).0, 7.5);
    assert_eq!(nota_do_teste(&teste("lento_demais_aqui", 3000.0, 5), false).0, 7.0);
    assert_eq!(nota_do_teste(&teste("copia_redundante", 50.0, 5), true).0, 8.0);
    let mut flaky = teste("instavel_conhecido", 50.0, 5);
    flaky.flaky = true;
    assert_eq!(nota_do_teste(&flaky, false).0, 7.0);
    let mut sem_ramos = teste("sem_cobertura_alguma", 50.0, 5);
    sem_ramos.ramos_cobertos = 1;
    sem_ramos.ramos_total = 10;
    assert_eq!(nota_do_teste(&sem_ramos, false).0, 8.5);
}

#[test]
fn conceito_e_carimbo() {
    assert_eq!(conceito(9.5), "A");
    assert_eq!(conceito(7.0), "B");
    assert_eq!(conceito(5.0), "C");
    assert_eq!(conceito(3.0), "D");
    assert_eq!(conceito(2.9), "E");
    assert_eq!(carimbo_de(7.0), "APROVADO");
    assert_eq!(carimbo_de(6.99), "RECUPERAÇÃO");
    assert_eq!(carimbo_de(5.0), "RECUPERAÇÃO");
    assert_eq!(carimbo_de(4.99), "REPROVADO");
}

#[test]
fn nome_generico_detecta() {
    assert!(nome_generico("teste1"));
    assert!(nome_generico("test2"));
    assert!(nome_generico("curto"));
    assert!(!nome_generico("soma_itens_do_carrinho"));
    assert!(!nome_generico("teste_de_integracao_do_login"));
}

#[test]
fn percentil95_posto_mais_proximo() {
    assert_eq!(percentil95(&[]), 0.0);
    assert_eq!(percentil95(&[10.0]), 10.0);
    let valores: Vec<f64> = (1..=20).map(|i| i as f64 * 10.0).collect();
    assert_eq!(percentil95(&valores), 190.0);
}

#[test]
fn suite_exemplar_aprovada() {
    let suite = Suite {
        nome: "exemplar".into(),
        data_referencia: "2026-12-16".into(),
        testes: (0..10)
            .map(|i| {
                let mut t = teste(&format!("comportamento_numero_{i}_ok"), 40.0, 6);
                t.ramos_cobertos = 10;
                t
            })
            .collect(),
    };
    let b = avaliar(&suite);
    assert_eq!(b.carimbo, "APROVADO");
    assert!(b.nota_final > 9.0, "nota {}", b.nota_final);
    assert_eq!(b.redundantes, 0);
    assert!(b.recomendacoes[0].contains("Nada a corrigir"));
}

#[test]
fn suite_vazia_reprovada() {
    let b = avaliar(&Suite {
        nome: "vazia".into(),
        data_referencia: "2026-12-16".into(),
        testes: vec![],
    });
    assert_eq!(b.nota_final, 0.0);
    assert_eq!(b.carimbo, "REPROVADO");
    assert!(b.recomendacoes[0].contains("Suíte vazia"));
}

#[test]
fn redundancia_por_assinatura_normalizada() {
    let mut a = teste("frete_para_o_sul", 100.0, 3);
    a.assinatura = "Frete: tabela CEP!".into();
    let mut b = teste("frete_para_o_norte", 200.0, 3);
    b.assinatura = "frete tabela cep".into();
    let boletim = avaliar(&Suite {
        nome: "x".into(),
        data_referencia: "2026-12-16".into(),
        testes: vec![a, b],
    });
    assert_eq!(boletim.redundantes, 1);
    assert_eq!(boletim.grupos_redundantes[0].economia_ms, 200.0);
}

#[test]
fn json_parser_e_suite() {
    let suite = suite_de_json(SUITE_DEMO_JSON).unwrap();
    assert_eq!(suite.testes.len(), 16);
    assert_eq!(suite.testes[5].nome, "envia_email_confirmacao");
    assert!(suite.testes[5].flaky);
    // escapes e unicode
    let v = analisar(r#"{"a": "olá \"mundo\"\nç", "b": [1, -2.5, true, null]}"#).unwrap();
    let obj = v.como_objeto().unwrap();
    assert_eq!(obj[0].1.como_texto(), Some("olá \"mundo\"\nç"));
    assert_eq!(obj[1].1.como_lista().unwrap().len(), 4);
    assert_eq!(analisar("{\"a\": }").is_err(), true);
    assert!(suite_de_json("{}").is_err());
    assert!(suite_de_json(r#"{"testes":[{"duracao_ms":1}]}"#).is_err());
    assert_eq!(
        campo_string(r#"{"json": "abc"}"#, "json").as_deref(),
        Some("abc")
    );
    assert!(matches!(analisar("null").unwrap(), Valor::Nulo));
}

#[test]
fn boletim_json_valido() {
    let texto = boletim_json(&boletim_demo());
    let v = analisar(&texto).expect("boletim_json deve ser JSON válido");
    let obj = v.como_objeto().unwrap();
    let campo = |k: &str| obj.iter().find(|(c, _)| c == k).map(|(_, v)| v);
    assert_eq!(campo("carimbo").unwrap().como_texto(), Some("RECUPERAÇÃO"));
    assert_eq!(campo("total_testes").unwrap().como_numero(), Some(16.0));
    assert_eq!(campo("disciplinas").unwrap().como_lista().unwrap().len(), 5);
    assert_eq!(campo("testes").unwrap().como_lista().unwrap().len(), 16);
}

#[test]
fn grafico_deterministico_e_com_carimbo() {
    let a = grafico_svg();
    let b = grafico_de(&boletim_demo());
    assert_eq!(a, b);
    assert!(a.contains("RECUPERAÇÃO"));
    assert!(a.contains("Assertividade"));
    assert!(a.contains("6,9"));
    assert!(a.starts_with("<svg"));
}

#[test]
fn rotas_do_servidor() {
    let (status, tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("application/json"));
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara751\",\"porta\":7510}");

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"carimbo\":\"RECUPERAÇÃO\""));

    let (status, _, corpo) = rotear("POST", "/api/analisar", SUITE_DEMO_JSON);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"suite\":\"loja-virtual\""));

    let embrulhado = format!(
        "{{\"json\":{}}}",
        ara751::json::texto_json(SUITE_DEMO_JSON)
    );
    let (status, _, _) = rotear("POST", "/api/analisar", &embrulhado);
    assert_eq!(status, 200);

    let (status, _, corpo) = rotear("POST", "/api/analisar", "{quebrado");
    assert_eq!(status, 400);
    assert!(corpo.contains("erro"));

    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Boletim da suíte"));
    assert!(corpo.contains("loja-virtual"));

    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
    assert!(pagina().contains("7510"));
}

#[test]
fn cli_demo_e_versao() {
    let bin = env!("CARGO_BIN_EXE_ara751");
    let demo = Command::new(bin).arg("demo").output().unwrap();
    assert!(demo.status.success());
    let saida = String::from_utf8(demo.stdout).unwrap();
    assert!(saida.contains("RECUPERAÇÃO"));
    assert!(saida.contains("Nota final: 6,9/10"));

    let versao = Command::new(bin).arg("--version").output().unwrap();
    assert!(versao.status.success());
    assert!(String::from_utf8(versao.stdout)
        .unwrap()
        .starts_with("ara751 "));

    let exemplo = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/suite.json");
    let analise = Command::new(bin)
        .args(["analisar", exemplo])
        .output()
        .unwrap();
    assert!(analise.status.success(), "demo está em recuperação, não reprovada");

    let json = Command::new(bin)
        .args(["analisar", exemplo, "--json"])
        .output()
        .unwrap();
    assert!(json.status.success());
    assert!(analisar(&String::from_utf8(json.stdout).unwrap()).is_ok());

    let desconhecido = Command::new(bin).arg("explodir").output().unwrap();
    assert!(!desconhecido.status.success());
}

#[test]
fn demo_bate_com_arquivo_de_exemplo() {
    // a suíte embutida é o próprio exemplo/suite.json
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/suite.json");
    let texto = std::fs::read_to_string(caminho).unwrap();
    assert_eq!(texto.trim(), SUITE_DEMO_JSON.trim());
    assert_eq!(suite_demo().testes.len(), 16);
}

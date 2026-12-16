//! Núcleo do ARA 751 · Qualidade de Testes.
//!
//! Recebe a descrição de uma suíte de testes (nome, duração, asserts,
//! ramos cobertos, flakiness e assinatura de comportamento) e lança as
//! notas do boletim: nota por teste, nota por disciplina (Assertividade,
//! Velocidade, Unicidade, Cobertura, Estabilidade), média final, carimbo
//! (APROVADO / RECUPERAÇÃO / REPROVADO) e recomendações acionáveis.
//! Tudo determinístico e offline — só a stdlib do Rust.

use std::collections::BTreeMap;

use crate::json::Valor;

/// Limiar (ms) acima do qual um teste é considerado lento.
pub const LIMIAR_LENTO_MS: f64 = 500.0;
/// Limiar (ms) acima do qual um teste é considerado muito lento.
pub const LIMIAR_MUITO_LENTO_MS: f64 = 2000.0;

#[derive(Debug, Clone)]
pub struct Teste {
    pub nome: String,
    pub arquivo: String,
    pub duracao_ms: f64,
    pub asserts: u32,
    pub ramos_cobertos: u32,
    pub ramos_total: u32,
    pub flaky: bool,
    /// Assinatura do comportamento exercitado; testes com a mesma
    /// assinatura são candidatos a redundância. Vazia = usa o nome.
    pub assinatura: String,
}

#[derive(Debug, Clone)]
pub struct Suite {
    pub nome: String,
    pub data_referencia: String,
    pub testes: Vec<Teste>,
}

/// Diagnóstico de um teste depois de lançado no boletim.
#[derive(Debug, Clone)]
pub struct TesteAvaliado {
    pub teste: Teste,
    pub nota: f64,
    pub conceito: &'static str,
    /// Rótulos: "fraco", "sem-assert", "lento", "muito-lento",
    /// "redundante", "instavel", "baixa-cobertura", "nome-generico".
    pub rotulos: Vec<&'static str>,
    pub cobertura_ramos: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Disciplina {
    pub nome: &'static str,
    pub nota: f64,
    pub conceito: &'static str,
    pub observacao: String,
}

#[derive(Debug, Clone)]
pub struct GrupoRedundante {
    pub assinatura: String,
    pub testes: Vec<String>,
    /// Soma das durações das cópias além da primeira (ms economizáveis).
    pub economia_ms: f64,
}

#[derive(Debug, Clone)]
pub struct Boletim {
    pub suite: String,
    pub data_referencia: String,
    pub total_testes: usize,
    pub duracao_total_ms: f64,
    pub duracao_media_ms: f64,
    pub duracao_p95_ms: f64,
    pub asserts_total: u32,
    pub asserts_media: f64,
    pub sem_assert: usize,
    pub fracos: usize,
    pub lentos: usize,
    pub muito_lentos: usize,
    pub redundantes: usize,
    pub instaveis: usize,
    pub cobertura_ramos: Option<f64>,
    pub disciplinas: Vec<Disciplina>,
    pub nota_final: f64,
    pub conceito: &'static str,
    /// "APROVADO", "RECUPERAÇÃO" ou "REPROVADO".
    pub carimbo: &'static str,
    pub testes: Vec<TesteAvaliado>,
    pub grupos_redundantes: Vec<GrupoRedundante>,
    pub recomendacoes: Vec<String>,
    /// ms que somem removendo cópias redundantes e cortando o excesso
    /// dos testes muito lentos até o limiar de lento.
    pub economia_potencial_ms: f64,
}

/// Formata com uma casa decimal e vírgula, como no boletim ("6,9").
pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

/// Formata ms sem casas quando inteiro ("5.400 ms" usa ponto de milhar).
pub fn fmt_ms(v: f64) -> String {
    let inteiro = v.round() as i64;
    let digitos = inteiro.abs().to_string();
    let mut out = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if inteiro < 0 {
        format!("-{out} ms")
    } else {
        format!("{out} ms")
    }
}

pub fn conceito(nota: f64) -> &'static str {
    if nota >= 9.0 {
        "A"
    } else if nota >= 7.0 {
        "B"
    } else if nota >= 5.0 {
        "C"
    } else if nota >= 3.0 {
        "D"
    } else {
        "E"
    }
}

pub fn carimbo_de(nota: f64) -> &'static str {
    if nota >= 7.0 {
        "APROVADO"
    } else if nota >= 5.0 {
        "RECUPERAÇÃO"
    } else {
        "REPROVADO"
    }
}

fn limitar(v: f64) -> f64 {
    v.clamp(0.0, 10.0)
}

/// Nome genérico: curto demais ou do tipo teste1/test2/teste_final2.
pub fn nome_generico(nome: &str) -> bool {
    let n = nome.trim().to_lowercase();
    if n.chars().count() < 8 {
        return true;
    }
    let base = n.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
    matches!(base, "teste" | "test" | "teste_final" | "test_final" | "novo_teste")
        && n.len() != base.len()
}

/// Assinatura normalizada para agrupar redundantes.
pub fn assinatura_normalizada(t: &Teste) -> String {
    let bruto = if t.assinatura.trim().is_empty() {
        &t.nome
    } else {
        &t.assinatura
    };
    bruto
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Nota individual de um teste (0–10), com os descontos documentados
/// no README. `redundante` = é cópia além da primeira do seu grupo.
pub fn nota_do_teste(t: &Teste, redundante: bool) -> (f64, Vec<&'static str>) {
    let mut nota = 10.0f64;
    let mut rotulos = Vec::new();
    match t.asserts {
        0 => {
            nota -= 5.0;
            rotulos.push("sem-assert");
            rotulos.push("fraco");
        }
        1 => {
            nota -= 2.5;
            rotulos.push("fraco");
        }
        2 => nota -= 1.0,
        _ => {}
    }
    if t.duracao_ms > LIMIAR_MUITO_LENTO_MS {
        nota -= 3.0;
        rotulos.push("muito-lento");
        rotulos.push("lento");
    } else if t.duracao_ms > LIMIAR_LENTO_MS {
        nota -= 1.5;
        rotulos.push("lento");
    } else if t.duracao_ms > 200.0 {
        nota -= 0.5;
    }
    if t.flaky {
        nota -= 3.0;
        rotulos.push("instavel");
    }
    if redundante {
        nota -= 2.0;
        rotulos.push("redundante");
    }
    if t.ramos_total > 0 {
        let cobertura = t.ramos_cobertos as f64 / t.ramos_total as f64;
        if cobertura < 0.40 {
            nota -= 1.5;
            rotulos.push("baixa-cobertura");
        } else if cobertura < 0.70 {
            nota -= 0.5;
        }
    }
    if nome_generico(&t.nome) {
        nota -= 1.0;
        rotulos.push("nome-generico");
    }
    (limitar(nota), rotulos)
}

/// Percentil 95 (método do posto mais próximo) das durações.
pub fn percentil95(valores: &[f64]) -> f64 {
    if valores.is_empty() {
        return 0.0;
    }
    let mut ordenados = valores.to_vec();
    ordenados.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let posto = (0.95 * ordenados.len() as f64).ceil() as usize;
    ordenados[posto.saturating_sub(1).min(ordenados.len() - 1)]
}

/// Lança o boletim completo da suíte.
pub fn avaliar(suite: &Suite) -> Boletim {
    let total = suite.testes.len();
    // grupos por assinatura, na ordem de primeira aparição
    let mut grupos: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut ordem: Vec<String> = Vec::new();
    for (i, t) in suite.testes.iter().enumerate() {
        let chave = assinatura_normalizada(t);
        if !grupos.contains_key(&chave) {
            ordem.push(chave.clone());
        }
        grupos.entry(chave).or_default().push(i);
    }
    let mut eh_copia = vec![false; total];
    let mut grupos_redundantes = Vec::new();
    for chave in &ordem {
        let indices = &grupos[chave];
        if indices.len() > 1 {
            for &i in &indices[1..] {
                eh_copia[i] = true;
            }
            grupos_redundantes.push(GrupoRedundante {
                assinatura: chave.clone(),
                testes: indices.iter().map(|&i| suite.testes[i].nome.clone()).collect(),
                economia_ms: indices[1..]
                    .iter()
                    .map(|&i| suite.testes[i].duracao_ms)
                    .sum(),
            });
        }
    }

    let testes: Vec<TesteAvaliado> = suite
        .testes
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (nota, rotulos) = nota_do_teste(t, eh_copia[i]);
            TesteAvaliado {
                cobertura_ramos: if t.ramos_total > 0 {
                    Some(t.ramos_cobertos as f64 / t.ramos_total as f64)
                } else {
                    None
                },
                conceito: conceito(nota),
                nota,
                rotulos,
                teste: t.clone(),
            }
        })
        .collect();

    let duracao_total: f64 = suite.testes.iter().map(|t| t.duracao_ms).sum();
    let duracoes: Vec<f64> = suite.testes.iter().map(|t| t.duracao_ms).collect();
    let p95 = percentil95(&duracoes);
    let asserts_total: u32 = suite.testes.iter().map(|t| t.asserts).sum();
    let sem_assert = suite.testes.iter().filter(|t| t.asserts == 0).count();
    let fracos = suite.testes.iter().filter(|t| t.asserts <= 1).count();
    let lentos = suite
        .testes
        .iter()
        .filter(|t| t.duracao_ms > LIMIAR_LENTO_MS)
        .count();
    let muito_lentos = suite
        .testes
        .iter()
        .filter(|t| t.duracao_ms > LIMIAR_MUITO_LENTO_MS)
        .count();
    let redundantes = eh_copia.iter().filter(|c| **c).count();
    let instaveis = suite.testes.iter().filter(|t| t.flaky).count();
    let ramos_cobertos: u32 = suite.testes.iter().map(|t| t.ramos_cobertos).sum();
    let ramos_total: u32 = suite.testes.iter().map(|t| t.ramos_total).sum();
    let cobertura_ramos = if ramos_total > 0 {
        Some(ramos_cobertos as f64 / ramos_total as f64)
    } else {
        None
    };

    let fracao = |n: usize| {
        if total == 0 {
            0.0
        } else {
            n as f64 / total as f64
        }
    };
    let asserts_media = if total == 0 {
        0.0
    } else {
        asserts_total as f64 / total as f64
    };
    let com_asserts_bons = suite.testes.iter().filter(|t| t.asserts >= 2).count();

    // --- notas por disciplina (fórmulas no README) ---
    let nota_assertividade = limitar(
        10.0 * (0.7 * fracao(com_asserts_bons) + 0.3 * (asserts_media / 5.0).min(1.0)),
    );
    let nota_velocidade = if total == 0 {
        0.0
    } else {
        limitar(10.0 - 2.5 * (p95.max(1.0) / 100.0).log10().max(0.0))
    };
    let nota_unicidade = limitar(10.0 * (1.0 - fracao(redundantes)));
    let nota_cobertura = cobertura_ramos.map(|c| limitar(10.0 * c)).unwrap_or(0.0);
    // flaky pesa o dobro: um teste instável contamina a confiança dos vizinhos
    let nota_estabilidade = limitar(10.0 * (1.0 - 2.0 * fracao(instaveis)));

    let disciplinas = vec![
        Disciplina {
            nome: "Assertividade",
            nota: nota_assertividade,
            conceito: conceito(nota_assertividade),
            observacao: format!(
                "{} de {} testes com 2+ asserts; média de {} por teste",
                com_asserts_bons,
                total,
                fmt1(asserts_media)
            ),
        },
        Disciplina {
            nome: "Velocidade",
            nota: nota_velocidade,
            conceito: conceito(nota_velocidade),
            observacao: format!(
                "p95 de {}; {} lento(s), {} muito lento(s)",
                fmt_ms(p95),
                lentos,
                muito_lentos
            ),
        },
        Disciplina {
            nome: "Unicidade",
            nota: nota_unicidade,
            conceito: conceito(nota_unicidade),
            observacao: format!(
                "{} cópia(s) redundante(s) em {} grupo(s)",
                redundantes,
                grupos_redundantes.len()
            ),
        },
        Disciplina {
            nome: "Cobertura",
            nota: nota_cobertura,
            conceito: conceito(nota_cobertura),
            observacao: match cobertura_ramos {
                Some(c) => format!(
                    "{}% dos ramos ({}/{})",
                    fmt1(c * 100.0),
                    ramos_cobertos,
                    ramos_total
                ),
                None => "sem dados de ramos na suíte".to_string(),
            },
        },
        Disciplina {
            nome: "Estabilidade",
            nota: nota_estabilidade,
            conceito: conceito(nota_estabilidade),
            observacao: format!("{} teste(s) instável(is) (flaky)", instaveis),
        },
    ];

    let nota_final = if total == 0 {
        0.0
    } else {
        disciplinas.iter().map(|d| d.nota).sum::<f64>() / disciplinas.len() as f64
    };

    let economia_copias: f64 = grupos_redundantes.iter().map(|g| g.economia_ms).sum();
    let economia_lentos: f64 = suite
        .testes
        .iter()
        .filter(|t| t.duracao_ms > LIMIAR_MUITO_LENTO_MS)
        .map(|t| t.duracao_ms - LIMIAR_LENTO_MS)
        .sum();
    let economia_potencial_ms = economia_copias + economia_lentos;

    let recomendacoes = recomendar(
        suite,
        &testes,
        &grupos_redundantes,
        economia_potencial_ms,
        duracao_total,
    );

    Boletim {
        suite: suite.nome.clone(),
        data_referencia: suite.data_referencia.clone(),
        total_testes: total,
        duracao_total_ms: duracao_total,
        duracao_media_ms: if total == 0 {
            0.0
        } else {
            duracao_total / total as f64
        },
        duracao_p95_ms: p95,
        asserts_total,
        asserts_media,
        sem_assert,
        fracos,
        lentos,
        muito_lentos,
        redundantes,
        instaveis,
        cobertura_ramos,
        disciplinas,
        nota_final,
        conceito: conceito(nota_final),
        carimbo: carimbo_de(nota_final),
        testes,
        grupos_redundantes,
        recomendacoes,
        economia_potencial_ms,
    }
}

fn recomendar(
    suite: &Suite,
    avaliados: &[TesteAvaliado],
    grupos: &[GrupoRedundante],
    economia_ms: f64,
    duracao_total: f64,
) -> Vec<String> {
    let mut recs = Vec::new();
    if suite.testes.is_empty() {
        recs.push("Suíte vazia: escreva o primeiro teste antes de pedir o boletim.".into());
        return recs;
    }
    let sem_assert: Vec<&str> = suite
        .testes
        .iter()
        .filter(|t| t.asserts == 0)
        .map(|t| t.nome.as_str())
        .collect();
    if !sem_assert.is_empty() {
        recs.push(format!(
            "Fortalecer {} teste(s) sem nenhum assert ({}): hoje eles só provam que o código não explode — adicione asserts sobre o resultado esperado.",
            sem_assert.len(),
            sem_assert.join(", ")
        ));
    }
    let um_assert: Vec<&str> = suite
        .testes
        .iter()
        .filter(|t| t.asserts == 1)
        .map(|t| t.nome.as_str())
        .collect();
    if !um_assert.is_empty() {
        recs.push(format!(
            "Reforçar {} teste(s) com um único assert ({}): cubra também o caminho de erro e o caso de borda.",
            um_assert.len(),
            um_assert.join(", ")
        ));
    }
    for g in grupos {
        recs.push(format!(
            "Fundir os {} testes da assinatura \"{}\" ({}) em um só parametrizado: economiza {} por execução.",
            g.testes.len(),
            g.assinatura,
            g.testes.join(", "),
            fmt_ms(g.economia_ms)
        ));
    }
    let mut lentos: Vec<&Teste> = suite
        .testes
        .iter()
        .filter(|t| t.duracao_ms > LIMIAR_MUITO_LENTO_MS)
        .collect();
    lentos.sort_by(|a, b| b.duracao_ms.partial_cmp(&a.duracao_ms).unwrap());
    if !lentos.is_empty() {
        let lista: Vec<String> = lentos
            .iter()
            .map(|t| format!("{} ({})", t.nome, fmt_ms(t.duracao_ms)))
            .collect();
        recs.push(format!(
            "Acelerar {} teste(s) muito lento(s) ({}): troque rede/banco reais por dublês, paralelize ou mova para a suíte noturna.",
            lentos.len(),
            lista.join(", ")
        ));
    }
    let flaky: Vec<&str> = suite
        .testes
        .iter()
        .filter(|t| t.flaky)
        .map(|t| t.nome.as_str())
        .collect();
    if !flaky.is_empty() {
        recs.push(format!(
            "Colocar {} teste(s) instável(is) em quarentena até corrigir a causa ({}): flaky ensina a equipe a ignorar o CI.",
            flaky.len(),
            flaky.join(", ")
        ));
    }
    let mut baixa_cobertura: Vec<&TesteAvaliado> = avaliados
        .iter()
        .filter(|a| a.rotulos.contains(&"baixa-cobertura"))
        .collect();
    baixa_cobertura.sort_by(|a, b| {
        a.cobertura_ramos
            .unwrap_or(0.0)
            .partial_cmp(&b.cobertura_ramos.unwrap_or(0.0))
            .unwrap()
    });
    if !baixa_cobertura.is_empty() {
        let lista: Vec<String> = baixa_cobertura
            .iter()
            .map(|a| {
                format!(
                    "{} ({}%)",
                    a.teste.nome,
                    fmt1(a.cobertura_ramos.unwrap_or(0.0) * 100.0)
                )
            })
            .collect();
        recs.push(format!(
            "Cobrir os ramos esquecidos de {} teste(s) abaixo de 40% ({}): provavelmente faltam os caminhos de erro.",
            baixa_cobertura.len(),
            lista.join(", ")
        ));
    }
    let genericos: Vec<&str> = suite
        .testes
        .iter()
        .filter(|t| nome_generico(&t.nome))
        .map(|t| t.nome.as_str())
        .collect();
    if !genericos.is_empty() {
        recs.push(format!(
            "Renomear {} teste(s) com nome genérico ({}): o nome deve dizer o comportamento e o resultado esperado.",
            genericos.len(),
            genericos.join(", ")
        ));
    }
    if economia_ms > 0.0 && duracao_total > 0.0 {
        recs.push(format!(
            "Economia potencial total: {} por execução ({}% da suíte), somando cópias redundantes e o excesso dos muito lentos.",
            fmt_ms(economia_ms),
            fmt1(economia_ms / duracao_total * 100.0)
        ));
    }
    if recs.is_empty() {
        recs.push("Nada a corrigir: suíte enxuta, rápida e assertiva. Continue assim.".into());
    }
    recs
}

/// Lê a suíte a partir do JSON (objeto com "testes": [...]).
pub fn suite_de_json(texto: &str) -> Result<Suite, String> {
    let raiz = crate::json::analisar(texto)?;
    suite_de_valor(&raiz)
}

pub fn suite_de_valor(raiz: &Valor) -> Result<Suite, String> {
    let obj = raiz
        .como_objeto()
        .ok_or_else(|| "o JSON da suíte deve ser um objeto".to_string())?;
    let buscar = |chave: &str| obj.iter().find(|(k, _)| k == chave).map(|(_, v)| v);
    let nome = buscar("suite")
        .and_then(|v| v.como_texto())
        .unwrap_or("suíte sem nome")
        .to_string();
    let data_referencia = buscar("data_referencia")
        .and_then(|v| v.como_texto())
        .unwrap_or("sem data")
        .to_string();
    let lista = buscar("testes")
        .and_then(|v| v.como_lista())
        .ok_or_else(|| "campo \"testes\" ausente ou não é uma lista".to_string())?;
    let mut testes = Vec::new();
    for (i, item) in lista.iter().enumerate() {
        let t = item
            .como_objeto()
            .ok_or_else(|| format!("testes[{i}] não é um objeto"))?;
        let campo = |chave: &str| t.iter().find(|(k, _)| k == chave).map(|(_, v)| v);
        let nome_teste = campo("nome")
            .and_then(|v| v.como_texto())
            .ok_or_else(|| format!("testes[{i}] sem campo \"nome\""))?
            .to_string();
        let numero = |chave: &str| campo(chave).and_then(|v| v.como_numero()).unwrap_or(0.0);
        testes.push(Teste {
            nome: nome_teste,
            arquivo: campo("arquivo")
                .and_then(|v| v.como_texto())
                .unwrap_or("")
                .to_string(),
            duracao_ms: numero("duracao_ms").max(0.0),
            asserts: numero("asserts").max(0.0) as u32,
            ramos_cobertos: numero("ramos_cobertos").max(0.0) as u32,
            ramos_total: numero("ramos_total").max(0.0) as u32,
            flaky: campo("flaky").and_then(|v| v.como_bool()).unwrap_or(false),
            assinatura: campo("assinatura")
                .and_then(|v| v.como_texto())
                .unwrap_or("")
                .to_string(),
        });
    }
    Ok(Suite {
        nome,
        data_referencia,
        testes,
    })
}

/// Boletim em texto, como o impresso pela secretaria da escola.
pub fn relatorio_texto(b: &Boletim, origem: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!("Boletim da suíte \"{}\" ({})\n", b.suite, origem));
    s.push_str(&format!(
        "Data de referência: {} · {} testes · duração total {} (média {}, p95 {})\n",
        b.data_referencia,
        b.total_testes,
        fmt_ms(b.duracao_total_ms),
        fmt_ms(b.duracao_media_ms),
        fmt_ms(b.duracao_p95_ms)
    ));
    s.push_str(&format!(
        "Asserts: {} no total (média {} por teste) · {} sem assert · {} fracos (0–1 assert)\n",
        b.asserts_total,
        fmt1(b.asserts_media),
        b.sem_assert,
        b.fracos
    ));
    s.push_str(&format!(
        "Lentos: {} ({} muito lentos) · redundantes: {} · instáveis: {} · cobertura de ramos: {}\n",
        b.lentos,
        b.muito_lentos,
        b.redundantes,
        b.instaveis,
        b.cobertura_ramos
            .map(|c| format!("{}%", fmt1(c * 100.0)))
            .unwrap_or_else(|| "sem dados".into())
    ));
    s.push_str("\nDisciplinas:\n");
    for d in &b.disciplinas {
        s.push_str(&format!(
            "  {:<15} {} ({}) — {}\n",
            d.nome,
            fmt1(d.nota),
            d.conceito,
            d.observacao
        ));
    }
    s.push_str(&format!(
        "\nNota final: {}/10 (conceito {}) — {}\n",
        fmt1(b.nota_final),
        b.conceito,
        b.carimbo
    ));
    s.push_str("\nTestes expostos (nota abaixo de 7, do pior para o melhor):\n");
    let mut expostos: Vec<&TesteAvaliado> =
        b.testes.iter().filter(|t| t.nota < 7.0).collect();
    expostos.sort_by(|a, c| a.nota.partial_cmp(&c.nota).unwrap());
    if expostos.is_empty() {
        s.push_str("  nenhum — turma exemplar.\n");
    }
    for t in expostos {
        s.push_str(&format!(
            "  {} ({}) {:<42} {} · {} assert(s) · {}\n",
            fmt1(t.nota),
            t.conceito,
            t.teste.nome,
            fmt_ms(t.teste.duracao_ms),
            t.teste.asserts,
            t.rotulos.join(", ")
        ));
    }
    s.push_str("\nRecomendações da professora:\n");
    for (i, r) in b.recomendacoes.iter().enumerate() {
        s.push_str(&format!("  {}. {}\n", i + 1, r));
    }
    s
}

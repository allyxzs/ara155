//! Núcleo do ARA 155 — Espanhol Essencial.
//! Primeiras frases + 20 falsos amigos clássicos para brasileiros.
//! Quiz e demo determinísticos, 100% offline, só biblioteca padrão.

use crate::json::aspas;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 1550;
pub const DATA_REFERENCIA: &str = "2026-12-16";

pub struct Frase { pub id: u32, pub espanhol: &'static str, pub portugues: &'static str,
                   pub pronuncia: &'static str, pub categoria: &'static str }
pub struct FalsoAmigo { pub id: u32, pub espanhol: &'static str, pub parece: &'static str,
                        pub significa: &'static str, pub exemplo: &'static str,
                        pub traducao: &'static str, pub tema: &'static str, pub perigo: u32 }

pub const FRASES: &[Frase] = &[
    Frase{id:1,espanhol:"¡Buenos días!",portugues:"Bom dia!",pronuncia:"buênos días",categoria:"cumprimentos"},
    Frase{id:2,espanhol:"Muchas gracias.",portugues:"Muito obrigado(a).",pronuncia:"mútchas grácias",categoria:"cumprimentos"},
    Frase{id:3,espanhol:"Por favor.",portugues:"Por favor.",pronuncia:"por favôr",categoria:"cumprimentos"},
    Frase{id:4,espanhol:"Con permiso.",portugues:"Com licença.",pronuncia:"con permísso",categoria:"cumprimentos"},
    Frase{id:5,espanhol:"¿Dónde está el baño?",portugues:"Onde fica o banheiro?",pronuncia:"dônde está el bãnho",categoria:"rua"},
    Frase{id:6,espanhol:"¿Cuánto cuesta?",portugues:"Quanto custa?",pronuncia:"cuánto cuésta",categoria:"rua"},
    Frase{id:7,espanhol:"La cuenta, por favor.",portugues:"A conta, por favor.",pronuncia:"la cuênta, por favôr",categoria:"restaurante"},
    Frase{id:8,espanhol:"Tengo una reserva.",portugues:"Tenho uma reserva.",pronuncia:"têngo una ressêrva",categoria:"hotel"},
    Frase{id:9,espanhol:"Necesito ayuda.",portugues:"Preciso de ajuda.",pronuncia:"necessíto aiúda",categoria:"emergência"},
    Frase{id:10,espanhol:"No entiendo.",portugues:"Não entendo.",pronuncia:"no entiêndo",categoria:"conversa"},
    Frase{id:11,espanhol:"¿Habla portugués?",portugues:"Você fala português?",pronuncia:"ábla portugués",categoria:"conversa"},
    Frase{id:12,espanhol:"¡Hasta luego!",portugues:"Até mais!",pronuncia:"ásta luêgo",categoria:"cumprimentos"},
];

pub const FALSOS: &[FalsoAmigo] = &[
    FalsoAmigo{id:1,espanhol:"embarazada",parece:"embaraçada / envergonhada",significa:"grávida",exemplo:"Mi hermana está embarazada.",traducao:"Minha irmã está grávida.",tema:"pessoas",perigo:3},
    FalsoAmigo{id:2,espanhol:"oficina",parece:"oficina mecânica",significa:"escritório",exemplo:"Trabajo en una oficina.",traducao:"Trabalho num escritório.",tema:"trabalho",perigo:2},
    FalsoAmigo{id:3,espanhol:"vaso",parece:"vaso (de planta/privada)",significa:"copo",exemplo:"Un vaso de agua, por favor.",traducao:"Um copo de água, por favor.",tema:"casa",perigo:3},
    FalsoAmigo{id:4,espanhol:"carpeta",parece:"carpete / tapete",significa:"pasta (de documentos)",exemplo:"La carpeta está en la mesa.",traducao:"A pasta está na mesa.",tema:"trabalho",perigo:2},
    FalsoAmigo{id:5,espanhol:"largo",parece:"largo (largura)",significa:"comprido / longo",exemplo:"Es un camino largo.",traducao:"É um caminho longo.",tema:"descrição",perigo:2},
    FalsoAmigo{id:6,espanhol:"rato",parece:"rato (animal)",significa:"momento / instante",exemplo:"Espera un rato.",traducao:"Espera um momento.",tema:"tempo",perigo:3},
    FalsoAmigo{id:7,espanhol:"exquisito",parece:"esquisito / estranho",significa:"delicioso / refinado",exemplo:"La comida está exquisita.",traducao:"A comida está deliciosa.",tema:"comida",perigo:3},
    FalsoAmigo{id:8,espanhol:"polvo",parece:"polvo (animal)",significa:"pó / poeira",exemplo:"Hay polvo en el mueble.",traducao:"Há poeira no móvel.",tema:"casa",perigo:2},
    FalsoAmigo{id:9,espanhol:"apellido",parece:"apelido",significa:"sobrenome",exemplo:"¿Cuál es tu apellido?",traducao:"Qual é o seu sobrenome?",tema:"pessoas",perigo:2},
    FalsoAmigo{id:10,espanhol:"borracha",parece:"borracha (de apagar)",significa:"bêbada",exemplo:"Está borracha, no puede manejar.",traducao:"Ela está bêbada, não pode dirigir.",tema:"pessoas",perigo:3},
    FalsoAmigo{id:11,espanhol:"cachorro",parece:"cachorro (cão adulto)",significa:"filhote de animal",exemplo:"El cachorro tiene dos meses.",traducao:"O filhote tem dois meses.",tema:"animais",perigo:2},
    FalsoAmigo{id:12,espanhol:"escoba",parece:"escova",significa:"vassoura",exemplo:"Barre con la escoba.",traducao:"Varre com a vassoura.",tema:"casa",perigo:1},
    FalsoAmigo{id:13,espanhol:"fecha",parece:"fecha (do verbo fechar)",significa:"data",exemplo:"¿Qué fecha es hoy?",traducao:"Que dia é hoje?",tema:"tempo",perigo:2},
    FalsoAmigo{id:14,espanhol:"jamón",parece:"jamão (não existe)",significa:"presunto",exemplo:"Quiero jamón y queso.",traducao:"Quero presunto e queijo.",tema:"comida",perigo:1},
    FalsoAmigo{id:15,espanhol:"pastel",parece:"pastel (frito)",significa:"bolo",exemplo:"Pastel de cumpleaños.",traducao:"Bolo de aniversário.",tema:"comida",perigo:2},
    FalsoAmigo{id:16,espanhol:"pelo",parece:"pelo (de animal)",significa:"cabelo",exemplo:"Tiene el pelo largo.",traducao:"Ela tem o cabelo comprido.",tema:"corpo",perigo:1},
    FalsoAmigo{id:17,espanhol:"sótano",parece:"sótão",significa:"porão",exemplo:"El vino está en el sótano.",traducao:"O vinho está no porão.",tema:"casa",perigo:2},
    FalsoAmigo{id:18,espanhol:"taller",parece:"talher",significa:"oficina (mecânica/artesanal)",exemplo:"El coche está en el taller.",traducao:"O carro está na oficina.",tema:"trabalho",perigo:2},
    FalsoAmigo{id:19,espanhol:"taza",parece:"taça",significa:"xícara",exemplo:"Una taza de café.",traducao:"Uma xícara de café.",tema:"comida",perigo:1},
    FalsoAmigo{id:20,espanhol:"tienda",parece:"tenda",significa:"loja",exemplo:"La tienda cierra a las ocho.",traducao:"A loja fecha às oito.",tema:"rua",perigo:1},
];
pub const TEMAS: &[&str] = &["casa","comida","trabalho","pessoas","tempo","corpo","animais","descrição","rua"];

pub fn dobrar(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'á'|'à'|'â'|'ã' => 'a', 'é'|'ê' => 'e', 'í' => 'i', 'ó'|'ô'|'õ' => 'o',
        'ú'|'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c,
    }).collect()
}
pub fn buscar_falso(termo: &str) -> Vec<&'static FalsoAmigo> {
    let t = dobrar(termo);
    FALSOS.iter().filter(|f| t.is_empty()
        || dobrar(&format!("{} {} {} {}", f.espanhol, f.parece, f.significa, f.tema)).contains(&t)).collect()
}
pub fn falso(id: u32) -> Option<&'static FalsoAmigo> { FALSOS.iter().find(|f| f.id == id) }

pub struct Pergunta { pub id: u32, pub espanhol: &'static str, pub opcoes: Vec<String> }
/// Quiz determinístico: seleção espaçada; o "parece" entra sempre como armadilha.
pub fn montar_quiz(quantidade: usize) -> Result<Vec<Pergunta>, String> {
    if quantidade == 0 || quantidade > FALSOS.len() {
        return Err(format!("quantidade deve ser 1..{}", FALSOS.len()));
    }
    let passo = (FALSOS.len() / quantidade).max(1);
    let mut escolhidos: Vec<&FalsoAmigo> = Vec::new();
    let mut idx = 0usize;
    while escolhidos.len() < quantidade {
        let f = &FALSOS[idx % FALSOS.len()];
        if !escolhidos.iter().any(|x| x.id == f.id) { escolhidos.push(f); }
        idx += passo;
    }
    Ok(escolhidos.iter().map(|f| {
        let outros: Vec<&str> = FALSOS.iter().filter(|x| x.id != f.id).map(|x| x.significa).collect();
        let mut opcoes = vec![f.parece.to_string(),
            outros[(f.id as usize * 3) % outros.len()].to_string(),
            outros[(f.id as usize * 3 + 7) % outros.len()].to_string()];
        opcoes.insert((f.id as usize) % 4, f.significa.to_string());
        Pergunta { id: f.id, espanhol: f.espanhol, opcoes }
    }).collect())
}

pub struct Detalhe { pub id: u32, pub espanhol: String, pub dada: String,
                     pub correta: String, pub acertou: bool, pub exemplo: String }
pub struct Resultado { pub acertos: usize, pub total: usize, pub percentual: usize,
                       pub nivel: &'static str, pub detalhes: Vec<Detalhe> }
pub fn corrigir(respostas: &[(u32, String)], quantidade: usize) -> Result<Resultado, String> {
    if respostas.is_empty() { return Err("envie ao menos uma resposta".into()); }
    let quiz = montar_quiz(quantidade)?;
    let mut detalhes = Vec::new(); let mut acertos = 0usize;
    for (id, valor) in respostas {
        let p = quiz.iter().find(|p| p.id == *id)
            .ok_or_else(|| format!("id {id} não está neste quiz"))?;
        let f = falso(*id).unwrap();
        let dada = if let Some(idx) = valor.strip_prefix('#') {
            let i: usize = idx.parse().map_err(|_| "índice inválido".to_string())?;
            p.opcoes.get(i).cloned().ok_or_else(|| format!("índice fora das opções no id {id}"))?
        } else { valor.clone() };
        let acertou = dobrar(dada.trim()) == dobrar(f.significa);
        if acertou { acertos += 1; }
        detalhes.push(Detalhe { id: *id, espanhol: f.espanhol.into(), dada,
            correta: f.significa.into(), acertou,
            exemplo: format!("{} — {}", f.exemplo, f.traducao) });
    }
    let total = detalhes.len();
    let percentual = (100 * acertos + total / 2) / total;
    let nivel = if percentual >= 85 { "não cai mais nas armadilhas" }
        else if percentual >= 60 { "quase lá" }
        else if percentual >= 35 { "continue praticando" }
        else { "cuidado: os falsos amigos vencem" };
    Ok(Resultado { acertos, total, percentual, nivel, detalhes })
}

pub fn frase_json(f: &Frase) -> String {
    format!("{{\"id\":{},\"espanhol\":{},\"portugues\":{},\"pronuncia\":{},\"categoria\":{}}}",
        f.id, aspas(f.espanhol), aspas(f.portugues), aspas(f.pronuncia), aspas(f.categoria))
}
pub fn falso_json(f: &FalsoAmigo) -> String {
    format!("{{\"id\":{},\"espanhol\":{},\"parece\":{},\"significa\":{},\"exemplo\":{},\"traducao\":{},\"tema\":{},\"perigo\":{}}}",
        f.id, aspas(f.espanhol), aspas(f.parece), aspas(f.significa), aspas(f.exemplo),
        aspas(f.traducao), aspas(f.tema), f.perigo)
}
pub fn quiz_json(quantidade: usize) -> Result<String, String> {
    let qs = montar_quiz(quantidade)?;
    let itens: Vec<String> = qs.iter().map(|p| format!(
        "{{\"id\":{},\"espanhol\":{},\"opcoes\":[{}]}}", p.id, aspas(p.espanhol),
        p.opcoes.iter().map(|o| aspas(o)).collect::<Vec<_>>().join(","))).collect();
    Ok(format!("[{}]", itens.join(",")))
}
pub fn resultado_json(r: &Resultado) -> String {
    let detalhes: Vec<String> = r.detalhes.iter().map(|d| format!(
        "{{\"id\":{},\"espanhol\":{},\"sua_resposta\":{},\"correta\":{},\"acertou\":{},\"exemplo\":{}}}",
        d.id, aspas(&d.espanhol), aspas(&d.dada), aspas(&d.correta), d.acertou, aspas(&d.exemplo))).collect();
    let revisar: Vec<String> = r.detalhes.iter().filter(|d| !d.acertou).map(|d| d.id.to_string()).collect();
    format!("{{\"acertos\":{},\"total\":{},\"percentual\":{},\"nivel\":{},\"revisar\":[{}],\"detalhes\":[{}]}}",
        r.acertos, r.total, r.percentual, aspas(r.nivel), revisar.join(","), detalhes.join(","))
}
pub fn demo_json() -> String {
    let quiz = montar_quiz(8).unwrap();
    let mut respostas: Vec<(u32, String)> = quiz.iter()
        .map(|p| (p.id, falso(p.id).unwrap().significa.to_string())).collect();
    let ultimo = respostas.len() - 1;
    respostas[ultimo].1 = falso(respostas[ultimo].0).unwrap().parece.to_string(); // cai na armadilha
    let resultado = corrigir(&respostas, 8).unwrap();
    let frases: Vec<String> = FRASES.iter().map(frase_json).collect();
    let falsos: Vec<String> = FALSOS.iter().map(falso_json).collect();
    format!("{{\"agente\":\"ara155\",\"nome\":\"Espanhol Essencial\",\"data_referencia\":\"{DATA_REFERENCIA}\",\
\"total_frases\":{},\"total_falsos_amigos\":{},\"frases\":[{}],\"falsos_amigos\":[{}],\"quiz\":{},\
\"resultado_exemplo\":{},\"nota\":\"Demonstração offline com dados fixos.\"}}",
        FRASES.len(), FALSOS.len(), frases.join(","), falsos.join(","),
        quiz_json(8).unwrap(), resultado_json(&resultado))
}

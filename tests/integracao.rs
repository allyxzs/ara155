use ara155::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn dados_completos() {
    assert_eq!(nucleo::FRASES.len(), 12);
    assert_eq!(nucleo::FALSOS.len(), 20);
    for f in nucleo::FALSOS {
        assert!(!f.parece.is_empty() && !f.significa.is_empty() && !f.exemplo.is_empty());
        assert_ne!(nucleo::dobrar(f.parece), nucleo::dobrar(f.significa));
        assert!((1..=3).contains(&f.perigo));
    }
}
#[test]
fn classicos_conferidos() {
    assert_eq!(nucleo::falso(1).unwrap().significa, "grávida");
    assert_eq!(nucleo::falso(3).unwrap().significa, "copo");
    assert_eq!(nucleo::falso(6).unwrap().significa, "momento / instante");
    assert_eq!(nucleo::falso(18).unwrap().significa, "oficina (mecânica/artesanal)");
}
#[test]
fn busca_sem_acento() {
    assert!(nucleo::buscar_falso("gravida").iter().any(|f| f.id == 1));
    assert!(nucleo::buscar_falso("JAMON").iter().any(|f| f.id == 14));
    assert_eq!(nucleo::buscar_falso("").len(), 20);
}
#[test]
fn quiz_deterministico_com_armadilha() {
    let q1 = nucleo::montar_quiz(8).unwrap();
    let q2 = nucleo::montar_quiz(8).unwrap();
    assert_eq!(q1.iter().map(|p| p.id).collect::<Vec<_>>(), vec![1, 3, 5, 7, 9, 11, 13, 15]);
    for (a, b) in q1.iter().zip(&q2) { assert_eq!(a.opcoes, b.opcoes); }
    for p in &q1 {
        let f = nucleo::falso(p.id).unwrap();
        assert!(p.opcoes.iter().any(|o| o == f.significa), "falta a correta");
        assert!(p.opcoes.iter().any(|o| o == f.parece), "falta a armadilha");
        assert_eq!(p.opcoes.len(), 4);
    }
}
#[test]
fn corrigir_texto_indice_e_armadilha() {
    let quiz = nucleo::montar_quiz(8).unwrap();
    let certas: Vec<(u32, String)> = quiz.iter()
        .map(|p| (p.id, nucleo::falso(p.id).unwrap().significa.to_string())).collect();
    let r = nucleo::corrigir(&certas, 8).unwrap();
    assert_eq!((r.acertos, r.percentual), (8, 100));
    let caiu = nucleo::corrigir(&[(1, "embaraçada / envergonhada".into())], 8).unwrap();
    assert_eq!(caiu.acertos, 0);
    let idx = quiz[0].opcoes.iter().position(|o| o == "grávida").unwrap();
    let por_indice = nucleo::corrigir(&[(1, format!("#{idx}"))], 8).unwrap();
    assert_eq!(por_indice.acertos, 1);
}
#[test]
fn corrigir_erros() {
    assert!(nucleo::corrigir(&[], 8).is_err());
    assert!(nucleo::corrigir(&[(999, "x".into())], 8).is_err());
    assert!(nucleo::corrigir(&[(1, "#9".into())], 8).is_err());
    assert!(nucleo::montar_quiz(0).is_err());
}
#[test]
fn extrair_respostas_json() {
    let pares = json::extrair_respostas(
        "{\"respostas\":{\"1\":\"grávida\",\"3\":2}}").unwrap();
    assert_eq!(pares, vec![(1, "grávida".to_string()), (3, "#2".to_string())]);
    assert!(json::extrair_respostas("{}").is_err());
    assert!(json::extrair_respostas("não é json").is_err());
}
#[test]
fn demo_deterministica() {
    let d = nucleo::demo_json();
    assert_eq!(d, nucleo::demo_json());
    assert!(d.contains("\"total_falsos_amigos\":20"), "{d}");
    assert!(d.contains("\"acertos\":7"), "{d}");
}
#[test]
fn grafico_deterministico() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("Espanhol Essencial") && g.contains("#fb923c"));
}
#[test]
fn exemplo_do_repo() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/quiz-exemplo.json");
    let texto = std::fs::read_to_string(caminho).unwrap();
    let r = nucleo::corrigir(&json::extrair_respostas(&texto).unwrap(), 8).unwrap();
    assert_eq!((r.acertos, r.total), (7, 8));
    assert_eq!(r.detalhes.iter().filter(|d| !d.acertou).map(|d| d.id).collect::<Vec<_>>(), vec![11]);
}
fn pedido(porta: u16, req: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}
#[test]
fn servidor_health_demo_pagina_e_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || web::servir_listener(listener));
    let health = pedido(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"ok\":true") && health.contains("\"agente\":\"ara155\"")
        && health.contains("\"porta\":1550"), "{health}");
    let demo = pedido(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("embarazada"), "{demo}");
    let pagina = pedido(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Espanhol") && pagina.contains("parece, mas não é"));
    let corpo = "{\"respostas\":{\"1\":\"grávida\"}}";
    let post = pedido(porta, &format!(
        "POST /api/quiz HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{corpo}", corpo.len()));
    assert!(post.contains("\"acertos\":1"), "{post}");
    let nao = pedido(porta, "GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(nao.contains("404"), "{nao}");
}

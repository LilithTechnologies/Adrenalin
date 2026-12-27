use super::LENGTH_EDGES;
use crate::lexer::{MAX_LEXEME, N_CLASSES, N_RECENCY};

pub fn tiny(x: f32) -> Vec<u8> {
    let (mut head, mut body) = (serde_json::Map::new(), Vec::<u8>::new());
    let mut add = |k: &str, shape: &[usize]| {
        let (a, n) = (body.len(), shape.iter().product::<usize>());
        body.extend((0..n).flat_map(|_| x.to_le_bytes()));
        head.insert(k.into(), serde_json::json!({ "dtype": "F32", "shape": shape, "data_offsets": [a, a + 4 * n] }));
    };
    let b = |add: &mut dyn FnMut(&str, &[usize]), k: &str, i: usize, o: usize| {
        add(&format!("{k}.weight"), &[o, i]);
        add(&format!("{k}.bias"), &[o]);
    };
    add("byte.weight", &[257, 1]);
    b(&mut add, "lex1", MAX_LEXEME, 2);
    b(&mut add, "lex2", 2, 2);
    add("cls.weight", &[N_CLASSES, 2]);
    add("rec.weight", &[N_RECENCY as usize, 2]);
    add("pool_norm.weight", &[2]);
    b(&mut add, "pool_gate", 2, 2);
    b(&mut add, "pool_out", 4, 2);
    add("length.weight", &[LENGTH_EDGES.len() + 1, 2]);
    add("head_norm.weight", &[2]);
    b(&mut add, "evidence", 2, 3);
    b(&mut add, "hazard", 2, 1);
    add("log_prior", &[3]);
    head.insert("__metadata__".into(), serde_json::json!({
        "config": r#"{"model":{"lex_layers":0,"line_layers":0,"share":"none"},"states":["human","unknown-ai","a/x"]}"#,
        "calibration": r#"{"temperature":1.0,"ai_bias":0.0,"ai_above":0.9,"human_below":0.1}"#,
    }));
    let head = serde_json::to_vec(&head).unwrap();
    [&(head.len() as u64).to_le_bytes()[..], &head, &body].concat()
}

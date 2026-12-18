//! Frozen embeddings and a compact linear head trained by engines.py.
use super::Model;

impl Model {
    pub fn engine_order(&self, text: &str) -> [&'static str; 4] {
        let data = include_bytes!("../../../../experiments/lingua/engines.bin");
        let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let terms = std::str::from_utf8(&data[4..4 + n]).unwrap();
        let matrix = &data[4 + n..];
        let mut x = vec![0f32; 65 + terms.split_whitespace().count()];
        x[64] = 1.;
        if self.weights[0].full.is_empty() {
            return ["default", "disciplina", "logos", "dialogos"];
        }
        for word in text
            .to_ascii_lowercase()
            .replace('’', "'")
            .split(|c: char| !c.is_ascii_lowercase() && c != '\'')
            .filter(|s| !s.is_empty())
            .take(32)
        {
            let offset = self.vocab.iter().position(|w| w == word).unwrap_or(1) * 64;
            for (v, e) in x.iter_mut().zip(&self.weights[0].full[offset..offset + 64]) {
                *v += 0.2 * e;
            }
            if let Some(i) = terms.split_whitespace().position(|t| t == word) {
                x[65 + i] += 1.;
            }
        }
        let mut scores = [0f32; 4];
        for (feature, row) in x.iter().zip(matrix.chunks_exact(16)) {
            for (score, bytes) in scores.iter_mut().zip(row.chunks_exact(4)) {
                *score += feature * f32::from_le_bytes(bytes.try_into().unwrap());
            }
        }
        let mut order = [0, 1, 2, 3];
        order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
        order.map(|i| ["disciplina", "logos", "dialogos", "default"][i])
    }
}

#[test]
fn withheld_routes() {
    let model = super::model().unwrap();
    for (prompt, name) in [
        ("Give me a summary of the story", "disciplina"),
        ("Show evidence for volcanoes", "disciplina"),
        ("Why couldn't I go swimming?", "logos"),
        ("Why didn't I do the earlier one?", "logos"),
        ("Continue my plan", "dialogos"),
        ("Return to the question", "dialogos"),
        ("I like swimming", "default"),
        ("Where is London?", "default"),
    ] {
        assert_eq!(model.engine_order(prompt)[0], name, "{prompt}");
    }
}

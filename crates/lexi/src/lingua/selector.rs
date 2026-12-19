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

impl Model {
    /// Pairwise relevance only. The symbolic reader owns entailment.
    pub fn relevance(&self, question: &str, choice: &str, sentence: &str) -> f32 {
        let head = include_bytes!("../../../../experiments/lingua/evidence.bin");
        let [q, c, s] = [question, choice, sentence].map(|text| text.to_ascii_lowercase());
        let [q, c, s] = [&q, &c, &s].map(|text| {
            text.split(|v: char| !v.is_ascii_alphabetic())
                .filter(|w| {
                    !matches!(
                        *w,
                        "" | "a"
                            | "an"
                            | "the"
                            | "what"
                            | "who"
                            | "did"
                            | "does"
                            | "which"
                            | "statement"
                            | "is"
                            | "true"
                    )
                })
                .collect::<Vec<_>>()
        });
        let coverage =
            |v: &[&str]| v.iter().filter(|w| s.contains(w)).count() as f32 / v.len().max(1) as f32;
        let target = [q.as_slice(), c.as_slice()].concat();
        let positions: Vec<_> = target
            .iter()
            .filter_map(|w| s.iter().position(|v| v == w))
            .collect();
        let neg = |v: &[&str]| v.contains(&"not") || v.contains(&"never");
        let mean = |v: &[&str]| {
            let mut out = [0f32; 64];
            let mut n = 0;
            for w in v {
                if let Some(id) = self.vocab.iter().position(|token| token == w) {
                    self.weights[0].accumulate(id * 64, 1., &mut out);
                    n += 1;
                }
            }
            out.map(|x| x / n.max(1) as f32)
        };
        let features = [
            coverage(&q),
            coverage(&c),
            f32::from(positions.is_sorted()),
            f32::from(!s.is_empty() && s.first() == target.first()),
            f32::from(neg(&s) == neg(&target)),
        ];
        features
            .into_iter()
            .chain(mean(&target).into_iter().zip(mean(&s)).map(|(x, y)| x * y))
            .zip(head.chunks_exact(4))
            .map(|(x, b)| x * f32::from_le_bytes(b.try_into().unwrap()))
            .sum()
    }
}

#[test]
fn relevance_prefers_the_matching_actor_and_polarity() {
    let m = super::model().unwrap();
    let score = |s| m.relevance("Omar fixed what?", "clock", s);
    let positive = score("Omar fixed the clock in the tower.");
    for text in [
        "The clock fixed Omar.",
        "Omar never fixed the clock.",
        "Someone fixed the clock.",
        "Omar saw the clock.",
        "Omar fixed the box.",
    ] {
        assert!(positive > score(text), "{text}");
    }
}

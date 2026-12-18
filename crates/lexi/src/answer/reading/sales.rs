//! Two dated sales of the same unit, a unit price and a stated expense.
use lexicon_arithmetica::Sale;
use lexicon_semantica::number;

#[derive(Debug, Clone)]
pub(super) struct Sales {
    seller: String,
    days: [String; 2],
    counts: [i64; 2],
    item: String,
    price: i64,
    expense: i64,
    recipient: String,
    result: Sale,
}

fn same_group(seller: &str, who: &str) -> bool {
    if seller == who || who == "they" {
        return true;
    }
    let Some(name) = who.strip_prefix("the ") else {
        return false;
    };
    let Some(head) = seller.split_whitespace().last() else {
        return false;
    };
    head == name
        || super::super::knowledge::properties("group_reference", head)
            .iter()
            .any(|v| v == name)
}

impl Sales {
    pub fn parse(raw: &str, v: &super::Validator) -> Option<Self> {
        let text = raw.trim_end_matches('.').to_lowercase();
        let sentences: Vec<_> = text.split(". ").collect();
        let [sold, cost, spent] = sentences.as_slice() else {
            return None;
        };
        let (seller, sales) = sold.split_once(" sold ")?;
        if seller
            .split_whitespace()
            .any(|w| matches!(w, "never" | "not" | "if" | "might" | "almost"))
        {
            return None;
        }
        let (a, b) = sales.split_once(" and ")?;
        let (qty, first) = a.split_once(" on ")?;
        let (n, item) = qty.split_once(' ')?;
        let (second_qty, second) = b.split_once(" on ")?;
        if first == second
            || ![first, second]
                .iter()
                .all(|d| lexicon_chronos::WEEK.contains(d))
        {
            return None;
        }
        let counts = [
            number(n)?,
            number(
                second_qty
                    .strip_suffix(&format!(" {item}"))
                    .unwrap_or(second_qty),
            )?,
        ];
        let unit = v.lexicon.singular_of(item);
        let price = money(cost.strip_prefix(&format!("each {unit} cost "))?)?;
        let (payer, expense) = spent.split_once(" spent ")?;
        if !same_group(seller, payer) {
            return None;
        }
        let (outlay, recipient) = expense.split_once(" and donated the rest to ")?;
        let expense = money(outlay.split_once(" on ").map_or(outlay, |p| p.0))?;
        let result = Sale::calculate(&counts, price, expense)?;
        if result.net < 0 {
            return None;
        }
        Some(Self {
            seller: seller.into(),
            days: [first.into(), second.into()],
            counts,
            item: item.into(),
            price,
            expense,
            recipient: recipient.into(),
            result,
        })
    }
    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        let [a, b] = self.counts;
        let r = &self.result;
        let sum = format!("{a} + {b} = {} {}", r.units, self.item);
        let work = format!(
            "{sum}. {} × {} = {} dollars. {} - {} = {} dollars.",
            r.units, self.price, r.gross, r.gross, self.expense, r.net
        );
        if matches!(q, "how much" | "how much money" | "and the money") {
            #[cfg(feature = "lingua")]
            let joined = crate::lingua::model().and_then(|m| m.fact_join()) == Some("and");
            #[cfg(not(feature = "lingua"))]
            let joined = false;
            let question = if joined {
                "I have sales and expenses. Do you mean the proceeds or the donation?"
            } else {
                "Do you mean the gross sales or the amount donated?"
            };
            return Some((
                question.into(),
                "The total before expenses differs from the amount donated when there are costs."
                    .into(),
            ));
        }
        if matches!(
            q,
            "summarize the sale" | "summarize the sales" | "what were the sales results"
        ) {
            #[cfg(feature = "lingua")]
            let join = crate::lingua::model().and_then(|m| m.fact_join()) == Some("and");
            #[cfg(not(feature = "lingua"))]
            let join = false;
            let link = if join { ", and they" } else { ". They" };
            return Some((
                format!(
                    "They raised {} dollars{link} donated {} dollars after expenses.",
                    r.gross, r.net
                ),
                work,
            ));
        }
        if matches!(
            q,
            "the proceeds"
                | "gross sales"
                | "the gross sales"
                | "before expenses"
                | "how much did they raise"
        ) {
            return Some((
                format!("{} dollars.", r.gross),
                format!("{sum}. {} × {} = {} dollars.", r.units, self.price, r.gross),
            ));
        }
        if matches!(
            q,
            "the donation" | "the amount donated" | "after expenses" | "and after expenses"
        ) {
            return Some((format!("{} dollars.", r.net), work));
        }
        if let Some(body) = q.strip_prefix(&format!("how many {} did ", self.item)) {
            if body
                .strip_suffix(" sell altogether")
                .or_else(|| body.strip_suffix(" sell in total"))
                .is_some_and(|who| same_group(&self.seller, who))
            {
                return Some((format!("{}.", r.units), sum));
            }
        }
        if q == format!("how much money did {} receive", self.recipient)
            || q == "how much was donated"
            || q == "how much did they donate"
        {
            return Some((format!("{} dollars.", r.net), work));
        }
        if matches!(q, "which day had higher sales" | "which day had more sales")
            || q == format!(
                "which day had higher {} sales",
                self.item.trim_end_matches('s')
            )
        {
            let answer = if a == b {
                "The sales were equal".into()
            } else {
                super::cap(&self.days[usize::from(b > a)])
            };
            return Some((
                format!("{answer}."),
                format!("{} on {} and {} on {}.", a, self.days[0], b, self.days[1]),
            ));
        }
        None
    }
}

fn money(s: &str) -> Option<i64> {
    number(
        s.strip_suffix(" dollars")
            .or_else(|| s.strip_suffix(" dollar"))?,
    )
}

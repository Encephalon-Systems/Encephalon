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
    recipient: Option<String>,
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
        let [sold, cost, extra @ ..] = sentences.as_slice() else {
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
        let donation = match extra {
            [] => None,
            [spent] => {
                let (payer, expense) = spent.split_once(" spent ")?;
                if !same_group(seller, payer) {
                    return None;
                }
                let (outlay, recipient) = expense.split_once(" and donated the rest to ")?;
                let expense = money(outlay.split_once(" on ").map_or(outlay, |p| p.0))?;
                Some((expense, recipient.to_string()))
            }
            _ => return None,
        };
        let expense = donation.as_ref().map_or(0, |d| d.0);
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
            recipient: donation.map(|d| d.1),
            result,
        })
    }
    fn daily(&self, q: &str) -> Option<(String, String)> {
        let (money, body) = if let Some(body) = q.strip_prefix("how much ") {
            (true, body)
        } else {
            (false, q.strip_prefix("how many ")?)
        };
        let (focus, action) = body.split_once("did ")?;
        let focus = focus.trim();
        let direction = if money {
            match focus {
                "" | "money" => None,
                "more" | "more money" => Some("more"),
                "less" | "less money" => Some("less"),
                _ => return None,
            }
        } else if focus == self.item {
            None
        } else {
            let (word, item) = focus.split_once(' ')?;
            if item != self.item || !matches!(word, "more" | "fewer") {
                return None;
            }
            Some(word)
        };
        let (predicate, dates) = action.split_once(" on ")?;
        let (who, verb) = predicate.rsplit_once(' ')?;
        if !same_group(&self.seller, who)
            || !(if money {
                matches!(verb, "earn" | "make" | "raise")
            } else {
                verb == "sell"
            })
        {
            return None;
        }
        let Some(direction) = direction else {
            let (count, amount) = self.day_value(dates, money)?;
            let unit = if money { "dollars" } else { &self.item };
            let evidence = if money {
                format!("{count} × {} = {amount} dollars.", self.price)
            } else {
                format!("{count} {unit} on {}.", super::cap(dates))
            };
            return Some((format!("{amount} {unit}."), evidence));
        };
        let (first, second) = dates.split_once(" than ")?;
        let second = second.strip_prefix("on ").unwrap_or(second);
        self.compare(first, second, money, Some(direction))
    }
    fn day_value(&self, day: &str, money: bool) -> Option<(i64, i64)> {
        let count = self.counts[self.days.iter().position(|d| d == day)?];
        let value = if money {
            Sale::calculate(&[count], self.price, 0)?.gross
        } else {
            count
        };
        Some((count, value))
    }
    fn compare(
        &self,
        first: &str,
        second: &str,
        money: bool,
        direction: Option<&str>,
    ) -> Option<(String, String)> {
        let unit = if money { "dollars" } else { &self.item };
        if first == second {
            return None;
        }
        let (_, a) = self.day_value(first, money)?;
        let (_, b) = self.day_value(second, money)?;
        let delta = a.max(b).checked_sub(a.min(b))?;
        let relation = if a > b {
            "more"
        } else if money {
            "less"
        } else {
            "fewer"
        };
        let answer = if delta == 0 {
            format!("Both days were equal at {a} {unit}.")
        } else if direction.is_none() || Some(relation) == direction {
            format!("{delta} {unit}.")
        } else {
            format!(
                "{} had {delta} {unit} {relation} than {}.",
                super::cap(first),
                super::cap(second)
            )
        };
        let reason = format!(
            "{a} {unit} on {} and {b} on {}. {} - {} = {delta} {unit}.",
            super::cap(first),
            super::cap(second),
            a.max(b),
            a.min(b)
        );
        Some((answer, reason))
    }
    pub fn answer(&self, q: &str) -> Option<(String, String)> {
        if let Some(pair) = q
            .strip_prefix("what was the difference in revenue between ")
            .or_else(|| q.strip_prefix("what was the difference in earnings between "))
        {
            let (first, second) = pair.split_once(" and ")?;
            return self.compare(first, second, true, None);
        }
        if let Some(reply) = self.daily(q) {
            return Some(reply);
        }
        let [a, b] = self.counts;
        let r = &self.result;
        let sum = format!("{a} + {b} = {} {}", r.units, self.item);
        if self.recipient.is_none()
            && matches!(
                q,
                "how much"
                    | "how much money"
                    | "and the money"
                    | "summarize the sale"
                    | "summarize the sales"
                    | "what were the sales results"
            )
        {
            return Some((
                format!("They raised {} dollars before expenses.", r.gross),
                format!("{sum}. {} × {} = {} dollars.", r.units, self.price, r.gross),
            ));
        }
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
            self.recipient.as_ref()?;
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
        if self
            .recipient
            .as_ref()
            .is_some_and(|r| q == format!("how much money did {r} receive"))
            || q == "how much was donated"
            || q == "how much did they donate"
        {
            self.recipient.as_ref()?;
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

#[test]
fn daily_sales_require_matching_evidence() {
    let mut lex = lexicon_grammaticae::Lexicon::new();
    lex.load_all();
    let v = super::Validator::new(&lex);
    let sales = Sales::parse(
        "The club sold 4 tickets on Monday and 7 on Friday. Each ticket cost two dollars.",
        &v,
    )
    .unwrap();
    for q in [
        "how much did they donate",
        "after expenses",
        "how much did they earn on sunday",
        "how much more did the team earn on friday than monday",
        "how many more books did they sell on friday than monday",
    ] {
        assert!(sales.answer(q).is_none(), "{q}");
    }
}

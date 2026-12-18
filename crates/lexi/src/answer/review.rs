//! Explicit one-pair memory review. A bare yes never deletes a fact.
use super::{Context, Mind, phrase_fact};

pub(super) fn respond(ctx: &mut Context, mind: &mut Mind, line: &str) -> Option<String> {
    let pending = ctx.review.take();
    let mut prefix = String::new();
    match line {
        "review memory" | "review my memory" | "check memory for conflicts" => {}
        "consolidate memory" => {
            let count = mind.memory_mut().semantic.consolidate();
            if count > 0 {
                mind.resync();
            }
            prefix = format!("Merged {count} duplicate records. ");
        }
        "keep the first" | "keep the second" => {
            let pair = pending?;
            let keep = usize::from(line == "keep the second");
            if !mind.memory_mut().semantic.resolve_pair(&pair, keep) {
                return Some("The facts changed. Please review memory again.".into());
            }
            mind.resync();
            prefix = format!("Kept “{}”. ", phrase_fact(&pair[keep]));
        }
        "keep both" | "cancel review" if pending.is_some() => {
            return Some("I left both facts unchanged.".into());
        }
        _ => return None,
    }
    if let Some(pair) = mind.memory().semantic.review_pair() {
        let answer = format!(
            "{prefix}I found a conflict between “{}” and “{}”. Say “keep the first”, “keep the second”, or “keep both”.",
            phrase_fact(&pair[0]),
            phrase_fact(&pair[1])
        );
        ctx.review = Some(pair);
        Some(answer)
    } else {
        Some(format!(
            "{prefix}I found no direct conflicts in saved facts."
        ))
    }
}

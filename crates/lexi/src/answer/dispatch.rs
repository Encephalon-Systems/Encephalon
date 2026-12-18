//! The selector ranks engines. Each handler can decline; a model score
//! never confirms a hypothesis or authorizes saving a definition.
use super::{Context, learning::Clarification, plans};

fn resume(ctx: &mut Context, q: &str) -> Option<String> {
    let definition = matches!(
        q,
        "resume the definition" | "resume my definition" | "return to the definition"
    );
    let plan = matches!(
        q,
        "resume the plan" | "resume my plan" | "back to my plan" | "continue my plan"
    );
    let either = matches!(
        q,
        "what were you asking"
            | "resume the question"
            | "back to the question"
            | "continue the question"
            | "return to the question"
    );
    if !definition && !plan && !either {
        return None;
    }
    if either && ctx.paused_learning.is_some() && ctx.paused_plan {
        return Some(
            "I have two questions open. Say “resume the definition” or “resume my plan”.".into(),
        );
    }
    if definition || either {
        if let Some(goal) = ctx.paused_learning.take() {
            let prompt = match &goal {
                Clarification::Unknown(noun) => format!("What kind of thing is a {noun}?"),
                Clarification::Confirm(noun, kind) => {
                    format!("Should I remember that {noun} is a type of {kind}?")
                }
            };
            ctx.learning = Some(goal);
            return Some(prompt);
        }
    }
    if (plan || either) && ctx.paused_plan {
        let current = ctx.plans.current.as_ref()?;
        let prompt = if current.confirmed {
            "What did you do instead?".into()
        } else {
            format!(
                "Did you change your plan to {} because {}?",
                plans::perspective(&current.action),
                plans::perspective(&current.event)
            )
        };
        ctx.plans.pending = true;
        ctx.paused_plan = false;
        return Some(prompt);
    }
    None
}

pub(super) fn respond(ctx: &mut Context, input: &str, q: &str, pending: bool) -> Option<String> {
    if q == "cancel the definition" && ctx.paused_learning.take().is_some() {
        return Some("I dropped the definition without saving it.".into());
    }
    if q == "cancel the plan question" && ctx.paused_plan {
        ctx.paused_plan = false;
        return Some("I dropped the plan question.".into());
    }
    let choice = std::mem::take(&mut ctx.choose_plan);
    if ctx.plans.current.is_none()
        && ctx.paused_learning.is_none()
        && ctx.passage.is_none()
        && !q.starts_with("i ")
        && !q.starts_with("because ")
    {
        return None;
    }
    let fallback = ["disciplina", "dialogos", "logos", "default"];
    #[cfg(feature = "lingua")]
    let order = crate::lingua::model().map_or(fallback, |m| m.engine_order(q));
    #[cfg(not(feature = "lingua"))]
    let order = fallback;
    for engine in order {
        // Permit a polite wrapper on the model's first choice. The inner
        // request still has to pass that engine's own grammar.
        let q = if engine == order[0] {
            q.strip_prefix("please ")
                .or_else(|| q.strip_prefix("could you please "))
                .unwrap_or(q)
        } else {
            q
        };
        match engine {
            "disciplina" => {
                if let Some(p) = &ctx.passage {
                    if let Some((answer, reason)) = p.extract(q) {
                        ctx.explanation = Some(reason);
                        return Some(answer);
                    }
                }
            }
            "dialogos" => {
                if let Some(answer) = resume(ctx, q) {
                    return Some(answer);
                }
            }
            "logos" => {
                if let Some(answer) = plans::clarify(&ctx.plans, q, choice, &mut ctx.choose_plan) {
                    return Some(answer);
                }
                if let Some(reply) = plans::respond(&mut ctx.plans, input, pending) {
                    if !input.contains('?')
                        && (pending
                            || ctx.plans.pending
                            || lexicon_grammaticae::rephrase::interrupted_plan(q).is_some())
                    {
                        ctx.paused_plan = false;
                    }
                    return Some(reply);
                }
            }
            // The general pipeline owns unconstrained turns. Keep checking
            // narrowly scoped engines for a valid match on uncertain input.
            _ => {}
        }
    }
    None
}

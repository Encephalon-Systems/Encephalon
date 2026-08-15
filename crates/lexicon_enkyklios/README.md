Meant to be used as knowledge expansion for Lexicon Grammaticae. 

Lexicon Enkyklios is meant to be a knowledge database that carries additional details beyond dictionary entrees, and should be written in Prolog via Scryer. This allows anyone to expand the knowledge database by hand if they so choose, and reduces the language model's need to think. Remember; "reduce" is not the same as "eliminate". 

This library should dynamically detect Prolog files before compilation. Different users may want to specialize their copy of Lexi for specific subjects, reducing bloat. That is why zoology has their own dedicated folder. 

Lexicon Enkyklios is not intended to replace the language model. It serves as an externalized reasoning and knowledge layer, allowing Lexi to verify information, reduce hallucinations, and specialize its capabilities without retraining the model.

---

## On the accuracy of the shipped packs

**These packs are not an authoritative source, and nothing in them should be
used as a primary reference.** They were assembled by a non-expert for a
grammar and reasoning experiment. The values are approximate figures rounded
from published ranges — mid-points, not measurements — and no clinical,
veterinary, or academic use is intended or supported.

This matters more here than it would in most data files, because of how the
knowledge is used. A fact pulled from a pack is handed to the language model as
a `LookedUp` grounding line, which means it is presented as TRUE and DISPLACES
the model's own doubt rather than inviting it. A wrong fact in a pack is
therefore worse than a missing one: the model will not argue with it. Anyone
relying on a pack for something that matters should check the facts against a
real reference first, and anyone authoring a pack should prefer leaving a
predicate out over guessing at its value.

The `anatomy` pack in particular describes a typical healthy adult human.
Individual variation is large, and several of its figures (organ masses, bone
lengths) are stated as one number where the honest answer is a range.

## Packs

    knowledge/
      zoology/     ~399 predicates — a TAXONOMY, organised by is-a
      anatomy/     ~62 predicates  — a MEREOLOGY, organised by part-of

A pack is any directory holding a `main.pl` or `load.pl`. Enkyklios discovers
that entrypoint and the entrypoint owns everything else, so **adding a domain
needs no Rust change** — drop a directory beside these two and it loads. The
`knowledge/` root itself holds no entrypoint, which makes it a container;
discovery descends exactly one level, deliberately, so an unrelated Prolog tree
sitting under the root is never executed.

Anatomy exists as much to test that claim as to answer questions about the body.
It is the second pack, and the first real evidence that "two or more" works.
`examples/probe_two_packs.rs` is the battery.

## The one thing to know before adding a pack

**The pack boundary is not a namespace boundary.** Each pack is consulted under
its own Prolog module name, which looks like isolation — but callers query with
a bare goal naming no module, so every pack's clauses land in one flat
predicate space. Two packs defining the same predicate name will either share it
or destroy each other's clauses, silently, with no warning you will see.

Which one happens was measured (`examples/probe_collision_matrix.rs`):

| the clauses live in    | `multifile` | no `multifile` |
|------------------------|-------------|----------------|
| the entrypoint         | **LOST**    | **LOST**       |
| a `use_module`'d file  | additive    | **LOST**       |

So there are two rules, and `multifile` alone is not enough:

1. Put facts in files the entrypoint imports, never in the entrypoint itself.
   The entrypoint is the file consulted under the per-pack module name, and a
   predicate defined inside a module cannot accumulate with another pack's.
2. Declare `:- multifile(name/arity).` for anything you intend to share, before
   the file defining it is loaded.

Share a name when the packs genuinely mean the same thing by it — zoology and
anatomy both have a `common_name/2`, both declare it, and one predicate
correctly answers for a lion and for a heart. Namespace it otherwise. The
anatomy pack's first draft named its front end `main`, `command_loop`,
`print_welcome` and so on, collided with zoology's identically named front end
on six predicates, and Scryer discarded one pack's copy of each; that is why
everything in `anatomy/main.pl` is now prefixed `anatomy_`.

`KnowledgeBase::shared_predicates()` reports every shared name and grades it;
`unguarded_collisions()` returns just the lossy ones. A non-empty result there
is a load-time defect, not a warning — the clauses are already gone by the time
any query runs, so nothing downstream can detect it.

## A pack contains more than knowledge

Both shipped packs include a command-line front end beside their facts, and a
front end is not askable: `handle_command/1` scans identically to `carnivore/1`,
but asking it runs a `read/1` loop that never yields an answer. That took the
host process to 19 GB in ninety seconds once.

`KnowledgeBase::predicates()` therefore offers only what DESCRIBES, withholding
what DOES — decided by whether a clause reaches a Prolog I/O builtin, closed
transitively. The list is names from the LANGUAGE, so a new pack is classified
by the same rule with no Rust change; anatomy's front end was withheld correctly
the first time it loaded, having never been shown to the filter.
`all_predicates()` still shows everything, so "why isn't this offered?" is
answerable. Every query is separately bounded by an inference budget, so
whatever slips through still returns.

## Probes

    cargo run --release -p lexicon_enkyklios --example probe_two_packs
    cargo run --release -p lexicon_enkyklios --example probe_pack_isolation
    cargo run --release -p lexicon_enkyklios --example probe_collision_matrix
    cargo run --release -p lexi_test --example probe_two_domains

# Lexicon Grammaticae + Lexi — developer entry points.
#
# The rules encoded here are not stylistic; each one is a lesson this repo
# already paid for:
#
#   * ALWAYS --release. A debug build loads a 100k-word lexicon and instantiates
#     ~127k patterns PER TEST BINARY. `cargo test` without --release is not slow,
#     it is unusable.
#   * The corpus scan takes its sentence cap as the THIRD argument. Passing it
#     second silently sets the MODE instead and leaves the cap at 400.
#   * ~61 build warnings are pre-existing (mostly dead code and unused
#     imports). They are not regressions and nothing here treats them as
#     failures. That figure was ~169 before the workspace split, because the
#     `lexi` binary compiled its own copy of the engine and re-reported the
#     engine's warnings; only ~61 were ever distinct.

CARGO   ?= cargo
REL     := --release
WS      := --workspace
CORPUS  ?= history_files
MAXVAL  ?= 4000

.DEFAULT_GOAL := help
.PHONY: help build build-all check test test-fast test-lg test-lexi ratchet \
        corpus corpus-drift probes lg lexi chat ml ml-gpu lint fmt fmt-check \
        hooks docker docker-test audit clean tree engine-only

## ---------------------------------------------------------------- help ----

help: ## Show this help
	@echo "Lexicon Grammaticae workspace"
	@echo "  crates/lexicon-grammaticae  the grammar engine (library)"
	@echo "  crates/lexi                 the agent + REPL (depends on the engine)"
	@echo ""
	@grep -hE '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) \
	  | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

## --------------------------------------------------------------- build ----

build: ## Release build of both crates
	$(CARGO) build $(REL) $(WS)

build-all: ## Release build including every example and test target
	$(CARGO) build $(REL) $(WS) --all-targets

check: ## Fast type-check, no codegen
	$(CARGO) check $(REL) $(WS) --all-targets

# The engine as a LIBRARY consumer gets it: no shell, no audio, no ALSA.
engine-only: ## Build the grammar engine alone (default-features off)
	$(CARGO) build $(REL) -p lexicon_grammaticae --lib --no-default-features

## ---------------------------------------------------------------- test ----

test: ## Full suite, both crates (the gate — always --release)
	$(CARGO) test $(REL) $(WS)

test-lg: ## Engine tests only
	$(CARGO) test $(REL) -p lexicon_grammaticae

test-lexi: ## Agent tests only
	$(CARGO) test $(REL) -p lexi

# generated_corpus instantiates every pattern and takes ~6 minutes on its own.
# Skipping it gives a fast inner loop; it is NOT a substitute for `make test`.
test-fast: ## Everything except the ~6min pattern ratchet
	$(CARGO) test $(REL) $(WS) --tests -- --skip every_pattern_has_a_validating_instance

ratchet: ## Just the three ratchets (zero, negative, recall)
	$(CARGO) test $(REL) -p lexicon_grammaticae --test generated_corpus --test negative_corpus

## -------------------------------------------------------------- corpus ----

# gaps validates the FIRST $(MAXVAL) all-known sentences, so vocabulary work
# changes WHICH sentences are sampled. Keep MAXVAL above the corpus size when
# comparing before/after, and compare reject COUNTS rather than percentages.
corpus: ## Corpus reject measurement (MAXVAL is the third arg — see notes)
	@test -d $(CORPUS) || { \
	  echo "corpus '$(CORPUS)' not found — it is a separate, gitignored repository."; \
	  echo "Clone it there, or point at another tree: make corpus CORPUS=path"; exit 1; }
	$(CARGO) run $(REL) -p lexicon_grammaticae --example prose_scan \
	  --features markdown -- $(CORPUS) gaps $(MAXVAL)

corpus-drift: ## Standing lexicon/thesaurus POS-drift detectors (run these first)
	@test -d $(CORPUS) || { echo "corpus '$(CORPUS)' not found"; exit 1; }
	$(CARGO) run $(REL) -p lexicon_grammaticae --example prose_scan \
	  --features markdown -- $(CORPUS) nouncheck $(MAXVAL)
	$(CARGO) run $(REL) -p lexicon_grammaticae --example prose_scan \
	  --features markdown -- $(CORPUS) adjcheck $(MAXVAL)

probes: ## List the diagnostic probes (probe-first is the house style)
	@echo "Engine probes  — cargo run --release -p lexicon_grammaticae --example NAME"
	@ls crates/lexicon-grammaticae/examples | sed -n 's/^\(probe[a-z0-9_]*\)\.rs$$/  \1/p'
	@echo "Agent probes   — cargo run --release -p lexi --example NAME"
	@ls crates/lexi/examples | sed -n 's/^\(probe[a-z0-9_]*\)\.rs$$/  \1/p'

## ----------------------------------------------------------------- run ----

# Two binaries, one per crate: `lg` is the grammar shell (an ENGINE front-end),
# `lexi` is the chatbot. `chat` is kept as an alias for the muscle memory.
lg: ## Run the grammar validation shell (engine front-end)
	$(CARGO) run $(REL) -p lexicon_grammaticae --bin lg

lexi: ## Run Lexi, the conversational REPL (persists its store across runs)
	$(CARGO) run $(REL) -p lexi --bin lexi

chat: ## Alias for `lexi` (kept for muscle memory)
	@$(MAKE) --no-print-directory lexi

# The nets are tiny, so on the GPU they are dispatch-bound, not compute-bound:
# at the default batch 256 Vulkan is only ~1.17x the CPU. Batch size is the
# lever — 2048 gives ~4.6x at equal validation accuracy, and costs nearly
# nothing on the GPU. Raising it does NOT help on the CPU.
ml: ## Quarantined trainer, CPU (NdArray backend)
	$(CARGO) run $(REL) -p lexicon_grammaticae --example textgen --features ml

ml-gpu: ## Quarantined trainer, GPU (Vulkan via CubeCL); LEXI_BATCH is the lever
	LEXI_BATCH=$${LEXI_BATCH:-2048} $(CARGO) run $(REL) \
	  -p lexicon_grammaticae --example textgen --features ml-vulkan

## ---------------------------------------------------------------- lint ----

# Deliberately NOT `-D warnings` — for now. ~61 warnings predate this tooling,
# mostly dead code and unused imports, so gating today would make every CI run
# red for reasons unrelated to the change under review. At 61 (of which cargo
# offers to fix ~53 automatically) clearing them and turning the gate ON is a
# realistic next step, unlike at the pre-split figure of ~169.
lint: ## Clippy report (advisory — pre-existing warnings are not failures)
	$(CARGO) clippy $(REL) $(WS) --all-targets 2>&1 | tail -40

# Likewise advisory: the tree is ~6k rustfmt diffs away from default style, so a
# hard fmt gate would be a repo-wide reformat masquerading as a lint. Run it on
# files you touch if you like; do not bulk-apply.
fmt-check: ## Report rustfmt drift without changing anything
	@$(CARGO) fmt --check 2>/dev/null | grep -c '^Diff in' \
	  | xargs -I{} echo "rustfmt would change {} hunks (advisory, not a gate)"

## -------------------------------------------------------------- devenv ----

hooks: ## Install the pre-commit hook (fast gates only)
	git config core.hooksPath .githooks
	@echo "hooks installed: .githooks (pre-commit runs build + test-fast)"

docker: ## Build the reproducible image
	docker build -t lexicon-grammaticae:dev .

docker-test: ## Run the full suite inside the image
	docker run --rm lexicon-grammaticae:dev make test

tree: ## Show the workspace layout
	@echo "crates/lexicon-grammaticae/src:" && ls crates/lexicon-grammaticae/src
	@echo "crates/lexi/src:" && ls crates/lexi/src

clean: ## Remove build artifacts
	$(CARGO) clean

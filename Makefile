# Encephalon — developer entry points.
#
# The rules encoded here are not stylistic; each one is a lesson this repo
# already paid for:
#
#   * ALWAYS --release. A debug build loads a 100k-word lexicon and instantiates
#     ~127k patterns PER TEST BINARY. `cargo test` without --release is not slow,
#     it is unusable.
#   * The corpus scan takes its sentence cap as the THIRD argument. Passing it
#     second silently sets the MODE instead and leaves the cap at 400.
#   * The tree builds at ZERO warnings, across every feature combination, and
#     CI gates on it with -D warnings. If you add one, fix it in the same
#     commit — that is far cheaper than the 63 this repo carried until they
#     were cleared in one pass.

CARGO   ?= cargo
REL     := --release
WS      := --workspace
CORPUS  ?= corpus
MAXVAL  ?= 4000

.DEFAULT_GOAL := help
.PHONY: help build build-all check test test-fast test-lg test-lexi ratchet babi grade5 \
        sermo-data sermo-train sermo-eval \
        corpus corpus-drift probes lg lexi chat ml ml-gpu lint fmt fmt-check \
        hooks docker docker-test audit clean tree engine-only warnings

## ---------------------------------------------------------------- help ----

help: ## Show this help
	@echo "Encephalon workspace"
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
	  echo "corpus '$(CORPUS)' not found — the original corpus lives in corpus/ (see corpus/README.txt)."; \
	  echo "Point at another tree with: make corpus CORPUS=path"; exit 1; }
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

## ------------------------------------------------------------- grade 5 ----

# bAbI (Weston et al. 2015), the 1k test split, as JSONL from a Hugging Face
# mirror pinned to one commit: the original Facebook and author URLs are dead
# (403 / 404). Downloaded, never committed — same rule as model weights — and
# checked against a fixed SHA-256 so a changed mirror cannot move the score.
BABI_REV    := 1da25875bda08552be0dbb0ec4ee1d37c6f31667
BABI_URL    := https://huggingface.co/datasets/Muennighoff/babi/resolve/$(BABI_REV)/babi_test.jsonl
BABI_SHA256 := 775f4a74059f24fc0f62750ab12cb80e5a9ecbb63f8f44d6d629b2958d19c84c
BABI_FILE   := crates/lexi_test/data/babi/babi_test.jsonl
PER_TASK    ?= 50

babi: ## Fetch the bAbI test split for the grade-5 benchmark (verified)
	@mkdir -p $(dir $(BABI_FILE))
	@test -f $(BABI_FILE) || curl -sSfL -o $(BABI_FILE) $(BABI_URL)
	@echo "$(BABI_SHA256)  $(BABI_FILE)" | sha256sum -c -

grade5: babi ## Score Lexi on bAbI, per task (PER_TASK=50 items each)
	$(CARGO) run $(REL) -p lexi_test --example grade5 -- $(PER_TASK)

## --------------------------------------------------------------- sermo ----

# Sermo, Lexi's conversational model (experiments/sermo). The
# datasets are pinned by revision and SHA-256 (experiments/sermo/DATA.md) and
# never committed. prepare.py needs a Python with pyarrow (SODA is Parquet):
# set SERMO_PY, e.g. a venv's python.
SERMO_DIR := crates/lexi_test/data/sermo
SERMO_PY  ?= python3
SODA_REV  := fdc848ab0183208ea7808206c91c724414d0a071
TC_REV    := 7c939229cbcf6f55f6977b341a5a2f2fe982d53f
OA_REV    := fdf72ae0827c1cda404aff25b6603abec9e3399b
define sermo_fetch
	@test -f $(SERMO_DIR)/$(1) || curl -sSfL -o $(SERMO_DIR)/$(1) $(2)
	@echo "$(3)  $(SERMO_DIR)/$(1)" | sha256sum -c -
endef

sermo-data: ## Fetch Sermo's pinned datasets, prepare and encode them
	@mkdir -p $(SERMO_DIR)
	$(call sermo_fetch,soda_train.parquet,https://huggingface.co/datasets/allenai/soda/resolve/$(SODA_REV)/train.parquet,b21314575fdc4cbf9fc74f7af4854d55fba8cc9ba72f2f3791ae2df8b23032c4)
	$(call sermo_fetch,soda_valid.parquet,https://huggingface.co/datasets/allenai/soda/resolve/$(SODA_REV)/valid.parquet,3e813e5b14c4edca5849cb7922f9c38568ecb71f27931a7c4c29ec1160bd0d1c)
	$(call sermo_fetch,topical_train.json,https://raw.githubusercontent.com/alexa/Topical-Chat/$(TC_REV)/conversations/train.json,39a079d8464ea5f44f0fd78dbc85fd4eed96303347cbf4f9301f823e3c0f437f)
	$(call sermo_fetch,topical_valid_freq.json,https://raw.githubusercontent.com/alexa/Topical-Chat/$(TC_REV)/conversations/valid_freq.json,d14e8bde94fa5556d4aad8fd3fb666df674e4fef8b4193c8c3c06c72822a366b)
	$(call sermo_fetch,topical_valid_rare.json,https://raw.githubusercontent.com/alexa/Topical-Chat/$(TC_REV)/conversations/valid_rare.json,b0f3c59584ea4ed61e368dc94feade6ba499a207a6437573b028d1f3ff918714)
	$(call sermo_fetch,topical_test_freq.json,https://raw.githubusercontent.com/alexa/Topical-Chat/$(TC_REV)/conversations/test_freq.json,3c65693d59e40a1fb58ead35dcfe85fbcc88ea93a4d74557df620996f72c8f08)
	$(call sermo_fetch,topical_test_rare.json,https://raw.githubusercontent.com/alexa/Topical-Chat/$(TC_REV)/conversations/test_rare.json,4f21a18be16e310840280678e7bb4646852573b239b69183ddf8898f40119567)
	$(call sermo_fetch,oasst1_ready.trees.jsonl.gz,https://huggingface.co/datasets/OpenAssistant/oasst1/resolve/$(OA_REV)/2023-04-12_oasst_ready.trees.jsonl.gz,2a9a8fd343e9b28e04a895a669d3253f82d93e9c174d440199ae19d5fafbdff7)
	$(SERMO_PY) -I experiments/sermo/prepare.py $(SERMO_DIR)
	python3 experiments/sermo/synthetic.py $(SERMO_DIR)
	$(CARGO) run $(REL) -p lexi_test --example sermo_data

sermo-train: ## Train Sermo on the GPU (Vulkan); writes experiments/sermo/sermo.bin
	SERMO_D=384 SERMO_LAYERS=8 SERMO_HEADS=6 SERMO_STEPS=40000 SERMO_EVERY=4000 \
	  $(CARGO) run $(REL) -p lexi_test --example train_sermo --features sermo-gpu
	$(CARGO) run $(REL) -p lexi_test --example sermo_heads

sermo-eval: ## Sermo on Lingua's evaluation sets and its own held-out set
	$(CARGO) run $(REL) -p lexi --example evaluate_sermo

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

# rustc warnings are a hard gate (see `warnings`); clippy stays advisory, being
# a much larger and more opinionated surface.
lint: ## Clippy report (advisory)
	$(CARGO) clippy $(REL) $(WS) --all-targets 2>&1 | tail -40

warnings: ## Fail if the workspace has ANY rustc warning (what CI gates on)
	RUSTFLAGS="-D warnings" $(CARGO) build $(REL) $(WS) --all-targets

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
	docker build -t encephalon:dev .

docker-test: ## Run the full suite inside the image
	docker run --rm encephalon:dev make test

tree: ## Show the workspace layout
	@echo "crates/lexicon-grammaticae/src:" && ls crates/lexicon-grammaticae/src
	@echo "crates/lexi/src:" && ls crates/lexi/src

clean: ## Remove build artifacts
	$(CARGO) clean

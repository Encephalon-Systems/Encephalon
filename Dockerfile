# Reproducible build/test environment for the Lexicon Grammaticae workspace.
#
# The one non-obvious requirement is ALSA. Lexi's REPL uses rodio for audio
# feedback, rodio pulls cpal, and cpal's alsa-sys needs the ALSA development
# headers plus pkg-config at BUILD time. Without them the `lexi` crate fails to
# link with an error that points at alsa-sys rather than at the missing package,
# which is a genuinely confusing first-run experience.
#
#   docker build -t lexicon-grammaticae:dev .
#   docker run --rm lexicon-grammaticae:dev make test
#   docker run --rm -it lexicon-grammaticae:dev make lexi
#
# The corpus (history_files/) is a SEPARATE, gitignored repository and is not
# baked in. Mount it to run the corpus measurement:
#
#   docker run --rm -v $PWD/history_files:/app/history_files \
#     lexicon-grammaticae:dev make corpus

FROM rust:1.85-bookworm

# libasound2-dev + pkg-config: required by rodio -> cpal -> alsa-sys.
# make: the workspace's entry points live in the Makefile.
RUN apt-get update -qq \
    && apt-get install -y --no-install-recommends \
        libasound2-dev \
        pkg-config \
        make \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Warm the dependency cache on the manifests alone, so editing source does not
# re-download and rebuild the whole dependency graph. The stub targets exist
# only to give cargo something to compile; they are replaced by the real copy.
COPY Cargo.toml ./
COPY crates/lexicon-grammaticae/Cargo.toml crates/lexicon-grammaticae/
COPY crates/lexi/Cargo.toml crates/lexi/
COPY crates/lexicon_logos/Cargo.toml crates/lexicon_logos/
COPY crates/lexicon_chronos/Cargo.toml crates/lexicon_chronos/
COPY crates/lexicon_enkyklios/Cargo.toml crates/lexicon_enkyklios/
COPY crates/lexi_test/Cargo.toml crates/lexi_test/
RUN mkdir -p crates/lexicon_chronos/src crates/lexicon-grammaticae/src crates/lexi/src crates/lexicon_logos/src crates/lexicon_enkyklios/src crates/lexi_test/src \
    && touch crates/lexicon_chronos/src/lib.rs crates/lexicon_logos/src/lib.rs crates/lexicon_enkyklios/src/lib.rs crates/lexi_test/src/lib.rs \
    && echo "fn main() {}" > crates/lexi_test/src/main.rs \
    && echo "" > crates/lexicon-grammaticae/src/lib.rs \
    && echo "" > crates/lexi/src/lib.rs \
    && echo "fn main() {}" > crates/lexi/src/main.rs \
    && cargo build --release --workspace 2>/dev/null || true

COPY . .

# `touch` so cargo does not reuse the stub artifacts from the caching layer.
RUN find crates -name '*.rs' -exec touch {} + \
    && cargo build --release --workspace

CMD ["make", "test"]

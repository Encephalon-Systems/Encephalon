// src/lexicon/thesaurus/verbs/mod.rs - Verb dictionary/thesaurus data.
//
// Entries are grouped into one file per initial letter (a.rs, b.rs, ...).
// When a single letter grows past 500 entries it is split into numbered
// chunks (e.g. s_1.rs, s_2.rs). Within a file, entries keep their original
// order so semantically related words stay grouped together.
// `entries()` concatenates every chunk.

use super::WordSense;

mod a;
mod b;
mod c;
mod d;
mod e;
mod f;
mod g;
mod h;
mod i;
mod j;
mod k;
mod l;
mod m;
mod n;
mod o;
mod p;
mod q;
mod r;
mod s;
mod t;
mod u;
mod v;
mod w;
mod x;
mod y;
mod z;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = Vec::new();
    v.extend(a::entries());
    v.extend(b::entries());
    v.extend(c::entries());
    v.extend(d::entries());
    v.extend(e::entries());
    v.extend(f::entries());
    v.extend(g::entries());
    v.extend(h::entries());
    v.extend(i::entries());
    v.extend(j::entries());
    v.extend(k::entries());
    v.extend(l::entries());
    v.extend(m::entries());
    v.extend(n::entries());
    v.extend(o::entries());
    v.extend(p::entries());
    v.extend(q::entries());
    v.extend(r::entries());
    v.extend(s::entries());
    v.extend(t::entries());
    v.extend(u::entries());
    v.extend(v::entries());
    v.extend(w::entries());
    v.extend(x::entries());
    v.extend(y::entries());
    v.extend(z::entries());
    v
}

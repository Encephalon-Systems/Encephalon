% anatomy/anatomy.pl
% Master loader and rule base for the Anatomy InfoPack.
%
% NOT AN AUTHORITATIVE SOURCE -- see the header in main.pl. Values are
% approximate adult reference figures rounded from published ranges, kept
% here to give the reasoning layer something real to pull on. They are not
% clinical data.
%
% Design principles, inherited from the zoology pack:
%   - Keep the structural relation explicit (part_of, subpart_of).
%   - Prefer structured values over descriptive strings.
%   - State relationships as relationships, not as prose.
%   - Avoid unsupported universal claims.
%
% Where anatomy DIFFERS from zoology, and why the pack is worth having:
% zoology is a TAXONOMY -- every fact hangs off "what kind of thing is
% this". Anatomy is a MEREOLOGY -- the organising relation is part-of, not
% is-a, and it composes (a mitral valve is within a heart is within a
% cardiovascular system). So the two packs exercise different shapes of
% question against the same bridge.

% ============================================================
% MULTIFILE DECLARATIONS -- MUST COME BEFORE THE LOADER BELOW
% ============================================================
%
% Same rule, same reason as zoology/animals.pl: without multifile, each
% newly-loaded file's clauses REPLACE the previous file's rather than
% adding to them, and only the last file's facts survive.
%
% THE PACK BOUNDARY IS NOT A NAMESPACE BOUNDARY. Enkyklios consults each
% pack under its own Prolog module name, which looks like isolation, but a
% caller queries with a bare goal that names no module -- so two packs land
% in one flat predicate space. Measured in
% `examples/probe_pack_isolation.rs`: a name shared with zoology and NOT
% declared multifile on both sides silently loses one pack's facts, and the
% survivor is whichever pack loaded last (alphabetical, so `zoology` beats
% `anatomy` and this pack is the one that would vanish).
%
% `common_name/2` is the one name deliberately shared with zoology -- both
% packs genuinely have common names, and splitting it into
% `anatomical_common_name/2` would be inventing a distinction to dodge a
% problem rather than declaring it. Everything else here is chosen to be
% disjoint from zoology's ~399 predicates. `examples/probe_two_packs.rs`
% checks that claim rather than trusting it.

:- multifile(common_name/2).

% Identity and naming:
:- multifile(latin_name/2).
:- multifile(alternative_name/2).
% Category membership (arity 1):
:- multifile(organ/1).
:- multifile(bone/1).
:- multifile(muscle/1).
:- multifile(gland/1).
:- multifile(nerve/1).
:- multifile(vessel/1).
:- multifile(vital_organ/1).
:- multifile(paired_structure/1).
:- multifile(hollow_organ/1).
:- multifile(body_system/1).
% Structural relations:
:- multifile(part_of/2).
:- multifile(subpart_of/2).
:- multifile(body_region/2).
:- multifile(body_cavity/2).
:- multifile(articulates_with/2).
:- multifile(adjacent_to/2).
% Composition:
:- multifile(tissue_type/2).
:- multifile(cell_type/2).
% Function:
:- multifile(primary_function/2).
:- multifile(secretes/2).
:- multifile(muscle_action/2).
:- multifile(muscle_origin/2).
:- multifile(muscle_insertion/2).
% Measurements:
:- multifile(mass_g/2).
:- multifile(length_cm/2).
:- multifile(width_cm/2).
:- multifile(mass_range_g/3).
:- multifile(length_range_cm/3).
% Counts:
:- multifile(chamber_count/2).
:- multifile(lobe_count/2).
:- multifile(bone_count/2).
:- multifile(vertebra_count/2).
% Supply:
:- multifile(blood_supply/2).
:- multifile(innervation/2).
:- multifile(drains_into/2).
% Classification detail:
:- multifile(bone_type/2).
:- multifile(muscle_type/2).
:- multifile(joint_type/2).

% ------------------------------------------------------------
% DISCONTIGUOUS
% ------------------------------------------------------------
% multifile makes clauses accumulate ACROSS files; discontiguous silences
% the ordering warning WITHIN one file. The system files below group facts
% by structure rather than by predicate, so every shared predicate is
% scattered within its own file and needs both.

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(alternative_name/2).
:- discontiguous(organ/1).
:- discontiguous(bone/1).
:- discontiguous(muscle/1).
:- discontiguous(gland/1).
:- discontiguous(nerve/1).
:- discontiguous(vessel/1).
:- discontiguous(vital_organ/1).
:- discontiguous(paired_structure/1).
:- discontiguous(hollow_organ/1).
:- discontiguous(part_of/2).
:- discontiguous(subpart_of/2).
:- discontiguous(body_region/2).
:- discontiguous(body_cavity/2).
:- discontiguous(articulates_with/2).
:- discontiguous(adjacent_to/2).
:- discontiguous(tissue_type/2).
:- discontiguous(cell_type/2).
:- discontiguous(primary_function/2).
:- discontiguous(secretes/2).
:- discontiguous(muscle_action/2).
:- discontiguous(muscle_origin/2).
:- discontiguous(muscle_insertion/2).
:- discontiguous(mass_g/2).
:- discontiguous(length_cm/2).
:- discontiguous(width_cm/2).
:- discontiguous(mass_range_g/3).
:- discontiguous(length_range_cm/3).
:- discontiguous(chamber_count/2).
:- discontiguous(lobe_count/2).
:- discontiguous(bone_count/2).
:- discontiguous(vertebra_count/2).
:- discontiguous(blood_supply/2).
:- discontiguous(innervation/2).
:- discontiguous(drains_into/2).
:- discontiguous(bone_type/2).
:- discontiguous(muscle_type/2).
:- discontiguous(joint_type/2).

% ============================================================
% LOAD THE SYSTEM FILES
% ============================================================
%
% Relative paths, resolved against the process working directory. Enkyklios
% consults each pack from inside its own directory, so these need no prefix
% -- exactly the convention zoology/animals.pl uses.

:- use_module('systems/skeletal.pl').
:- use_module('systems/muscular.pl').
:- use_module('systems/cardiovascular.pl').
:- use_module('systems/respiratory.pl').
:- use_module('systems/digestive.pl').
:- use_module('systems/nervous.pl').

% ============================================================
% THE BODY SYSTEMS
% ============================================================

body_system(skeletal_system).
body_system(muscular_system).
body_system(cardiovascular_system).
body_system(respiratory_system).
body_system(digestive_system).
body_system(nervous_system).

% ============================================================
% CATEGORY ROLL-UP
% ============================================================
%
% One predicate that holds of every named thing in the pack, so a caller can
% enumerate the subjects without knowing which kinds exist. The zoology
% equivalent is `animal/1`.

structure(X) :- organ(X).
structure(X) :- bone(X).
structure(X) :- muscle(X).
structure(X) :- gland(X).
structure(X) :- nerve(X).
structure(X) :- vessel(X).

% ============================================================
% MEREOLOGY -- the relation that makes anatomy not-a-taxonomy
% ============================================================
%
% `subpart_of/2` is stated for immediate containment only (mitral_valve ->
% heart). `within/2` closes it transitively so "is the mitral valve in the
% cardiovascular system?" is answerable without every intermediate fact
% being written out.
%
% Terminates because the stated relation is a DAG: every subpart_of edge
% runs from a smaller structure to a strictly larger one, and no structure
% is ever its own ancestor. That is a property of the DATA, not something
% Prolog checks -- add a cycle and this loops. The inference budget in
% prolog.rs is the backstop, but the invariant to preserve is acyclicity.

within(X, Y) :- subpart_of(X, Y).
within(X, Y) :- subpart_of(X, Z), within(Z, Y).

% A structure belongs to the system its container belongs to.
belongs_to_system(X, System) :- part_of(X, System).
belongs_to_system(X, System) :- within(X, Y), part_of(Y, System).

% ============================================================
% UNIVERSAL PROPERTIES
% ============================================================
%
% Stated of CATEGORIES, and only what holds of every member -- the same
% discipline the engine's own property tables follow. "Can be transplanted"
% is NOT here, because it is not true of every organ.

living_tissue(X) :- structure(X).
requires_blood_supply(X) :- organ(X).
requires_blood_supply(X) :- muscle(X).

contains_bone_marrow(X) :- bone(X), bone_type(X, long_bone).

% ============================================================
% QUERY HELPERS
% ============================================================

organ_of_system(Organ, System) :- organ(Organ), part_of(Organ, System).

long_bone(B) :- bone(B), bone_type(B, long_bone).
flat_bone(B) :- bone(B), bone_type(B, flat_bone).

skeletal_muscle(M) :- muscle(M), muscle_type(M, skeletal).

% Keyed on TISSUE, not on `muscle/1`. The pack's smooth-muscle structures are
% the stomach, the oesophagus and the intestines -- organs whose tissue is
% smooth muscle, not entries in the muscle list. Written the parallel way to
% `skeletal_muscle/1` above, this had no solutions at all: a rule that can
% never succeed advertises a question the pack cannot answer, which is worse
% than not offering it. Found by sweeping every arity-1 predicate for its
% solution count (`examples/probe_unbounded.rs`) -- worth doing for a new pack,
% since a zero there is invisible from the Prolog side.
has_smooth_muscle(X) :- tissue_type(X, smooth_muscle).

% A structure there are two of. Stated as a fact per structure rather than
% inferred, because the exceptions are not derivable from anything else here.
bilateral(X) :- paired_structure(X).

% ============================================================
% END OF FILE
% ============================================================

% animals.pl
% Master loader for the animal knowledge base system
% Scryer Prolog compatible version

% ============================================================
% MULTIFILE DECLARATIONS -- MUST COME BEFORE THE LOADER BELOW
% ============================================================
%
% This is the fix for "Warning: overwriting X/N because the
% clauses are discontiguous" followed by data loss: that warning
% means each newly-loaded species file's clauses for a shared
% predicate (common_name/2, weight_kg/2, ...) were REPLACING the
% previous file's clauses rather than adding to them, so only the
% last-loaded file's facts survived.
%
% discontiguous/1 (what was declared here before) is the wrong
% directive for this -- it only silences a warning about clause
% order *within one file*. The directive that makes a predicate's
% clauses accumulate across *separate* files is multifile/1, and
% it must be seen by the loader BEFORE the first file defining
% that predicate is loaded -- declaring it after the fact (as the
% previous version of this file did, in a block placed below all
% the use_module calls) is too late to prevent the overwriting
% that already happened during loading.
%
% The list below is assembled from every predicate name visible
% either in main.pl's format calls or in the "overwriting ..."
% warnings you've hit so far. It is very likely NOT complete --
% with ~20 species files I haven't seen, more shared predicate
% names will surface as loading gets further. If you see a new
% "overwriting Foo/N" warning, add ':- multifile(Foo/N).' here
% (in this block, before the use_module calls) and rerun; that's
% expected iteration, not a sign something else is wrong.

% Taxonomy / identity:
:- multifile(common_name/2).
:- multifile(scientific_name/2).
:- multifile(taxon/2).
:- multifile(family_name/2).
:- multifile(subfamily_name/2).
:- multifile(genus_name/2).
:- multifile(species_name/2).
:- multifile(class_name/2).
:- multifile(order_name/2).
% Distribution:
:- multifile(continent/2).
:- multifile(country/2).
:- multifile(ocean/2).
% Habitat / diet:
:- multifile(habitat_type/2).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(daily_food_kg/2).
% Physical characteristics:
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(height_m/2).
:- multifile(length_m/2).
:- multifile(wingspan_m/2).
:- multifile(tail_length_m/2).
% Life history:
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_female/2).
:- multifile(lifespan_years_male/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
% Behavior:
:- multifile(social_structure/2).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(communication/2).
% Conservation / human interaction:
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
% Arachnid/venom-specific:
:- multifile(web_type/2).
:- multifile(venomous/2).
:- multifile(venom_risk_to_humans/2).
% Appearance:
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
% Locomotion / flight:
:- multifile(speed_kmh/2).
:- multifile(can_fly/2).
:- multifile(flightless/2).
:- multifile(cannot_fly/1).
:- multifile(migratory/2).
% Cross-reference / relationship helpers seen across species files:
:- multifile(same_order/2).
:- multifile(closely_related/2).
:- multifile(not_same_family/2).
:- multifile(same_taxon_rank/3).
:- multifile(same_family/2).
:- multifile(same_genus/2).
:- multifile(species_of/2).
:- multifile(family_of/2).
:- multifile(genus_of/2).
:- multifile(order_of/2).
:- multifile(is_family/1).
:- multifile(is_genus/1).
:- multifile(is_species/1).
:- multifile(is_order/1).
:- multifile(wild_animal/1).
:- multifile(not_domesticated/1).
:- multifile(potentially_dangerous_to_humans/1).
% Per-class membership facts (mammal(lion)., bird(eagle)., etc.):
:- multifile(mammal/1).
:- multifile(bird/1).
:- multifile(reptile/1).
:- multifile(amphibian/1).
:- multifile(fish/1).
:- multifile(insect/1).
:- multifile(arachnid/1).

% Also keep discontiguous for the same predicates: multifile
% permits clauses to span files, but within any one file that
% itself scatters a predicate's clauses in more than one block,
% discontiguous is still what silences the ordering warning.
:- discontiguous(common_name/2).
:- discontiguous(scientific_name/2).
:- discontiguous(taxon/2).
:- discontiguous(family_name/2).
:- discontiguous(subfamily_name/2).
:- discontiguous(genus_name/2).
:- discontiguous(species_name/2).
:- discontiguous(class_name/2).
:- discontiguous(order_name/2).
:- discontiguous(continent/2).
:- discontiguous(country/2).
:- discontiguous(ocean/2).
:- discontiguous(habitat_type/2).
:- discontiguous(diet_type/2).
:- discontiguous(diet_item/2).
:- discontiguous(diet_description/2).
:- discontiguous(daily_food_kg/2).
:- discontiguous(weight_kg/2).
:- discontiguous(weight_range_kg/3).
:- discontiguous(height_m/2).
:- discontiguous(length_m/2).
:- discontiguous(wingspan_m/2).
:- discontiguous(tail_length_m/2).
:- discontiguous(lifespan_years/2).
:- discontiguous(lifespan_years_female/2).
:- discontiguous(lifespan_years_male/2).
:- discontiguous(gestation_days/2).
:- discontiguous(offspring_count_range/3).
:- discontiguous(clutch_size_range/3).
:- discontiguous(offspring_unit/2).
:- discontiguous(birth_weight_kg/2).
:- discontiguous(social_structure/2).
:- discontiguous(activity_pattern/2).
:- discontiguous(sleep_hours/2).
:- discontiguous(communication/2).
:- discontiguous(conservation_status/2).
:- discontiguous(conservation_authority/2).
:- discontiguous(threats/2).
:- discontiguous(wild/1).
:- discontiguous(domesticated/2).
:- discontiguous(domestication_status/2).
:- discontiguous(normally_avoids_humans/2).
:- discontiguous(dangerous_to_humans/2).
:- discontiguous(dangerous_when_threatened/2).
:- discontiguous(human_interaction_risk/2).
:- discontiguous(friendly_to_humans/2).
:- discontiguous(web_type/2).
:- discontiguous(venomous/2).
:- discontiguous(venom_risk_to_humans/2).
:- discontiguous(color_variation/2).
:- discontiguous(distinctive_marking/2).
:- discontiguous(unique_trait/2).
:- discontiguous(speed_kmh/2).
:- discontiguous(can_fly/2).
:- discontiguous(flightless/2).
:- discontiguous(cannot_fly/1).
:- discontiguous(migratory/2).
:- discontiguous(same_order/2).
:- discontiguous(closely_related/2).
:- discontiguous(not_same_family/2).
:- discontiguous(same_taxon_rank/3).
:- discontiguous(same_family/2).
:- discontiguous(same_genus/2).
:- discontiguous(species_of/2).
:- discontiguous(family_of/2).
:- discontiguous(genus_of/2).
:- discontiguous(order_of/2).
:- discontiguous(is_family/1).
:- discontiguous(is_genus/1).
:- discontiguous(is_species/1).
:- discontiguous(is_order/1).
:- discontiguous(wild_animal/1).
:- discontiguous(not_domesticated/1).
:- discontiguous(potentially_dangerous_to_humans/1).
:- discontiguous(mammal/1).
:- discontiguous(bird/1).
:- discontiguous(reptile/1).
:- discontiguous(amphibian/1).
:- discontiguous(fish/1).
:- discontiguous(insect/1).
:- discontiguous(arachnid/1).

% ============================================================
% FILE LOADER
% ============================================================
%
% use_module/1 is the only file-loading directive Scryer accepts
% inside a source file. consult/1 and the ['file.pl'] bracket
% shorthand only work as *queries* typed at the ?- prompt -- used
% as a ':- Directive.' clause inside a loaded file, Scryer rejects
% them with domain_error(directive, consult/1).
%
% Paths below are relative to the process's current working
% directory (Scryer resolves use_module/1 against CWD, not
% against the location of the file containing the directive).
% Run scryer-prolog from the zoology/ directory itself (the one
% containing this file and the species folders below) for these
% to resolve with no directory prefix.

:- use_module('mammals/canidae.pl').
:- use_module('mammals/felidae.pl').
:- use_module('mammals/elephantidae.pl').
:- use_module('mammals/hominidae.pl').
:- use_module('mammals/cetacea.pl').
:- use_module('mammals/ursidae.pl').
:- use_module('mammals/bovidae.pl').
:- use_module('mammals/macropodidae.pl').

:- use_module('birds/accipitridae.pl').
:- use_module('birds/spheniscidae.pl').
:- use_module('birds/psittacidae.pl').

:- use_module('reptiles/crocodylidae.pl').
:- use_module('reptiles/pythonidae.pl').

:- use_module('amphibians/ranidae.pl').

:- use_module('fish/lamnidae.pl').
:- use_module('fish/salmonidae.pl').

:- use_module('insects/formicidae.pl').
:- use_module('insects/apidae.pl').

:- use_module('arachnids/araneidae.pl').

% ============================================================
% CORE CLASSIFICATION SYSTEM
% ============================================================

animal(X) :- vertebrate(X).
animal(X) :- invertebrate(X).

% Vertebrate groups
vertebrate(X) :- mammal(X).
vertebrate(X) :- bird(X).
vertebrate(X) :- reptile(X).
vertebrate(X) :- amphibian(X).
vertebrate(X) :- fish(X).

% Invertebrate groups
invertebrate(X) :- insect(X).
invertebrate(X) :- arachnid(X).

% ============================================================
% UNIVERSAL PROPERTIES
% ============================================================

needs_water(X) :- animal(X).
needs_food(X) :- animal(X).
needs_oxygen(X) :- animal(X).

breathes_air(X) :- mammal(X).
breathes_air(X) :- bird(X).
breathes_air(X) :- reptile(X).
breathes_air(X) :- amphibian(X).
breathes_air(X) :- insect(X).
breathes_air(X) :- arachnid(X).

breathes_water(X) :- fish(X).

lays_eggs(X) :- bird(X).
lays_eggs(X) :- reptile(X).
lays_eggs(X) :- amphibian(X).
lays_eggs(X) :- fish(X).
lays_eggs(X) :- insect(X).
lays_eggs(X) :- arachnid(X).

gives_live_birth(X) :- mammal(X).

warm_blooded(X) :- mammal(X).
warm_blooded(X) :- bird(X).

cold_blooded(X) :- reptile(X).
cold_blooded(X) :- amphibian(X).
cold_blooded(X) :- fish(X).
cold_blooded(X) :- insect(X).
cold_blooded(X) :- arachnid(X).

% ============================================================
% QUERY HELPERS
% ============================================================

carnivore(Animal) :- animal(Animal), diet_type(Animal, carnivore).
herbivore(Animal) :- animal(Animal), diet_type(Animal, herbivore).
omnivore(Animal) :- animal(Animal), diet_type(Animal, omnivore).

dangerous_animal(Animal) :- animal(Animal), dangerous_to_humans(Animal, true).
venomous_animal(Animal) :- animal(Animal), venomous(Animal, true).

flightless_animal(Animal) :-
    animal(Animal),
    (can_fly(Animal, false); flightless(Animal, true); cannot_fly(Animal)).

migratory_animal(Animal) :- animal(Animal), migratory(Animal, true).

% ============================================================
% END OF FILE
% ============================================================
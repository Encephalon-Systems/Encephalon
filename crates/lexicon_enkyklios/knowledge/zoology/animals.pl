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
% Introduced by the testudinidae/salamandridae/buthidae additions:
:- multifile(shell_shape/2).
:- multifile(burrowing_behavior/2).
:- multifile(skin_toxin/2).
% -- Auto-added: predicates used in 2+ species files at the
% same arity that had no multifile declaration at all (not
% just a missing arity variant) -- these were almost certainly
% silently overwriting with no warning shown, since Scryer only
% seems to warn when a predicate IS already discontiguous.
:- multifile(alternative_scientific_name/2).
:- multifile(birth_length_m/2).
:- multifile(birth_weight_range_kg/3).
:- multifile(brain_weight_kg/2).
:- multifile(breath_hold_max_min/2).
:- multifile(breath_hold_min/2).
:- multifile(calving_interval_years/2).
:- multifile(colony_size_max/2).
:- multifile(communication_function/3).
:- multifile(conservation_status_applicable/1).
:- multifile(daily_food_kg_max/2).
:- multifile(daily_food_percent_body_weight/2).
:- multifile(daily_water_liters/2).
:- multifile(dangerous_when_cornered/2).
:- multifile(dangerous_when_wounded/2).
:- multifile(dive_depth_max_m/2).
:- multifile(elevation_max_m/2).
:- multifile(fledging_days/2).
:- multifile(height_range_m/3).
:- multifile(hunting_method/2).
:- multifile(incubation_days/2).
:- multifile(incubation_days_range/3).
:- multifile(is_subfamily/1).
:- multifile(jump_distance_m/2).
:- multifile(jump_height_m/2).
:- multifile(length_m_female/2).
:- multifile(length_m_male/2).
:- multifile(length_m_max/2).
:- multifile(length_mm/2).
:- multifile(length_range_m/3).
:- multifile(length_range_mm/3).
:- multifile(lifespan_years_max/2).
:- multifile(lifespan_years_queen/2).
:- multifile(lifespan_years_queen_max/2).
:- multifile(lifespan_years_wild/2).
:- multifile(migration_distance_km/2).
:- multifile(migratory/1).
:- multifile(nest_type/2).
:- multifile(not_same_genus/2).
:- multifile(not_same_subfamily/2).
:- multifile(offspring_count_queen_daily/2).
:- multifile(offspring_count_queen_daily_range/3).
:- multifile(plumage_color/2).
:- multifile(population_size/2).
:- multifile(population_size_range/3).
:- multifile(population_trend/2).
:- multifile(preferred_depth_m/2).
:- multifile(preferred_depth_range_m/3).
:- multifile(requires_wild_animal_caution/1).
:- multifile(same_subfamily/2).
:- multifile(senses/2).
:- multifile(sexual_maturity_years/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_caste/2).
:- multifile(speed_kmh_cruise/2).
:- multifile(speed_kmh_max/2).
:- multifile(swim_ability/1).
:- multifile(swim_distance_km/2).
:- multifile(swim_speed_kmh/2).
:- multifile(taxon_parent/2).
:- multifile(taxon_rank/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(territory_size_sqkm/2).
:- multifile(tooth_count/2).
:- multifile(typical_colony_size_range/3).
:- multifile(typical_group_size_range/3).
:- multifile(typical_herd_size_range/3).
:- multifile(vocalization/2).
:- multifile(vocalization_description/2).
:- multifile(weaning_age_months/2).
:- multifile(weight_kg_female/2).
:- multifile(weight_kg_male/2).
:- multifile(weight_kg_max/2).
:- multifile(weight_range_kg_female/3).
:- multifile(weight_range_kg_male/3).
% Newly surfaced by this run's warnings. Note the arities: three of
% these are arity 1 here, but canidae.pl defines the *same names*
% at arity 2 (weight_is_highly_breed_dependent/2, human_bond/2,
% territorial/2). Those are different predicates as far as Prolog
% is concerned -- multifile is arity-specific, so this doesn't fix
% a clash between the two shapes, it just means some other file(s)
% are independently colliding with each other at arity 1. Worth
% grepping for these names to confirm that's intentional (a
% leaner flag-style fact elsewhere) rather than an accidental
% second definition that should really be arity 2 to match
% canidae.pl's style.
:- multifile(weight_is_highly_breed_dependent/1).
:- multifile(relationship_to_humans/2).
:- multifile(human_bond/1).
:- multifile(territorial/1).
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
:- discontiguous(shell_shape/2).
:- discontiguous(burrowing_behavior/2).
:- discontiguous(skin_toxin/2).
:- discontiguous(alternative_scientific_name/2).
:- discontiguous(birth_length_m/2).
:- discontiguous(birth_weight_range_kg/3).
:- discontiguous(brain_weight_kg/2).
:- discontiguous(breath_hold_max_min/2).
:- discontiguous(breath_hold_min/2).
:- discontiguous(calving_interval_years/2).
:- discontiguous(colony_size_max/2).
:- discontiguous(communication_function/3).
:- discontiguous(conservation_status_applicable/1).
:- discontiguous(daily_food_kg_max/2).
:- discontiguous(daily_food_percent_body_weight/2).
:- discontiguous(daily_water_liters/2).
:- discontiguous(dangerous_when_cornered/2).
:- discontiguous(dangerous_when_wounded/2).
:- discontiguous(dive_depth_max_m/2).
:- discontiguous(elevation_max_m/2).
:- discontiguous(fledging_days/2).
:- discontiguous(height_range_m/3).
:- discontiguous(hunting_method/2).
:- discontiguous(incubation_days/2).
:- discontiguous(incubation_days_range/3).
:- discontiguous(is_subfamily/1).
:- discontiguous(jump_distance_m/2).
:- discontiguous(jump_height_m/2).
:- discontiguous(length_m_female/2).
:- discontiguous(length_m_male/2).
:- discontiguous(length_m_max/2).
:- discontiguous(length_mm/2).
:- discontiguous(length_range_m/3).
:- discontiguous(length_range_mm/3).
:- discontiguous(lifespan_years_max/2).
:- discontiguous(lifespan_years_queen/2).
:- discontiguous(lifespan_years_queen_max/2).
:- discontiguous(lifespan_years_wild/2).
:- discontiguous(migration_distance_km/2).
:- discontiguous(migratory/1).
:- discontiguous(nest_type/2).
:- discontiguous(not_same_genus/2).
:- discontiguous(not_same_subfamily/2).
:- discontiguous(offspring_count_queen_daily/2).
:- discontiguous(offspring_count_queen_daily_range/3).
:- discontiguous(plumage_color/2).
:- discontiguous(population_size/2).
:- discontiguous(population_size_range/3).
:- discontiguous(population_trend/2).
:- discontiguous(preferred_depth_m/2).
:- discontiguous(preferred_depth_range_m/3).
:- discontiguous(requires_wild_animal_caution/1).
:- discontiguous(same_subfamily/2).
:- discontiguous(senses/2).
:- discontiguous(sexual_maturity_years/2).
:- discontiguous(sexual_maturity_years_female/2).
:- discontiguous(sexual_maturity_years_male/2).
:- discontiguous(social_caste/2).
:- discontiguous(speed_kmh_cruise/2).
:- discontiguous(speed_kmh_max/2).
:- discontiguous(swim_ability/1).
:- discontiguous(swim_distance_km/2).
:- discontiguous(swim_speed_kmh/2).
:- discontiguous(taxon_parent/2).
:- discontiguous(taxon_rank/2).
:- discontiguous(territory_size_range_sqkm/3).
:- discontiguous(territory_size_sqkm/2).
:- discontiguous(tooth_count/2).
:- discontiguous(typical_colony_size_range/3).
:- discontiguous(typical_group_size_range/3).
:- discontiguous(typical_herd_size_range/3).
:- discontiguous(vocalization/2).
:- discontiguous(vocalization_description/2).
:- discontiguous(weaning_age_months/2).
:- discontiguous(weight_kg_female/2).
:- discontiguous(weight_kg_male/2).
:- discontiguous(weight_kg_max/2).
:- discontiguous(weight_range_kg_female/3).
:- discontiguous(weight_range_kg_male/3).
:- discontiguous(weight_is_highly_breed_dependent/1).
:- discontiguous(relationship_to_humans/2).
:- discontiguous(human_bond/1).
:- discontiguous(territorial/1).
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
:- use_module('reptiles/testudinidae.pl').

:- use_module('amphibians/ranidae.pl').
:- use_module('amphibians/salamandridae.pl').

:- use_module('fish/lamnidae.pl').
:- use_module('fish/salmonidae.pl').

:- use_module('insects/formicidae.pl').
:- use_module('insects/apidae.pl').

:- use_module('arachnids/araneidae.pl').
:- use_module('arachnids/buthidae.pl').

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
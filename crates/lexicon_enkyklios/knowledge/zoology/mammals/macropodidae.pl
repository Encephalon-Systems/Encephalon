% mammals/macropodidae.pl
%
% Macropodidae knowledge base - Kangaroos, Wallabies, and Kin
% Purpose:
%   Structured zoological facts for Lexicon Grammaticae.
%
% Design principles:
%   - Keep taxonomic ranks explicit.
%   - Prefer structured values over descriptive strings.
%   - Separate factual properties from prose descriptions.
%   - Use relationships instead of embedding relationships in sentences.
%   - Avoid unsupported universal claims.

% ============================================================
% MULTIFILE DECLARATIONS
% ============================================================

:- multifile(taxon_rank/2).
:- multifile(taxon_parent/2).
:- multifile(common_name/2).
:- multifile(scientific_name/2).
:- multifile(taxon/2).
:- multifile(family_name/2).
:- multifile(subfamily_name/2).
:- multifile(genus_name/2).
:- multifile(species_name/2).
:- multifile(class_name/2).
:- multifile(order_name/2).
:- multifile(continent/2).
:- multifile(habitat_type/2).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(daily_food_kg/2).
:- multifile(daily_food_g_range/3).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_male/2).
:- multifile(weight_kg_female/2).
:- multifile(height_m/2).
:- multifile(length_m/2).
:- multifile(tail_length_m/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_wild/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(joey_in_pouch_months/2).
:- multifile(weaning_age_months/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_structure/2).
:- multifile(typical_mob_size_range/3).
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(marsupial/1).
:- multifile(embryonic_diapause/1).
:- multifile(pouch_orientation/2).
:- multifile(communication/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_size/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh/2).
:- multifile(jump_distance_m/2).
:- multifile(jump_height_m/2).
:- multifile(climb_ability/1).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(mammal/1).
:- multifile(same_family/2).
:- multifile(same_subfamily/2).
:- multifile(same_genus/2).
:- multifile(closely_related/2).
:- multifile(not_same_genus/2).
:- multifile(same_taxon_rank/3).
:- multifile(species_of/2).
:- multifile(family_of/2).
:- multifile(genus_of/2).
:- multifile(is_family/1).
:- multifile(is_subfamily/1).
:- multifile(is_genus/1).
:- multifile(is_species/1).
:- multifile(wild_animal/1).
:- multifile(not_domesticated/1).
:- multifile(potentially_dangerous_to_humans/1).
:- multifile(requires_wild_animal_caution/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(macropodidae, family).
taxon_rank(macropodinae, subfamily).
taxon_rank(macropus, genus).
taxon_rank(phascolarctos, genus).

taxon_rank(macropus_rufus, species).
taxon_rank(phascolarctos_cinereus, species).

taxon_parent(macropodinae, macropodidae).
taxon_parent(macropus, macropodinae).
taxon_parent(phascolarctos, macropodinae).

taxon_parent(macropus_rufus, macropus).
taxon_parent(phascolarctos_cinereus, phascolarctos).

% ============================================================
% RED KANGAROO
% ============================================================

mammal(kangaroo).

common_name(kangaroo, 'Red Kangaroo').
scientific_name(kangaroo, 'Macropus rufus').

taxon(kangaroo, macropodidae).
taxon(kangaroo, macropodinae).
taxon(kangaroo, macropus).
taxon(kangaroo, macropus_rufus).

family_name(kangaroo, 'Macropodidae').
subfamily_name(kangaroo, 'Macropodinae').
genus_name(kangaroo, 'Macropus').
species_name(kangaroo, 'Macropus rufus').

% --- Classification ---

class_name(kangaroo, 'Mammalia').
order_name(kangaroo, 'Diprotodontia').

% --- Distribution ---

continent(kangaroo, 'Australia').

% --- Habitat ---

habitat_type(kangaroo, 'Arid_grassland').
habitat_type(kangaroo, 'Desert').
habitat_type(kangaroo, 'Savanna').

% --- Diet ---

diet_type(kangaroo, herbivore).

diet_item(kangaroo, grass).
diet_item(kangaroo, leaf).
diet_item(kangaroo, shrub).

diet_description(
    kangaroo,
    'Herbivore grazing on grasses and browsing shrubs.'
).

daily_food_kg(kangaroo, 2).

% --- Physical characteristics ---

weight_kg(kangaroo, 85).
weight_range_kg(kangaroo, 50, 100).

weight_kg_male(kangaroo, 85).
weight_kg_female(kangaroo, 35).

height_m(kangaroo, 1.5).  % Standing
length_m(kangaroo, 2.0).  % Including tail
tail_length_m(kangaroo, 1.0).

% --- Life history ---

lifespan_years(kangaroo, 20).

gestation_days(kangaroo, 33).

offspring_count_range(kangaroo, 1, 1).
offspring_unit(kangaroo, joey).

birth_weight_kg(kangaroo, 0.0008).  % 0.8 grams

joey_in_pouch_months(kangaroo, 8).

weaning_age_months(kangaroo, 12).

sexual_maturity_years_female(kangaroo, 2).
sexual_maturity_years_male(kangaroo, 3).

% --- Social behavior ---

social_structure(kangaroo, mob).

typical_mob_size_range(kangaroo, 10, 100).

activity_pattern(kangaroo, crepuscular_nocturnal).
sleep_hours(kangaroo, 6).

% --- Reproduction ---

marsupial(kangaroo, true).
embryonic_diapause(kangaroo, true).

% --- Conservation ---

conservation_status(kangaroo, 'LC').
conservation_authority(kangaroo, 'IUCN').

population_size(kangaroo, millions).
population_trend(kangaroo, stable).

threats(kangaroo, hunting).
threats(kangaroo, drought).

% --- Behavior toward humans ---

wild(kangaroo).
domesticated(kangaroo, false).

normally_avoids_humans(kangaroo, true).
dangerous_to_humans(kangaroo, true).
dangerous_when_threatened(kangaroo, true).

human_interaction_risk(kangaroo, moderate).

friendly_to_humans(kangaroo, false).

% Kangaroos can be dangerous when threatened, especially males.

% --- Locomotion ---

speed_kmh(kangaroo, 70).
jump_distance_m(kangaroo, 9).
jump_height_m(kangaroo, 3).

% --- Communication ---

communication(kangaroo, foot_thumping).
communication(kangaroo, vocalization).

% --- Color variation ---

color_variation(kangaroo, reddish_brown_male).
color_variation(kangaroo, blue_gray_female).

distinctive_marking(kangaroo, large_muscular_tail).
distinctive_marking(kangaroo, powerful_hind_legs).

% --- Unique traits ---

unique_trait(
    kangaroo,
    'Marsupial - carries developing young in a pouch.'
).

unique_trait(
    kangaroo,
    'Can jump up to 9 meters in a single leap.'
).

unique_trait(
    kangaroo,
    'Can go extended periods without water.'
).

unique_trait(
    kangaroo,
    'Embryonic diapause - can pause pregnancy during drought.'
).

unique_trait(
    kangaroo,
    'Uses tail as a fifth limb for support.'
).

% ============================================================
% KOALA
% ============================================================

mammal(koala).

common_name(koala, 'Koala').
scientific_name(koala, 'Phascolarctos cinereus').

taxon(koala, macropodidae).
taxon(koala, macropodinae).
taxon(koala, phascolarctos).
taxon(koala, phascolarctos_cinereus).

family_name(koala, 'Macropodidae').
subfamily_name(koala, 'Macropodinae').
genus_name(koala, 'Phascolarctos').
species_name(koala, 'Phascolarctos cinereus').

% --- Classification ---

class_name(koala, 'Mammalia').
order_name(koala, 'Diprotodontia').

% --- Distribution ---

continent(koala, 'Australia').

% --- Habitat ---

habitat_type(koala, 'Eucalyptus_forest').
habitat_type(koala, 'Woodland').

% --- Diet ---

diet_type(koala, herbivore).

diet_item(koala, eucalyptus_leaf).

diet_description(
    koala,
    'Specialist herbivore feeding almost exclusively on eucalyptus leaves.'
).

daily_food_kg(koala, 0.7).
daily_food_g_range(koala, 500, 800).

% --- Physical characteristics ---

weight_kg(koala, 12).
weight_range_kg(koala, 8, 15).

weight_kg_male(koala, 12).
weight_kg_female(koala, 9).

height_m(koala, 0.8).
length_m(koala, 0.8).

% --- Life history ---

lifespan_years(koala, 15).
lifespan_years_wild(koala, 12).

gestation_days(koala, 35).

offspring_count_range(koala, 1, 1).
offspring_unit(koala, joey).

birth_weight_kg(koala, 0.0005).  % 0.5 grams

joey_in_pouch_months(koala, 6).

weaning_age_months(koala, 12).

sexual_maturity_years_female(koala, 2).
sexual_maturity_years_male(koala, 3).

% --- Social behavior ---

social_structure(koala, solitary).

territory_size_sqkm(koala, 2).
territory_size_range_sqkm(koala, 1, 3).

activity_pattern(koala, nocturnal).
sleep_hours(koala, 20).

% --- Reproduction ---

marsupial(koala, true).
pouch_orientation(koala, backwards_facing).

% --- Conservation ---

conservation_status(koala, 'EN').
conservation_authority(koala, 'IUCN').

population_size(koala, 65000).
population_size_range(koala, 50000, 80000).
population_trend(koala, decreasing).

threats(koala, bushfires).
threats(koala, habitat_loss).
threats(koala, disease).
threats(koala, climate_change).

% --- Behavior toward humans ---

wild(koala).
domesticated(koala, false).

normally_avoids_humans(koala, true).
human_interaction_risk(koala, low).
dangerous_to_humans(koala, false).
friendly_to_humans(koala, false).

% --- Locomotion ---

speed_kmh(koala, 0.1).
climb_ability(koala, true).

% --- Communication ---

communication(koala, vocalization).
communication(koala, scent_marking).

% --- Color variation ---

color_variation(koala, gray).
color_variation(koala, white_below).

distinctive_marking(koala, large_fluffy_ears).
distinctive_marking(koala, large_nose).

% --- Unique traits ---

unique_trait(
    koala,
    'Marsupial - carries developing young in a pouch.'
).

unique_trait(
    koala,
    'Sleeps up to 20 hours per day due to low-nutrient diet.'
).

unique_trait(
    koala,
    'Fingerprints remarkably similar to human fingerprints.'
).

unique_trait(
    koala,
    'Specialized digestion allows processing of toxic eucalyptus leaves.'
).

unique_trait(
    koala,
    'Backward-facing pouch prevents accumulation of debris while climbing.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(kangaroo, koala).
same_family(kangaroo, wallaby).

same_subfamily(kangaroo, koala).
same_subfamily(kangaroo, wallaby).

closely_related(kangaroo, wallaby).

not_same_genus(kangaroo, koala).

% ============================================================
% GENERAL TAXONOMIC RULES
% ============================================================

same_taxon_rank(X, Y, Rank) :-
    taxon(X, TaxonX),
    taxon(Y, TaxonY),
    TaxonX = TaxonY,
    taxon_rank(TaxonX, Rank).

same_family(X, Y) :-
    taxon(X, Family),
    taxon(Y, Family),
    taxon_rank(Family, family).

same_subfamily(X, Y) :-
    taxon(X, Subfamily),
    taxon(Y, Subfamily),
    taxon_rank(Subfamily, subfamily).

same_genus(X, Y) :-
    taxon(X, Genus),
    taxon(Y, Genus),
    taxon_rank(Genus, genus).

species_of(X, Species) :-
    taxon(X, Species),
    taxon_rank(Species, species).

family_of(X, Family) :-
    taxon(X, Family),
    taxon_rank(Family, family).

genus_of(X, Genus) :-
    taxon(X, Genus),
    taxon_rank(Genus, genus).

% ============================================================
% FACTUAL VALIDATION HELPERS
% ============================================================

is_family(X) :-
    taxon_rank(X, family).

is_subfamily(X) :-
    taxon_rank(X, subfamily).

is_genus(X) :-
    taxon_rank(X, genus).

is_species(X) :-
    taxon_rank(X, species).

% ============================================================
% HUMAN-SAFETY INTERPRETATION HELPERS
% ============================================================

wild_animal(X) :-
    wild(X).

not_domesticated(X) :-
    domesticated(X, false).

potentially_dangerous_to_humans(kangaroo).

requires_wild_animal_caution(kangaroo).

% ============================================================
% END OF FILE
% ============================================================
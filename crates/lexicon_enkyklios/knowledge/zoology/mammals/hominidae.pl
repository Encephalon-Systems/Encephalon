% mammals/hominidae.pl
%
% Hominidae knowledge base - Great Apes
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
:- multifile(country/2).
:- multifile(habitat_type/2).
:- multifile(elevation_max_m/2).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(daily_food_kg/2).
:- multifile(daily_food_kg_max/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_male/2).
:- multifile(weight_kg_female/2).
:- multifile(height_m/2).
:- multifile(arm_span_m/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_wild/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(birth_weight_range_kg/3).
:- multifile(weaning_age_months/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_structure/2).
:- multifile(typical_group_size_range/3).
:- multifile(typical_troop_size_range/3).
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(communication/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_size/2).
:- multifile(population_size_range/3).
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
:- multifile(locomotion_method/2).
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

taxon_rank(hominidae, family).
taxon_rank(homininae, subfamily).
taxon_rank(gorilla, genus).
taxon_rank(pan, genus).
taxon_rank(pongo, genus).
taxon_rank(homo, genus).

taxon_rank(gorilla_gorilla, species).
taxon_rank(pan_troglodytes, species).
taxon_rank(pan_paniscus, species).
taxon_rank(pongo_pygmaeus, species).
taxon_rank(homo_sapiens, species).

taxon_parent(homininae, hominidae).
taxon_parent(gorilla, homininae).
taxon_parent(pan, homininae).
taxon_parent(pongo, homininae).
taxon_parent(homo, homininae).

taxon_parent(gorilla_gorilla, gorilla).
taxon_parent(pan_troglodytes, pan).
taxon_parent(pan_paniscus, pan).
taxon_parent(pongo_pygmaeus, pongo).
taxon_parent(homo_sapiens, homo).

% ============================================================
% GORILLA
% ============================================================

mammal(gorilla).

common_name(gorilla, 'Gorilla').
scientific_name(gorilla, 'Gorilla gorilla').

taxon(gorilla, hominidae).
taxon(gorilla, homininae).
taxon(gorilla, gorilla).
taxon(gorilla, gorilla_gorilla).

family_name(gorilla, 'Hominidae').
subfamily_name(gorilla, 'Homininae').
genus_name(gorilla, 'Gorilla').
species_name(gorilla, 'Gorilla gorilla').

% --- Classification ---

class_name(gorilla, 'Mammalia').
order_name(gorilla, 'Primates').

% --- Distribution ---

continent(gorilla, 'Africa').

country(gorilla, 'Cameroon').
country(gorilla, 'Central African Republic').
country(gorilla, 'Congo').
country(gorilla, 'Uganda').
country(gorilla, 'Rwanda').

% --- Habitat ---

habitat_type(gorilla, 'Tropical_rainforest').
habitat_type(gorilla, 'Montane_forest').
habitat_type(gorilla, 'Bamboo_forest').

elevation_max_m(gorilla, 4000).

% --- Diet ---

diet_type(gorilla, herbivore).

diet_item(gorilla, leaf).
diet_item(gorilla, stem).
diet_item(gorilla, bamboo_shoot).
diet_item(gorilla, fruit).
diet_item(gorilla, insect).

diet_description(
    gorilla,
    'Primarily herbivorous, consuming leaves, stems, bamboo shoots, and fruit.'
).

daily_food_kg(gorilla, 18).
daily_food_kg_max(gorilla, 25).

% --- Physical characteristics ---

weight_kg(gorilla, 180).
weight_range_kg(gorilla, 140, 220).

weight_kg_male(gorilla, 180).
weight_range_kg_male(gorilla, 140, 220).

weight_kg_female(gorilla, 90).
weight_range_kg_female(gorilla, 70, 110).

height_m_male(gorilla, 1.8).
height_m_female(gorilla, 1.5).

arm_span_m(gorilla, 2.5).

% --- Life history ---

lifespan_years(gorilla, 40).
lifespan_years_wild(gorilla, 35).

gestation_days(gorilla, 255).

offspring_count_range(gorilla, 1, 1).
offspring_unit(gorilla, infant).

birth_weight_kg(gorilla, 2.5).
birth_weight_range_kg(gorilla, 2.0, 3.0).

weaning_age_months(gorilla, 36).

sexual_maturity_years_female(gorilla, 8).
sexual_maturity_years_male(gorilla, 12).

% --- Social behavior ---

social_structure(gorilla, family_troops).

typical_troop_size_range(gorilla, 5, 30).

territory_size_sqkm(gorilla, 20).
territory_size_range_sqkm(gorilla, 5, 40).

activity_pattern(gorilla, diurnal).
sleep_hours(gorilla, 13).

% --- Conservation ---

conservation_status(gorilla, 'EN').
conservation_authority(gorilla, 'IUCN').

population_size(gorilla, 100000).
population_trend(gorilla, decreasing).

threats(gorilla, habitat_loss).
threats(gorilla, poaching).
threats(gorilla, disease).
threats(gorilla, civil_unrest).

% --- Behavior toward humans ---

wild(gorilla).
domesticated(gorilla, false).

normally_avoids_humans(gorilla, true).
dangerous_to_humans(gorilla, true).
dangerous_when_threatened(gorilla, true).

human_interaction_risk(gorilla, moderate).

friendly_to_humans(gorilla, false).

% Gorillas are generally peaceful but can be dangerous when threatened.

% --- Locomotion ---

speed_kmh(gorilla, 40).
locomotion_method(gorilla, knuckle_walking).

% --- Communication ---

communication(gorilla, vocalization).
communication(gorilla, chest_beating).
communication(gorilla, facial_expression).
communication(gorilla, body_language).

% --- Color variation ---

color_variation(gorilla, black).
color_variation(gorilla, silver_back).

distinctive_marking(gorilla, silver_gray_back_male).
distinctive_marking(gorilla, large_nostrils).

% --- Unique traits ---

unique_trait(
    gorilla,
    'Largest living primate.'
).

unique_trait(
    gorilla,
    'Highly intelligent - uses tools and can learn sign language.'
).

unique_trait(
    gorilla,
    'Silverback male leads and protects the troop.'
).

unique_trait(
    gorilla,
    'Gentle and social nature despite their size.'
).

% ============================================================
% CHIMPANZEE
% ============================================================

mammal(chimpanzee).

common_name(chimpanzee, 'Chimpanzee').
scientific_name(chimpanzee, 'Pan troglodytes').

taxon(chimpanzee, hominidae).
taxon(chimpanzee, homininae).
taxon(chimpanzee, pan).
taxon(chimpanzee, pan_troglodytes).

family_name(chimpanzee, 'Hominidae').
subfamily_name(chimpanzee, 'Homininae').
genus_name(chimpanzee, 'Pan').
species_name(chimpanzee, 'Pan troglodytes').

% --- Classification ---

class_name(chimpanzee, 'Mammalia').
order_name(chimpanzee, 'Primates').

% --- Distribution ---

continent(chimpanzee, 'Africa').

country(chimpanzee, 'Tanzania').
country(chimpanzee, 'Uganda').
country(chimpanzee, 'Congo').
country(chimpanzee, 'Ivory Coast').

% --- Habitat ---

habitat_type(chimpanzee, 'Tropical_rainforest').
habitat_type(chimpanzee, 'Woodland').
habitat_type(chimpanzee, 'Savanna').

% --- Diet ---

diet_type(chimpanzee, omnivore).

diet_item(chimpanzee, fruit).
diet_item(chimpanzee, leaf).
diet_item(chimpanzee, seed).
diet_item(chimpanzee, nut).
diet_item(chimpanzee, insect).
diet_item(chimpanzee, small_mammal).
diet_item(chimpanzee, bird_egg).

diet_description(
    chimpanzee,
    'Omnivorous with a diet primarily of fruit, supplemented with leaves, insects, and occasional meat.'
).

daily_food_kg(chimpanzee, 3).

% --- Physical characteristics ---

weight_kg(chimpanzee, 60).
weight_range_kg(chimpanzee, 40, 80).

weight_kg_male(chimpanzee, 60).
weight_kg_female(chimpanzee, 40).

height_m(chimpanzee, 1.2).
arm_span_m(chimpanzee, 1.8).

% --- Life history ---

lifespan_years(chimpanzee, 40).
lifespan_years_wild(chimpanzee, 35).

gestation_days(chimpanzee, 240).

offspring_count_range(chimpanzee, 1, 1).
offspring_unit(chimpanzee, infant).

birth_weight_kg(chimpanzee, 1.9).

weaning_age_months(chimpanzee, 48).

sexual_maturity_years_female(chimpanzee, 11).
sexual_maturity_years_male(chimpanzee, 14).

% --- Social behavior ---

social_structure(chimpanzee, fission_fusion_society).

typical_group_size_range(chimpanzee, 15, 150).

activity_pattern(chimpanzee, diurnal).
sleep_hours(chimpanzee, 10).

% --- Conservation ---

conservation_status(chimpanzee, 'EN').
conservation_authority(chimpanzee, 'IUCN').

population_size(chimpanzee, 235000).
population_size_range(chimpanzee, 170000, 300000).
population_trend(chimpanzee, decreasing).

threats(chimpanzee, habitat_loss).
threats(chimpanzee, bushmeat_hunting).
threats(chimpanzee, disease).

% --- Behavior toward humans ---

wild(chimpanzee).
domesticated(chimpanzee, false).

normally_avoids_humans(chimpanzee, true).
dangerous_to_humans(chimpanzee, true).
dangerous_when_threatened(chimpanzee, true).

human_interaction_risk(chimpanzee, moderate).

friendly_to_humans(chimpanzee, false).

% Chimpanzees are wild animals and can be dangerous, especially males.

% --- Locomotion ---

speed_kmh(chimpanzee, 40).
locomotion_method(chimpanzee, knuckle_walking).

% --- Communication ---

communication(chimpanzee, vocalization).
communication(chimpanzee, facial_expression).
communication(chimpanzee, gesture).
communication(chimpanzee, grooming).

% --- Color variation ---

color_variation(chimpanzee, dark_brown_black).

distinctive_marking(chimpanzee, bare_face).
distinctive_marking(chimpanzee, long_arms).

% --- Unique traits ---

unique_trait(
    chimpanzee,
    'Closest living relative to humans (approximately 98.8% DNA similarity).'
).

unique_trait(
    chimpanzee,
    'Advanced tool use - creates tools for termite fishing.'
).

unique_trait(
    chimpanzee,
    'Can learn sign language and symbols.'
).

unique_trait(
    chimpanzee,
    'Complex social and political behavior.'
).

unique_trait(
    chimpanzee,
    'Self-awareness - recognizes self in mirrors.'
).

% ============================================================
% BONOBO
% ============================================================

mammal(bonobo).

common_name(bonobo, 'Bonobo').
scientific_name(bonobo, 'Pan paniscus').

taxon(bonobo, hominidae).
taxon(bonobo, homininae).
taxon(bonobo, pan).
taxon(bonobo, pan_paniscus).

family_name(bonobo, 'Hominidae').
subfamily_name(bonobo, 'Homininae').
genus_name(bonobo, 'Pan').
species_name(bonobo, 'Pan paniscus').

% --- Classification ---

class_name(bonobo, 'Mammalia').
order_name(bonobo, 'Primates').

% --- Distribution ---

continent(bonobo, 'Africa').
country(bonobo, 'Congo').

% --- Habitat ---

habitat_type(bonobo, 'Tropical_rainforest').

% --- Diet ---

diet_type(bonobo, omnivore).

diet_item(bonobo, fruit).
diet_item(bonobo, leaf).
diet_item(bonobo, seed).
diet_item(bonobo, insect).

diet_description(
    bonobo,
    'Omnivorous with a diet primarily of fruit and vegetation.'
).

% --- Physical characteristics ---

weight_kg(bonobo, 45).
weight_range_kg(bonobo, 30, 60).

weight_kg_male(bonobo, 45).
weight_kg_female(bonobo, 35).

height_m(bonobo, 1.1).

% --- Life history ---

lifespan_years(bonobo, 40).

gestation_days(bonobo, 240).

offspring_count_range(bonobo, 1, 1).
offspring_unit(bonobo, infant).

birth_weight_kg(bonobo, 1.5).

weaning_age_months(bonobo, 48).

% --- Social behavior ---

social_structure(bonobo, fission_fusion_society).
social_structure(bonobo, female_dominated).

typical_group_size_range(bonobo, 15, 100).

activity_pattern(bonobo, diurnal).

% --- Conservation ---

conservation_status(bonobo, 'EN').
conservation_authority(bonobo, 'IUCN').

population_size(bonobo, 50000).
population_trend(bonobo, decreasing).

threats(bonobo, habitat_loss).
threats(bonobo, poaching).
threats(bonobo, civil_unrest).

% --- Behavior toward humans ---

wild(bonobo).
domesticated(bonobo, false).

normally_avoids_humans(bonobo, true).

% --- Unique traits ---

unique_trait(
    bonobo,
    'One of humans\' closest living relatives.'
).

unique_trait(
    bonobo,
    'Female-dominated social structure with peaceful conflict resolution.'
).

unique_trait(
    bonobo,
    'Uses sexual behavior for social bonding and conflict resolution.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(gorilla, chimpanzee).
same_family(gorilla, bonobo).
same_family(gorilla, orangutan).
same_family(chimpanzee, bonobo).
same_family(orangutan, chimpanzee).

same_subfamily(gorilla, chimpanzee).
same_subfamily(gorilla, bonobo).
same_subfamily(chimpanzee, bonobo).

same_genus(chimpanzee, bonobo).

closely_related(chimpanzee, bonobo).
closely_related(chimpanzee, gorilla).

not_same_genus(gorilla, chimpanzee).
not_same_genus(gorilla, bonobo).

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

potentially_dangerous_to_humans(gorilla).
potentially_dangerous_to_humans(chimpanzee).

requires_wild_animal_caution(gorilla).
requires_wild_animal_caution(chimpanzee).

% ============================================================
% END OF FILE
% ============================================================
% mammals/elephantidae.pl
%
% Elephantidae knowledge base - Elephants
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
:- multifile(daily_water_liters/2).
:- multifile(daily_water_liters_max/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_male/2).
:- multifile(weight_range_kg_male/3).
:- multifile(weight_kg_female/2).
:- multifile(weight_range_kg_female/3).
:- multifile(height_m/2).
:- multifile(height_range_m/3).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(trunk_length_m/2).
:- multifile(trunk_muscles_count/2).
:- multifile(tusk_weight_kg/2).
:- multifile(tusk_length_max_m/2).
:- multifile(heart_weight_kg/2).
:- multifile(brain_weight_kg/2).
:- multifile(ear_area_max_sqcm/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(birth_weight_range_kg/3).
:- multifile(birth_height_m/2).
:- multifile(weaning_age_months/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(calving_interval_years/2).
:- multifile(social_structure/2).
:- multifile(typical_herd_size_range/3).
:- multifile(herd_size_max/2).
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(migratory/2).
:- multifile(migration_distance_km/2).
:- multifile(communication/2).
:- multifile(communication_function/3).
:- multifile(infrasound_range_km/2).
:- multifile(seismic_communication/1).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_size/2).
:- multifile(population_size_range/3).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(dangerous_when_cornered/2).
:- multifile(dangerous_when_musth/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh/2).
:- multifile(swim_ability/1).
:- multifile(swim_distance_km/2).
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

taxon_rank(elephantidae, family).
taxon_rank(elephantinae, subfamily).
taxon_rank(loxodonta, genus).
taxon_rank(elephas, genus).

taxon_rank(loxodonta_africana, species).
taxon_rank(elephas_maximus, species).

taxon_parent(elephantinae, elephantidae).
taxon_parent(loxodonta, elephantinae).
taxon_parent(elephas, elephantinae).

taxon_parent(loxodonta_africana, loxodonta).
taxon_parent(elephas_maximus, elephas).

% ============================================================
% AFRICAN ELEPHANT
% ============================================================

mammal(african_elephant).

common_name(african_elephant, 'African Elephant').
scientific_name(african_elephant, 'Loxodonta africana').

taxon(african_elephant, elephantidae).
taxon(african_elephant, elephantinae).
taxon(african_elephant, loxodonta).
taxon(african_elephant, loxodonta_africana).

family_name(african_elephant, 'Elephantidae').
subfamily_name(african_elephant, 'Elephantinae').
genus_name(african_elephant, 'Loxodonta').
species_name(african_elephant, 'Loxodonta africana').

% --- Classification ---

class_name(african_elephant, 'Mammalia').
order_name(african_elephant, 'Proboscidea').

% --- Distribution ---

continent(african_elephant, 'Africa').

country(african_elephant, 'Botswana').
country(african_elephant, 'Kenya').
country(african_elephant, 'Tanzania').
country(african_elephant, 'South Africa').
country(african_elephant, 'Zimbabwe').
country(african_elephant, 'Namibia').
country(african_elephant, 'Angola').
country(african_elephant, 'Mozambique').

% --- Habitat ---

habitat_type(african_elephant, 'Savanna').
habitat_type(african_elephant, 'Grassland').
habitat_type(african_elephant, 'Woodland').
habitat_type(african_elephant, 'Forest').
habitat_type(african_elephant, 'Desert').
habitat_type(african_elephant, 'Swamp').

elevation_max_m(african_elephant, 3000).

% --- Diet ---

diet_type(african_elephant, herbivore).

diet_item(african_elephant, leaf).
diet_item(african_elephant, bark).
diet_item(african_elephant, fruit).
diet_item(african_elephant, root).
diet_item(african_elephant, grass).
diet_item(african_elephant, herb).
diet_item(african_elephant, branch).

diet_description(
    african_elephant,
    'Generalist herbivore consuming leaves, bark, fruit, roots, and grasses.'
).

daily_food_kg(african_elephant, 150).
daily_food_kg_max(african_elephant, 300).

daily_water_liters(african_elephant, 200).
daily_water_liters_max(african_elephant, 300).

% --- Physical characteristics ---

weight_kg(african_elephant, 6000).
weight_range_kg(african_elephant, 4000, 7000).

weight_kg_male(african_elephant, 6000).
weight_range_kg_male(african_elephant, 5000, 7000).

weight_kg_female(african_elephant, 4000).
weight_range_kg_female(african_elephant, 3000, 5000).

height_m(african_elephant, 3.3).
height_range_m(african_elephant, 3.0, 4.0).

length_m(african_elephant, 7.5).
length_range_m(african_elephant, 6.0, 9.0).

trunk_length_m(african_elephant, 2.0).
trunk_muscles_count(african_elephant, 40000).

tusk_weight_kg(african_elephant, 50).
tusk_length_max_m(african_elephant, 3.0).

heart_weight_kg(african_elephant, 12).
brain_weight_kg(african_elephant, 5).

ear_area_max_sqcm(african_elephant, 5000).

% --- Life history ---

lifespan_years(african_elephant, 70).
lifespan_years_max(african_elephant, 80).

gestation_days(african_elephant, 660).  % 22 months

offspring_count_range(african_elephant, 1, 1).
offspring_unit(african_elephant, calf).

birth_weight_kg(african_elephant, 120).
birth_weight_range_kg(african_elephant, 90, 150).

birth_height_m(african_elephant, 0.9).

weaning_age_months(african_elephant, 36).

sexual_maturity_years_female(african_elephant, 11).
sexual_maturity_years_male(african_elephant, 13).

calving_interval_years(african_elephant, 5).

% --- Social behavior ---

social_structure(african_elephant, matriarchal_herd).

typical_herd_size_range(african_elephant, 8, 100).
herd_size_max(african_elephant, 100).

territory_size_sqkm(african_elephant, 500).
territory_size_range_sqkm(african_elephant, 50, 5000).

activity_pattern(african_elephant, diurnal_nocturnal).
sleep_hours(african_elephant, 4).

migratory(african_elephant, true).
migration_distance_km(african_elephant, 100).

% --- Conservation ---

conservation_status(african_elephant, 'EN').
conservation_authority(african_elephant, 'IUCN').

population_size(african_elephant, 415000).
population_trend(african_elephant, decreasing).

threats(african_elephant, poaching_for_ivory).
threats(african_elephant, habitat_loss).
threats(african_elephant, human_wildlife_conflict).
threats(african_elephant, climate_change).
threats(african_elephant, fragmentation).

% --- Behavior toward humans ---

wild(african_elephant).
domesticated(african_elephant, false).

normally_avoids_humans(african_elephant, true).
dangerous_to_humans(african_elephant, true).
dangerous_when_threatened(african_elephant, true).
dangerous_when_cornered(african_elephant, true).
dangerous_when_musth(african_elephant, true).

human_interaction_risk(african_elephant, high).

friendly_to_humans(african_elephant, false).

% African elephants are among the most dangerous wild animals
% when threatened, particularly bulls in musth.

% --- Locomotion ---

speed_kmh(african_elephant, 40).

swim_ability(african_elephant, true).
swim_distance_km(african_elephant, 50).

% --- Communication ---

communication(african_elephant, trumpet).
communication(african_elephant, rumble).
communication(african_elephant, infrasound).
communication(african_elephant, body_language).
communication(african_elephant, seismic).

communication_function(african_elephant, trumpet, alarm_or_aggression).
communication_function(african_elephant, rumble, social_contact).
communication_function(african_elephant, infrasound, long_distance_communication).

infrasound_range_km(african_elephant, 10).
seismic_communication(african_elephant, true).

% --- Color variation ---

color_variation(african_elephant, gray).
color_variation(african_elephant, brownish_gray).

distinctive_marking(african_elephant, large_ears).
distinctive_marking(african_elephant, ear_shape_africa).
distinctive_marking(african_elephant, trunk_tip_two_fingers).

% --- Unique traits ---

unique_trait(
    african_elephant,
    'Largest living land animal.'
).

unique_trait(
    african_elephant,
    'Trunk with approximately 40,000 muscles.'
).

unique_trait(
    african_elephant,
    'Highly intelligent - exhibits self-awareness and complex cognition.'
).

unique_trait(
    african_elephant,
    'Can hear and produce infrasound for long-distance communication.'
).

unique_trait(
    african_elephant,
    'Recognizes self in mirror - one of few non-human species.'
).

unique_trait(
    african_elephant,
    'Exceptional memory and complex social bonds.'
).

% ============================================================
% ASIAN ELEPHANT
% ============================================================

mammal(asian_elephant).

common_name(asian_elephant, 'Asian Elephant').
scientific_name(asian_elephant, 'Elephas maximus').

taxon(asian_elephant, elephantidae).
taxon(asian_elephant, elephantinae).
taxon(asian_elephant, elephas).
taxon(asian_elephant, elephas_maximus).

family_name(asian_elephant, 'Elephantidae').
subfamily_name(asian_elephant, 'Elephantinae').
genus_name(asian_elephant, 'Elephas').
species_name(asian_elephant, 'Elephas maximus').

% --- Classification ---

class_name(asian_elephant, 'Mammalia').
order_name(asian_elephant, 'Proboscidea').

% --- Distribution ---

continent(asian_elephant, 'Asia').

country(asian_elephant, 'India').
country(asian_elephant, 'Sri Lanka').
country(asian_elephant, 'Thailand').
country(asian_elephant, 'Indonesia').
country(asian_elephant, 'Myanmar').
country(asian_elephant, 'Malaysia').
country(asian_elephant, 'Nepal').
country(asian_elephant, 'Bhutan').
country(asian_elephant, 'Bangladesh').

% --- Habitat ---

habitat_type(asian_elephant, 'Tropical_rainforest').
habitat_type(asian_elephant, 'Grassland').
habitat_type(asian_elephant, 'Dry_forest').
habitat_type(asian_elephant, 'Deciduous_forest').
habitat_type(asian_elephant, 'Shrubland').

% --- Diet ---

diet_type(asian_elephant, herbivore).

diet_item(asian_elephant, grass).
diet_item(asian_elephant, bark).
diet_item(asian_elephant, leaf).
diet_item(asian_elephant, fruit).
diet_item(asian_elephant, bamboo).
diet_item(asian_elephant, palm).

diet_description(
    asian_elephant,
    'Herbivore consuming grasses, leaves, bark, and fruit.'
).

daily_food_kg(asian_elephant, 150).
daily_food_kg_max(asian_elephant, 200).

daily_water_liters(asian_elephant, 150).

% --- Physical characteristics ---

weight_kg(asian_elephant, 4000).
weight_range_kg(asian_elephant, 3000, 5000).

weight_kg_male(asian_elephant, 5000).
weight_range_kg_male(asian_elephant, 4000, 6000).

weight_kg_female(asian_elephant, 3000).
weight_range_kg_female(asian_elephant, 2500, 3500).

height_m(asian_elephant, 2.8).
height_range_m(asian_elephant, 2.5, 3.2).

length_m(asian_elephant, 6.5).
length_range_m(asian_elephant, 5.5, 7.5).

trunk_length_m(asian_elephant, 1.8).

ear_area_max_sqcm(asian_elephant, 2500).

% --- Life history ---

lifespan_years(asian_elephant, 60).
lifespan_years_max(asian_elephant, 70).

gestation_days(asian_elephant, 620).  % ~20-21 months

offspring_count_range(asian_elephant, 1, 1).
offspring_unit(asian_elephant, calf).

birth_weight_kg(asian_elephant, 100).
birth_weight_range_kg(asian_elephant, 80, 120).

weaning_age_months(asian_elephant, 36).

sexual_maturity_years_female(asian_elephant, 10).
sexual_maturity_years_male(asian_elephant, 12).

calving_interval_years(asian_elephant, 5).

% --- Social behavior ---

social_structure(asian_elephant, matriarchal_herd).

typical_herd_size_range(asian_elephant, 5, 20).
herd_size_max(asian_elephant, 30).

territory_size_sqkm(asian_elephant, 100).
territory_size_range_sqkm(asian_elephant, 30, 500).

activity_pattern(asian_elephant, diurnal_nocturnal).
sleep_hours(asian_elephant, 4).

migratory(asian_elephant, true).
migration_distance_km(asian_elephant, 50).

% --- Conservation ---

conservation_status(asian_elephant, 'EN').
conservation_authority(asian_elephant, 'IUCN').

population_size(asian_elephant, 45000).
population_size_range(asian_elephant, 40000, 50000).
population_trend(asian_elephant, decreasing).

threats(asian_elephant, habitat_loss).
threats(asian_elephant, poaching).
threats(asian_elephant, human_elephant_conflict).
threats(asian_elephant, fragmentation).
threats(asian_elephant, captive_exploitation).

% --- Behavior toward humans ---

wild(asian_elephant).
domesticated(asian_elephant, true).
domestication_status(asian_elephant, domesticated_for_work).

normally_avoids_humans(asian_elephant, true).
dangerous_to_humans(asian_elephant, true).
dangerous_when_threatened(asian_elephant, true).
dangerous_when_cornered(asian_elephant, true).
dangerous_when_musth(asian_elephant, true).

human_interaction_risk(asian_elephant, high).

friendly_to_humans(asian_elephant, false).

% Asian elephants have been domesticated for thousands of years
% but remain dangerous when threatened or in musth.

% --- Locomotion ---

speed_kmh(asian_elephant, 35).

swim_ability(asian_elephant, true).
swim_distance_km(asian_elephant, 30).

% --- Communication ---

communication(asian_elephant, trumpet).
communication(asian_elephant, rumble).
communication(asian_elephant, infrasound).
communication(asian_elephant, body_language).

% --- Color variation ---

color_variation(asian_elephant, gray).
color_variation(asian_elephant, dark_brown).

distinctive_marking(asian_elephant, small_ears).
distinctive_marking(asian_elephant, trunk_tip_one_finger).
distinctive_marking(asian_elephant, domed_forehead).

% --- Unique traits ---

unique_trait(
    asian_elephant,
    'Only one finger-like projection on the trunk tip.'
).

unique_trait(
    asian_elephant,
    'Some females lack tusks entirely.'
).

unique_trait(
    asian_elephant,
    'Domesticated for thousands of years for labor and transport.'
).

unique_trait(
    asian_elephant,
    'Smaller ears than African elephant for heat dissipation.'
).

unique_trait(
    asian_elephant,
    'More domed forehead than African elephant.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(african_elephant, asian_elephant).
same_subfamily(african_elephant, asian_elephant).

closely_related(african_elephant, asian_elephant).

not_same_genus(african_elephant, asian_elephant).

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

potentially_dangerous_to_humans(african_elephant).
potentially_dangerous_to_humans(asian_elephant).

requires_wild_animal_caution(african_elephant).
requires_wild_animal_caution(asian_elephant).

% ============================================================
% END OF FILE
% ============================================================
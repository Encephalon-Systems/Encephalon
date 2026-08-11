% mammals/felidae.pl
%
% Felidae knowledge base - Cats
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
:- multifile(weight_range_kg_male/3).
:- multifile(weight_kg_female/2).
:- multifile(weight_range_kg_female/3).
:- multifile(weight_is_highly_breed_dependent/1).
:- multifile(height_m/2).
:- multifile(length_m/2).
:- multifile(tail_length_m/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_wild/2).
:- multifile(lifespan_years_captivity/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(birth_weight_range_kg/3).
:- multifile(weaning_age_months/2).
:- multifile(weaning_age_weeks/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_structure/2).
:- multifile(typical_group_size_range/3).
:- multifile(typical_pride_size_range/3).
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(communication/2).
:- multifile(communication_function/3).
:- multifile(roar_range_km/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(conservation_status_applicable/1).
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
:- multifile(dangerous_when_wounded/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(relationship_to_humans/2).
:- multifile(human_bond/1).
:- multifile(speed_kmh/2).
:- multifile(jump_distance_m/2).
:- multifile(swim_ability/1).
:- multifile(swim_distance_km/2).
:- multifile(acceleration_0_100_kmh_sec/2).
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

taxon_rank(felidae, family).
taxon_rank(felinae, subfamily).
taxon_rank(pantherinae, subfamily).
taxon_rank(panthera, genus).
taxon_rank(acinonyx, genus).
taxon_rank(puma, genus).
taxon_rank(lynx, genus).
taxon_rank(felis, genus).

taxon_rank(panthera_leo, species).
taxon_rank(panthera_tigris, species).
taxon_rank(panthera_pardus, species).
taxon_rank(panthera_onca, species).
taxon_rank(acinonyx_jubatus, species).
taxon_rank(puma_concolor, species).
taxon_rank(lynx_lynx, species).
taxon_rank(felis_catus, species).

taxon_parent(felinae, felidae).
taxon_parent(pantherinae, felidae).
taxon_parent(panthera, pantherinae).
taxon_parent(acinonyx, felinae).
taxon_parent(puma, felinae).
taxon_parent(lynx, felinae).
taxon_parent(felis, felinae).

taxon_parent(panthera_leo, panthera).
taxon_parent(panthera_tigris, panthera).
taxon_parent(panthera_pardus, panthera).
taxon_parent(panthera_onca, panthera).
taxon_parent(acinonyx_jubatus, acinonyx).
taxon_parent(puma_concolor, puma).
taxon_parent(lynx_lynx, lynx).
taxon_parent(felis_catus, felis).

% ============================================================
% LION
% ============================================================

mammal(lion).

common_name(lion, 'Lion').
scientific_name(lion, 'Panthera leo').

taxon(lion, felidae).
taxon(lion, pantherinae).
taxon(lion, panthera).
taxon(lion, panthera_leo).

family_name(lion, 'Felidae').
subfamily_name(lion, 'Pantherinae').
genus_name(lion, 'Panthera').
species_name(lion, 'Panthera leo').

% --- Classification ---

class_name(lion, 'Mammalia').
order_name(lion, 'Carnivora').

% --- Distribution ---

continent(lion, 'Africa').
continent(lion, 'Asia').

country(lion, 'Kenya').
country(lion, 'Tanzania').
country(lion, 'South Africa').
country(lion, 'India').
country(lion, 'Botswana').
country(lion, 'Zimbabwe').

% --- Habitat ---

habitat_type(lion, 'Savanna').
habitat_type(lion, 'Grassland').
habitat_type(lion, 'Open_woodland').
habitat_type(lion, 'Scrub').

elevation_max_m(lion, 1500).

% --- Diet ---

diet_type(lion, carnivore).

diet_item(lion, zebra).
diet_item(lion, wildebeest).
diet_item(lion, antelope).
diet_item(lion, buffalo).
diet_item(lion, giraffe).
diet_item(lion, warthog).

diet_description(
    lion,
    'Apex predator primarily hunting large ungulates in cooperative groups.'
).

daily_food_kg(lion, 5).
daily_food_kg_max(lion, 40).

% --- Physical characteristics ---

weight_kg(lion, 190).
weight_range_kg(lion, 150, 250).

weight_kg_male(lion, 190).
weight_range_kg_male(lion, 160, 250).

weight_kg_female(lion, 130).
weight_range_kg_female(lion, 110, 160).

height_m(lion, 1.2).
length_m(lion, 2.5).
tail_length_m(lion, 0.9).

% --- Life history ---

lifespan_years(lion, 15).
lifespan_years_wild(lion, 10).

gestation_days(lion, 110).

offspring_count_range(lion, 2, 4).
offspring_unit(lion, cub).

birth_weight_kg(lion, 1.5).
birth_weight_range_kg(lion, 1.0, 2.0).

weaning_age_months(lion, 8).

sexual_maturity_years_female(lion, 3).
sexual_maturity_years_male(lion, 4).

% --- Social behavior ---

social_structure(lion, pride).

typical_pride_size_range(lion, 5, 30).

territory_size_sqkm(lion, 300).
territory_size_range_sqkm(lion, 100, 500).

activity_pattern(lion, crepuscular_nocturnal).
sleep_hours(lion, 20).

% --- Conservation ---

conservation_status(lion, 'VU').
conservation_authority(lion, 'IUCN').

population_size(lion, 30000).
population_size_range(lion, 23000, 39000).
population_trend(lion, decreasing).

threats(lion, habitat_loss).
threats(lion, human_wildlife_conflict).
threats(lion, poaching).
threats(lion, prey_depletion).

% --- Behavior toward humans ---

wild(lion).
domesticated(lion, false).

normally_avoids_humans(lion, true).
dangerous_to_humans(lion, true).
dangerous_when_threatened(lion, true).
dangerous_when_cornered(lion, true).

human_interaction_risk(lion, high).

friendly_to_humans(lion, false).

% --- Locomotion ---

speed_kmh(lion, 80).
jump_distance_m(lion, 11).

% --- Communication ---

communication(lion, roar).
communication(lion, growl).
communication(lion, purr).
communication(lion, scent_marking).

communication_function(lion, roar, territory_communication).
communication_function(lion, roar, social_bonding).

roar_range_km(lion, 8).

% --- Color variation ---

color_variation(lion, yellowish_brown).

distinctive_marking(lion, mane_male).
distinctive_marking(lion, black_tipped_tail).

% --- Unique traits ---

unique_trait(
    lion,
    'Only social big cat species living in pride structures.'
).

unique_trait(
    lion,
    'Males develop distinctive manes used for display and protection.'
).

unique_trait(
    lion,
    'Females perform approximately 90% of hunting duties.'
).

unique_trait(
    lion,
    'Roar can be heard up to 8 km away.'
).

% ============================================================
% TIGER
% ============================================================

mammal(tiger).

common_name(tiger, 'Tiger').
scientific_name(tiger, 'Panthera tigris').

taxon(tiger, felidae).
taxon(tiger, pantherinae).
taxon(tiger, panthera).
taxon(tiger, panthera_tigris).

family_name(tiger, 'Felidae').
subfamily_name(tiger, 'Pantherinae').
genus_name(tiger, 'Panthera').
species_name(tiger, 'Panthera tigris').

% --- Classification ---

class_name(tiger, 'Mammalia').
order_name(tiger, 'Carnivora').

% --- Distribution ---

continent(tiger, 'Asia').

country(tiger, 'India').
country(tiger, 'Bangladesh').
country(tiger, 'Russia').
country(tiger, 'Indonesia').
country(tiger, 'Nepal').
country(tiger, 'Bhutan').

% --- Habitat ---

habitat_type(tiger, 'Tropical_rainforest').
habitat_type(tiger, 'Mangrove_swamp').
habitat_type(tiger, 'Grassland').
habitat_type(tiger, 'Taiga').

elevation_max_m(tiger, 4000).

% --- Diet ---

diet_type(tiger, carnivore).

diet_item(tiger, deer).
diet_item(tiger, wild_boar).
diet_item(tiger, buffalo).
diet_item(tiger, antelope).
diet_item(tiger, fish).
diet_item(tiger, bird).

diet_description(
    tiger,
    'Apex predator hunting large ungulates, with opportunistic feeding on smaller prey.'
).

daily_food_kg(tiger, 7).
daily_food_kg_max(tiger, 40).

% --- Physical characteristics ---

weight_kg(tiger, 220).
weight_range_kg(tiger, 150, 300).

weight_kg_male(tiger, 260).
weight_range_kg_male(tiger, 200, 300).

weight_kg_female(tiger, 140).
weight_range_kg_female(tiger, 110, 170).

height_m(tiger, 1.1).
length_m(tiger, 3.0).
tail_length_m(tiger, 1.0).

% --- Life history ---

lifespan_years(tiger, 15).
lifespan_years_wild(tiger, 10).

gestation_days(tiger, 105).

offspring_count_range(tiger, 2, 4).
offspring_unit(tiger, cub).

birth_weight_kg(tiger, 1.0).
birth_weight_range_kg(tiger, 0.8, 1.2).

weaning_age_months(tiger, 6).

sexual_maturity_years_female(tiger, 4).
sexual_maturity_years_male(tiger, 5).

% --- Social behavior ---

social_structure(tiger, solitary).

territory_size_sqkm(tiger, 80).
territory_size_range_sqkm(tiger, 60, 100).

activity_pattern(tiger, nocturnal).
sleep_hours(tiger, 18).

% --- Conservation ---

conservation_status(tiger, 'EN').
conservation_authority(tiger, 'IUCN').

population_size(tiger, 4200).
population_size_range(tiger, 3900, 4500).
population_trend(tiger, increasing).

threats(tiger, habitat_loss).
threats(tiger, poaching_for_traditional_medicine).
threats(tiger, human_wildlife_conflict).
threats(tiger, prey_depletion).

% --- Behavior toward humans ---

wild(tiger).
domesticated(tiger, false).

normally_avoids_humans(tiger, true).
dangerous_to_humans(tiger, true).
dangerous_when_threatened(tiger, true).
dangerous_when_cornered(tiger, true).
dangerous_when_wounded(tiger, true).

human_interaction_risk(tiger, high).

friendly_to_humans(tiger, false).

% --- Locomotion ---

speed_kmh(tiger, 60).
jump_distance_m(tiger, 10).

swim_ability(tiger, true).
swim_distance_km(tiger, 10).

% --- Communication ---

communication(tiger, roar).
communication(tiger, chuff).
communication(tiger, growl).
communication(tiger, scent_marking).

% --- Color variation ---

color_variation(tiger, orange_black_stripes).
color_variation(tiger, white_black_stripes).

distinctive_marking(tiger, vertical_stripes).

% --- Unique traits ---

unique_trait(
    tiger,
    'Largest of the big cat species.'
).

unique_trait(
    tiger,
    'Unique stripe pattern - individual as fingerprints.'
).

unique_trait(
    tiger,
    'Excellent swimmer, often found in water.'
).

unique_trait(
    tiger,
    'Retractable claws up to 10 cm in length.'
).

% ============================================================
% CHEETAH
% ============================================================

mammal(cheetah).

common_name(cheetah, 'Cheetah').
scientific_name(cheetah, 'Acinonyx jubatus').

taxon(cheetah, felidae).
taxon(cheetah, felinae).
taxon(cheetah, acinonyx).
taxon(cheetah, acinonyx_jubatus).

family_name(cheetah, 'Felidae').
subfamily_name(cheetah, 'Felinae').
genus_name(cheetah, 'Acinonyx').
species_name(cheetah, 'Acinonyx jubatus').

% --- Classification ---

class_name(cheetah, 'Mammalia').
order_name(cheetah, 'Carnivora').

% --- Distribution ---

continent(cheetah, 'Africa').
continent(cheetah, 'Asia').

country(cheetah, 'Kenya').
country(cheetah, 'Tanzania').
country(cheetah, 'South Africa').
country(cheetah, 'Iran').

% --- Habitat ---

habitat_type(cheetah, 'Savanna').
habitat_type(cheetah, 'Grassland').
habitat_type(cheetah, 'Desert').

% --- Diet ---

diet_type(cheetah, carnivore).

diet_item(cheetah, gazelle).
diet_item(cheetah, impala).
diet_item(cheetah, springbok).
diet_item(cheetah, rabbit).
diet_item(cheetah, bird).

diet_description(
    cheetah,
    'Diurnal predator specializing in swift pursuit of small to medium ungulates.'
).

daily_food_kg(cheetah, 4).

% --- Physical characteristics ---

weight_kg(cheetah, 55).
weight_range_kg(cheetah, 40, 65).

height_m(cheetah, 0.9).
length_m(cheetah, 2.0).
tail_length_m(cheetah, 0.8).

% --- Life history ---

lifespan_years(cheetah, 12).
lifespan_years_wild(cheetah, 8).

gestation_days(cheetah, 92).

offspring_count_range(cheetah, 3, 5).
offspring_unit(cheetah, cub).

birth_weight_kg(cheetah, 0.5).

weaning_age_months(cheetah, 6).

sexual_maturity_years_female(cheetah, 2.5).
sexual_maturity_years_male(cheetah, 3).

% --- Social behavior ---

social_structure(cheetah, solitary_or_small_groups).

typical_group_size_range(cheetah, 1, 5).

activity_pattern(cheetah, diurnal).
sleep_hours(cheetah, 12).

% --- Conservation ---

conservation_status(cheetah, 'VU').
conservation_authority(cheetah, 'IUCN').

population_size(cheetah, 8500).
population_size_range(cheetah, 7000, 10000).
population_trend(cheetah, decreasing).

threats(cheetah, habitat_loss).
threats(cheetah, human_wildlife_conflict).
threats(cheetah, low_genetic_diversity).
threats(cheetah, poaching).

% --- Behavior toward humans ---

wild(cheetah).
domesticated(cheetah, false).

normally_avoids_humans(cheetah, true).
human_interaction_risk(cheetah, low).
dangerous_to_humans(cheetah, false).
friendly_to_humans(cheetah, false).

% Cheetahs are not considered dangerous to humans.
% Historically, they were tamed for hunting but never domesticated.

% --- Locomotion ---

speed_kmh(cheetah, 112).
acceleration_0_100_kmh_sec(cheetah, 3).
jump_distance_m(cheetah, 7).

% --- Communication ---

communication(cheetah, purr).
communication(cheetah, chirp).
communication(cheetah, growl).
communication(cheetah, scent_marking).

% --- Color variation ---

color_variation(cheetah, yellow_tan).
color_variation(cheetah, golden).

distinctive_marking(cheetah, black_spots).
distinctive_marking(cheetah, tear_lines).
distinctive_marking(cheetah, black_tail_tip).

% --- Unique traits ---

unique_trait(
    cheetah,
    'Fastest land animal - reaching 112 km/h.'
).

unique_trait(
    cheetah,
    'Accelerates 0-100 km/h in approximately 3 seconds.'
).

unique_trait(
    cheetah,
    'Non-retractable claws provide traction during high-speed chases.'
).

unique_trait(
    cheetah,
    'Tear marks reduce glare and aid in focusing on prey.'
).

unique_trait(
    cheetah,
    'Cannot roar - communicates with purrs and chirps.'
).

% ============================================================
% DOMESTIC CAT
% ============================================================

mammal(domestic_cat).

common_name(domestic_cat, 'Domestic Cat').
scientific_name(domestic_cat, 'Felis catus').

taxon(domestic_cat, felidae).
taxon(domestic_cat, felinae).
taxon(domestic_cat, felis).
taxon(domestic_cat, felis_catus).

family_name(domestic_cat, 'Felidae').
subfamily_name(domestic_cat, 'Felinae').
genus_name(domestic_cat, 'Felis').
species_name(domestic_cat, 'Felis catus').

% --- Classification ---

class_name(domestic_cat, 'Mammalia').
order_name(domestic_cat, 'Carnivora').

% --- Distribution ---

continent(domestic_cat, 'Worldwide').

% --- Habitat ---

habitat_type(domestic_cat, 'Urban').
habitat_type(domestic_cat, 'Rural').
habitat_type(domestic_cat, 'Suburban').

% --- Diet ---

diet_type(domestic_cat, carnivore).

diet_item(domestic_cat, commercial_cat_food).
diet_item(domestic_cat, small_mammal).
diet_item(domestic_cat, bird).

diet_description(
    domestic_cat,
    'Obligate carnivore with a diet primarily consisting of commercial pet food, small mammals, and birds.'
).

daily_food_kg(domestic_cat, 0.1).

% --- Physical characteristics ---

% Breed variation makes a single average misleading.
weight_range_kg(domestic_cat, 2, 10).
weight_is_highly_breed_dependent(domestic_cat, true).

weight_kg(domestic_cat, 4.5).
length_m(domestic_cat, 0.5).

% --- Life history ---

lifespan_years(domestic_cat, 15).
lifespan_years_captivity(domestic_cat, 20).

gestation_days(domestic_cat, 65).

offspring_count_range(domestic_cat, 2, 5).
offspring_unit(domestic_cat, kitten).

birth_weight_kg(domestic_cat, 0.1).

weaning_age_weeks(domestic_cat, 8).

% --- Social behavior ---

social_structure(domestic_cat, solitary_or_social).

activity_pattern(domestic_cat, crepuscular).
sleep_hours(domestic_cat, 16).

% --- Conservation ---

% Domestic cats are not assigned an IUCN wild-species conservation
% category in the same manner as wild species.
conservation_status_applicable(domestic_cat, false).

% --- Human relationship ---

domesticated(domestic_cat, true).
domestication_status(domestic_cat, domesticated_companion).

relationship_to_humans(domestic_cat, domesticated_companion).

human_bond(domestic_cat, true).

% --- Locomotion ---

speed_kmh(domestic_cat, 48).
jump_distance_m(domestic_cat, 2.4).

% --- Communication ---

communication(domestic_cat, meow).
communication(domestic_cat, purr).
communication(domestic_cat, hiss).
communication(domestic_cat, body_language).

% --- Color variation ---

color_variation(domestic_cat, many_colors_and_patterns).

% --- Unique traits ---

unique_trait(
    domestic_cat,
    'Retractable claws for hunting and climbing.'
).

unique_trait(
    domestic_cat,
    'Excellent night vision adapted for crepuscular hunting.'
).

unique_trait(
    domestic_cat,
    'Can rotate ears 180 degrees for enhanced hearing.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(lion, tiger).
same_family(lion, leopard).
same_family(lion, jaguar).
same_family(tiger, leopard).
same_family(leopard, jaguar).
same_family(cheetah, domestic_cat).

same_genus(lion, tiger).
same_genus(lion, leopard).
same_genus(lion, jaguar).
same_genus(tiger, leopard).
same_genus(tiger, jaguar).
same_genus(leopard, jaguar).

same_subfamily(lion, tiger).
same_subfamily(lion, leopard).
same_subfamily(lion, jaguar).
same_subfamily(tiger, leopard).
same_subfamily(tiger, jaguar).
same_subfamily(leopard, jaguar).
same_subfamily(cheetah, domestic_cat).

closely_related(lion, tiger).
closely_related(lion, leopard).
closely_related(tiger, leopard).

not_same_genus(cheetah, lion).
not_same_genus(cheetah, domestic_cat).
not_same_genus(lion, domestic_cat).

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

potentially_dangerous_to_humans(lion).
potentially_dangerous_to_humans(tiger).

requires_wild_animal_caution(lion).
requires_wild_animal_caution(tiger).
requires_wild_animal_caution(leopard).
requires_wild_animal_caution(jaguar).

% ============================================================
% END OF FILE
% ============================================================
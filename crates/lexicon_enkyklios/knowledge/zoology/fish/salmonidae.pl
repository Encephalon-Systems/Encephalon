% fish/salmonidae.pl
%
% Salmonidae knowledge base - Salmon, Trout, and Char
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
:- multifile(ocean/2).
:- multifile(habitat_type/2).
:- multifile(preferred_depth_range_m/3).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(daily_food_kg/2).
:- multifile(daily_food_percent_body_weight/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_max/2).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(length_m_max/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(incubation_days_range/3).
:- multifile(sexual_maturity_years_male/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(social_structure/2).
:- multifile(migratory/2).
:- multifile(migration_type/2).
:- multifile(migration_distance_km/2).
:- multifile(migration_distance_max_km/2).
:- multifile(homing_behavior/1).
:- multifile(homing_description/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(normally_avoids_humans/2).
:- multifile(human_interaction_risk/2).
:- multifile(dangerous_to_humans/2).
:- multifile(friendly_to_humans/2).
:- multifile(swim_speed_kmh_cruise/2).
:- multifile(swim_speed_kmh_max/2).
:- multifile(jump_height_m/2).
:- multifile(communication/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(fish/1).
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

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(salmonidae, family).
taxon_rank(salmoninae, subfamily).
taxon_rank(salmo, genus).
taxon_rank(oncorhynchus, genus).
taxon_rank(salvelinus, genus).

taxon_rank(salmo_salar, species).
taxon_rank(oncorhynchus_tshawytscha, species).
taxon_rank(oncorhynchus_kisutch, species).
taxon_rank(salvelinus_fontinalis, species).

taxon_parent(salmoninae, salmonidae).
taxon_parent(salmo, salmoninae).
taxon_parent(oncorhynchus, salmoninae).
taxon_parent(salvelinus, salmoninae).

taxon_parent(salmo_salar, salmo).
taxon_parent(oncorhynchus_tshawytscha, oncorhynchus).
taxon_parent(oncorhynchus_kisutch, oncorhynchus).
taxon_parent(salvelinus_fontinalis, salvelinus).

% ============================================================
% ATLANTIC SALMON
% ============================================================

fish(atlantic_salmon).

common_name(atlantic_salmon, 'Atlantic Salmon').
scientific_name(atlantic_salmon, 'Salmo salar').

taxon(atlantic_salmon, salmonidae).
taxon(atlantic_salmon, salmoninae).
taxon(atlantic_salmon, salmo).
taxon(atlantic_salmon, salmo_salar).

family_name(atlantic_salmon, 'Salmonidae').
subfamily_name(atlantic_salmon, 'Salmoninae').
genus_name(atlantic_salmon, 'Salmo').
species_name(atlantic_salmon, 'Salmo salar').

% --- Classification ---

class_name(atlantic_salmon, 'Actinopterygii').
order_name(atlantic_salmon, 'Salmoniformes').

% --- Distribution ---

continent(atlantic_salmon, 'North America').
continent(atlantic_salmon, 'Europe').

ocean(atlantic_salmon, 'Atlantic').

country(atlantic_salmon, 'USA').
country(atlantic_salmon, 'Canada').
country(atlantic_salmon, 'Norway').
country(atlantic_salmon, 'UK').
country(atlantic_salmon, 'Ireland').

% --- Habitat ---

habitat_type(atlantic_salmon, 'Ocean').
habitat_type(atlantic_salmon, 'River').
habitat_type(atlantic_salmon, 'Estuary').

preferred_depth_range_m(atlantic_salmon, 0, 200).

% --- Diet ---

diet_type(atlantic_salmon, carnivore).

diet_item(atlantic_salmon, fish).
diet_item(atlantic_salmon, squid).
diet_item(atlantic_salmon, crustacean).
diet_item(atlantic_salmon, insect).
diet_item(atlantic_salmon, smaller_fish).

diet_description(
    atlantic_salmon,
    'Carnivorous diet varying by life stage - insects as juveniles, fish and squid as adults.'
).

daily_food_kg(atlantic_salmon, 0.5).
daily_food_percent_body_weight(atlantic_salmon, 10).

% --- Physical characteristics ---

weight_kg(atlantic_salmon, 5).
weight_range_kg(atlantic_salmon, 3, 8).
weight_kg_max(atlantic_salmon, 30).

length_m(atlantic_salmon, 0.8).
length_range_m(atlantic_salmon, 0.6, 1.0).
length_m_max(atlantic_salmon, 1.5).

% --- Life history ---

lifespan_years(atlantic_salmon, 10).
lifespan_years_max(atlantic_salmon, 13).

offspring_count_range(atlantic_salmon, 10000, 20000).
offspring_unit(atlantic_salmon, egg).

incubation_days(atlantic_salmon, 90).
incubation_days_range(atlantic_salmon, 60, 120).

sexual_maturity_years_male(atlantic_salmon, 3).
sexual_maturity_years_female(atlantic_salmon, 4).

% --- Social behavior ---

social_structure(atlantic_salmon, schools).

migratory(atlantic_salmon, true).
migration_type(atlantic_salmon, anadromous).
migration_distance_km(atlantic_salmon, 3000).
migration_distance_max_km(atlantic_salmon, 6000).

homing_behavior(atlantic_salmon, true).
homing_description(
    atlantic_salmon,
    'Returns to birthplace to spawn with remarkable precision.'
).

% --- Conservation ---

conservation_status(atlantic_salmon, 'VU').
conservation_authority(atlantic_salmon, 'IUCN').

population_trend(atlantic_salmon, decreasing).

threats(atlantic_salmon, overfishing).
threats(atlantic_salmon, habitat_loss).
threats(atlantic_salmon, dams).
threats(atlantic_salmon, pollution).
threats(atlantic_salmon, climate_change).

% --- Behavior toward humans ---

wild(atlantic_salmon).
domesticated(atlantic_salmon, true).
domestication_status(atlantic_salmon, aquaculture_species).

normally_avoids_humans(atlantic_salmon, true).
human_interaction_risk(atlantic_salmon, low).
dangerous_to_humans(atlantic_salmon, false).
friendly_to_humans(atlantic_salmon, false).

% --- Locomotion ---

swim_speed_kmh_cruise(atlantic_salmon, 15).
swim_speed_kmh_max(atlantic_salmon, 30).

jump_height_m(atlantic_salmon, 3).

% --- Communication ---

communication(atlantic_salmon, visual_signals).
communication(atlantic_salmon, chemical_signals).

% --- Color variation ---

color_variation(atlantic_salmon, silver_ocean_phase).
color_variation(atlantic_salmon, red_brown_spawning_phase).

distinctive_marking(atlantic_salmon, black_spots_on_back).
distinctive_marking(atlantic_salmon, spots_on_gill_cover).

% --- Unique traits ---

unique_trait(
    atlantic_salmon,
    'Anadromous - migrates from ocean to freshwater rivers to spawn.'
).

unique_trait(
    atlantic_salmon,
    'Returns to its exact birthplace to spawn after years at sea.'
).

unique_trait(
    atlantic_salmon,
    'Dramatic color change during spawning phase.'
).

unique_trait(
    atlantic_salmon,
    'Can jump up to 3 meters to navigate waterfalls.'
).

% ============================================================
% CHINOOK (KING) SALMON
% ============================================================

fish(chinook_salmon).

common_name(chinook_salmon, 'Chinook Salmon').
common_name(chinook_salmon, 'King Salmon').
scientific_name(chinook_salmon, 'Oncorhynchus tshawytscha').

taxon(chinook_salmon, salmonidae).
taxon(chinook_salmon, salmoninae).
taxon(chinook_salmon, oncorhynchus).
taxon(chinook_salmon, oncorhynchus_tshawytscha).

family_name(chinook_salmon, 'Salmonidae').
subfamily_name(chinook_salmon, 'Salmoninae').
genus_name(chinook_salmon, 'Oncorhynchus').
species_name(chinook_salmon, 'Oncorhynchus tshawytscha').

% --- Classification ---

class_name(chinook_salmon, 'Actinopterygii').
order_name(chinook_salmon, 'Salmoniformes').

% --- Distribution ---

continent(chinook_salmon, 'North America').
continent(chinook_salmon, 'Asia').

ocean(chinook_salmon, 'Pacific').

country(chinook_salmon, 'USA').
country(chinook_salmon, 'Canada').
country(chinook_salmon, 'Russia').
country(chinook_salmon, 'Japan').

% --- Habitat ---

habitat_type(chinook_salmon, 'Ocean').
habitat_type(chinook_salmon, 'River').
habitat_type(chinook_salmon, 'Estuary').

% --- Diet ---

diet_type(chinook_salmon, carnivore).

diet_item(chinook_salmon, fish).
diet_item(chinook_salmon, squid).
diet_item(chinook_salmon, crustacean).
diet_item(chinook_salmon, insect).

diet_description(
    chinook_salmon,
    'Carnivorous diet similar to Atlantic salmon.'
).

% --- Physical characteristics ---

weight_kg(chinook_salmon, 15).
weight_range_kg(chinook_salmon, 10, 20).
weight_kg_max(chinook_salmon, 60).

length_m(chinook_salmon, 0.9).
length_m_max(chinook_salmon, 1.5).

% --- Life history ---

lifespan_years(chinook_salmon, 7).
lifespan_years_max(chinook_salmon, 8).

offspring_count_range(chinook_salmon, 3000, 15000).
offspring_unit(chinook_salmon, egg).

sexual_maturity_years_male(chinook_salmon, 3).
sexual_maturity_years_female(chinook_salmon, 4).

% --- Social behavior ---

migratory(chinook_salmon, true).
migration_type(chinook_salmon, anadromous).
migration_distance_km(chinook_salmon, 3000).

homing_behavior(chinook_salmon, true).

% --- Conservation ---

conservation_status(chinook_salmon, 'EN').
conservation_authority(chinook_salmon, 'IUCN').

population_trend(chinook_salmon, decreasing).

threats(chinook_salmon, overfishing).
threats(chinook_salmon, dams).
threats(chinook_salmon, habitat_loss).
threats(chinook_salmon, climate_change).

% --- Behavior toward humans ---

wild(chinook_salmon).
domesticated(chinook_salmon, true).
domestication_status(chinook_salmon, aquaculture_species).

normally_avoids_humans(chinook_salmon, true).
human_interaction_risk(chinook_salmon, low).

% --- Unique traits ---

unique_trait(
    chinook_salmon,
    'Largest of the Pacific salmon species.'
).

unique_trait(
    chinook_salmon,
    'Highly valued sport and commercial fish.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(atlantic_salmon, chinook_salmon).
same_subfamily(atlantic_salmon, chinook_salmon).

closely_related(atlantic_salmon, chinook_salmon).

not_same_genus(atlantic_salmon, chinook_salmon).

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

% Salmon are not dangerous to humans.

% ============================================================
% END OF FILE
% ============================================================
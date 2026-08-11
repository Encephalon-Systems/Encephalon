% fish/lamnidae.pl
%
% Lamnidae knowledge base - Mackerel Sharks (Great White Shark, Mako, etc.)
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
:- multifile(ocean/2).
:- multifile(habitat_type/2).
:- multifile(preferred_depth_m/2).
:- multifile(preferred_depth_range_m/3).
:- multifile(depth_limit_max_m/2).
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
:- multifile(tooth_count/2).
:- multifile(tooth_rows/2).
:- multifile(tooth_rows_range/3).
:- multifile(tooth_length_cm/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_length_m/2).
:- multifile(birth_length_range_m/3).
:- multifile(sexual_maturity_years_male/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(social_structure/2).
:- multifile(activity_pattern/2).
:- multifile(migratory/2).
:- multifile(migration_distance_km/2).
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
:- multifile(dangerous_when_mistaken_identity/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh_cruise/2).
:- multifile(speed_kmh_max/2).
:- multifile(depth_max_m/2).
:- multifile(jump_ability/1).
:- multifile(jump_height_m/2).
:- multifile(senses/2).
:- multifile(smell_range_km/2).
:- multifile(ampullae_of_lorenzini/1).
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
:- multifile(potentially_dangerous_to_humans/1).
:- multifile(requires_wild_animal_caution/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(lamnidae, family).
taxon_rank(lamninae, subfamily).
taxon_rank(carcharodon, genus).
taxon_rank(isurus, genus).
taxon_rank(lamna, genus).

taxon_rank(carcharodon_carcharias, species).
taxon_rank(isurus_oxyrinchus, species).
taxon_rank(lamna_ditropis, species).

taxon_parent(lamninae, lamnidae).
taxon_parent(carcharodon, lamninae).
taxon_parent(isurus, lamninae).
taxon_parent(lamna, lamninae).

taxon_parent(carcharodon_carcharias, carcharodon).
taxon_parent(isurus_oxyrinchus, isurus).
taxon_parent(lamna_ditropis, lamna).

% ============================================================
% GREAT WHITE SHARK
% ============================================================

fish(great_white_shark).

common_name(great_white_shark, 'Great White Shark').
scientific_name(great_white_shark, 'Carcharodon carcharias').

taxon(great_white_shark, lamnidae).
taxon(great_white_shark, lamninae).
taxon(great_white_shark, carcharodon).
taxon(great_white_shark, carcharodon_carcharias).

family_name(great_white_shark, 'Lamnidae').
subfamily_name(great_white_shark, 'Lamninae').
genus_name(great_white_shark, 'Carcharodon').
species_name(great_white_shark, 'Carcharodon carcharias').

% --- Classification ---

class_name(great_white_shark, 'Chondrichthyes').
order_name(great_white_shark, 'Lamniformes').

% --- Distribution ---

continent(great_white_shark, 'All oceans').

ocean(great_white_shark, 'Atlantic').
ocean(great_white_shark, 'Pacific').
ocean(great_white_shark, 'Indian').
ocean(great_white_shark, 'Southern').

% --- Habitat ---

habitat_type(great_white_shark, 'Open_ocean').
habitat_type(great_white_shark, 'Coastal_waters').
habitat_type(great_white_shark, 'Deep_sea').

preferred_depth_m(great_white_shark, 100).
preferred_depth_range_m(great_white_shark, 0, 200).
depth_limit_max_m(great_white_shark, 1200).

% --- Diet ---

diet_type(great_white_shark, carnivore).

diet_item(great_white_shark, seal).
diet_item(great_white_shark, sea_lion).
diet_item(great_white_shark, fish).
diet_item(great_white_shark, dolphin).
diet_item(great_white_shark, sea_turtle).
diet_item(great_white_shark, carrion).
diet_item(great_white_shark, whale_carcass).

diet_description(
    great_white_shark,
    'Apex predator feeding primarily on marine mammals, fish, and carrion.'
).

daily_food_kg(great_white_shark, 30).
daily_food_percent_body_weight(great_white_shark, 1.5).

% --- Physical characteristics ---

weight_kg(great_white_shark, 2000).
weight_range_kg(great_white_shark, 1000, 2500).
weight_kg_max(great_white_shark, 3000).

length_m(great_white_shark, 5.0).
length_range_m(great_white_shark, 4.0, 5.5).
length_m_max(great_white_shark, 6.5).

tooth_count(great_white_shark, 300).
tooth_rows(great_white_shark, 6).
tooth_rows_range(great_white_shark, 5, 7).
tooth_length_cm(great_white_shark, 7.5).

% --- Life history ---

lifespan_years(great_white_shark, 70).
lifespan_years_max(great_white_shark, 80).

gestation_days(great_white_shark, 365).  % ~12 months, ovoviviparous

offspring_count_range(great_white_shark, 2, 12).
offspring_unit(great_white_shark, pup).

birth_length_m(great_white_shark, 1.2).
birth_length_range_m(great_white_shark, 1.0, 1.5).

sexual_maturity_years_male(great_white_shark, 10).
sexual_maturity_years_female(great_white_shark, 15).

% --- Social behavior ---

social_structure(great_white_shark, solitary).

activity_pattern(great_white_shark, diurnal_nocturnal).

migratory(great_white_shark, true).
migration_distance_km(great_white_shark, 10000).

% --- Conservation ---

conservation_status(great_white_shark, 'VU').
conservation_authority(great_white_shark, 'IUCN').

population_size(great_white_shark, 3000).
population_size_range(great_white_shark, 2000, 5000).
population_trend(great_white_shark, decreasing).

threats(great_white_shark, overfishing).
threats(great_white_shark, shark_finning).
threats(great_white_shark, bycatch).
threats(great_white_shark, habitat_degradation).

% --- Behavior toward humans ---

wild(great_white_shark).
domesticated(great_white_shark, false).

normally_avoids_humans(great_white_shark, true).
dangerous_to_humans(great_white_shark, true).
dangerous_when_mistaken_identity(great_white_shark, true).

human_interaction_risk(great_white_shark, high).

friendly_to_humans(great_white_shark, false).

% Great white sharks are responsible for the most recorded
% unprovoked shark bites on humans, primarily due to mistaken identity.

% --- Locomotion ---

speed_kmh_cruise(great_white_shark, 30).
speed_kmh_max(great_white_shark, 60).

depth_max_m(great_white_shark, 1200).

% --- Senses ---

senses(great_white_shark, smell).
senses(great_white_shark, hearing).
senses(great_white_shark, vision).
senses(great_white_shark, electroreception).

smell_range_km(great_white_shark, 5).

ampullae_of_lorenzini(great_white_shark, true).

% --- Color variation ---

color_variation(great_white_shark, gray_dorsal).
color_variation(great_white_shark, white_ventral).

distinctive_marking(great_white_shark, conical_snout).
distinctive_marking(great_white_shark, large_triangular_teeth).
distinctive_marking(great_white_shark, counter_shading).

% --- Unique traits ---

unique_trait(
    great_white_shark,
    'Largest predatory fish in the world.'
).

unique_trait(
    great_white_shark,
    'Cartilaginous skeleton - lighter than bone.'
).

unique_trait(
    great_white_shark,
    'Ampullae of Lorenzini - senses electrical fields of prey.'
).

unique_trait(
    great_white_shark,
    'Can smell blood from up to 5 km away.'
).

unique_trait(
    great_white_shark,
    'Teeth continuously replaced throughout life.'
).

% ============================================================
% SHORTFIN MAKO SHARK
% ============================================================

fish(mako_shark).

common_name(mako_shark, 'Shortfin Mako Shark').
scientific_name(mako_shark, 'Isurus oxyrinchus').

taxon(mako_shark, lamnidae).
taxon(mako_shark, lamninae).
taxon(mako_shark, isurus).
taxon(mako_shark, isurus_oxyrinchus).

family_name(mako_shark, 'Lamnidae').
subfamily_name(mako_shark, 'Lamninae').
genus_name(mako_shark, 'Isurus').
species_name(mako_shark, 'Isurus oxyrinchus').

% --- Classification ---

class_name(mako_shark, 'Chondrichthyes').
order_name(mako_shark, 'Lamniformes').

% --- Distribution ---

continent(mako_shark, 'All oceans').

ocean(mako_shark, 'Atlantic').
ocean(mako_shark, 'Pacific').
ocean(mako_shark, 'Indian').

% --- Habitat ---

habitat_type(mako_shark, 'Open_ocean').
habitat_type(mako_shark, 'Coastal_waters').
habitat_type(mako_shark, 'Tropical_waters').
habitat_type(mako_shark, 'Temperate_waters').

preferred_depth_range_m(mako_shark, 0, 500).
depth_limit_max_m(mako_shark, 1000).

% --- Diet ---

diet_type(mako_shark, carnivore).

diet_item(mako_shark, fish).
diet_item(mako_shark, squid).
diet_item(mako_shark, tuna).
diet_item(mako_shark, swordfish).
diet_item(mako_shark, dolphin).
diet_item(mako_shark, sea_turtle).

diet_description(
    mako_shark,
    'Active predator feeding on fast-moving fish and squid.'
).

% --- Physical characteristics ---

weight_kg(mako_shark, 200).
weight_range_kg(mako_shark, 100, 300).
weight_kg_max(mako_shark, 600).

length_m(mako_shark, 2.5).
length_range_m(mako_shark, 2.0, 3.0).
length_m_max(mako_shark, 4.0).

% --- Life history ---

lifespan_years(mako_shark, 30).
lifespan_years_max(mako_shark, 40).

gestation_days(mako_shark, 540).  % ~18 months, ovoviviparous

offspring_count_range(mako_shark, 4, 18).
offspring_unit(mako_shark, pup).

birth_length_m(mako_shark, 0.7).

sexual_maturity_years_male(mako_shark, 7).
sexual_maturity_years_female(mako_shark, 10).

% --- Social behavior ---

social_structure(mako_shark, solitary).

migratory(mako_shark, true).
migration_distance_km(mako_shark, 5000).

% --- Conservation ---

conservation_status(mako_shark, 'EN').
conservation_authority(mako_shark, 'IUCN').

population_trend(mako_shark, decreasing).

threats(mako_shark, overfishing).
threats(mako_shark, bycatch).
threats(mako_shark, shark_finning).

% --- Behavior toward humans ---

wild(mako_shark).
domesticated(mako_shark, false).

normally_avoids_humans(mako_shark, true).
dangerous_to_humans(mako_shark, true).
dangerous_when_threatened(mako_shark, true).

human_interaction_risk(mako_shark, moderate).

friendly_to_humans(mako_shark, false).

% --- Locomotion ---

speed_kmh_max(mako_shark, 74).  % Fastest shark species
speed_kmh_cruise(mako_shark, 35).

jump_ability(mako_shark, true).
jump_height_m(mako_shark, 6).

depth_max_m(mako_shark, 1000).

% --- Senses ---

senses(mako_shark, smell).
senses(mako_shark, vision).
senses(mako_shark, electroreception).

ampullae_of_lorenzini(mako_shark, true).

% --- Color variation ---

color_variation(mako_shark, dark_blue_dorsal).
color_variation(mako_shark, white_ventral).

distinctive_marking(mako_shark, pointed_snout).
distinctive_marking(mako_shark, large_eyes).
distinctive_marking(mako_shark, slender_body).

% --- Unique traits ---

unique_trait(
    mako_shark,
    'Fastest shark species - reaches up to 74 km/h.'
).

unique_trait(
    mako_shark,
    'Endothermic - can maintain body temperature above water temperature.'
).

unique_trait(
    mako_shark,
    'Known for spectacular leaps out of the water.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(great_white_shark, mako_shark).
same_subfamily(great_white_shark, mako_shark).

closely_related(great_white_shark, mako_shark).

not_same_genus(great_white_shark, mako_shark).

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

potentially_dangerous_to_humans(great_white_shark).
potentially_dangerous_to_humans(mako_shark).

requires_wild_animal_caution(great_white_shark).
requires_wild_animal_caution(mako_shark).

% ============================================================
% END OF FILE
% ============================================================
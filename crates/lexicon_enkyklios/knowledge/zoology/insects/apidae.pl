% insects/apidae.pl
%
% Apidae knowledge base - Bees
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
:- multifile(nest_type/2).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(length_mm/2).
:- multifile(length_range_mm/3).
:- multifile(weight_kg/2).
:- multifile(lifespan_days_worker/2).
:- multifile(lifespan_days_worker_range/3).
:- multifile(lifespan_years_queen/2).
:- multifile(lifespan_years_queen_max/2).
:- multifile(lifespan_months_drone/2).
:- multifile(offspring_count_queen_daily/2).
:- multifile(offspring_count_queen_daily_range/3).
:- multifile(offspring_unit/2).
:- multifile(sexual_maturity_days_worker/2).
:- multifile(sexual_maturity_days_queen/2).
:- multifile(social_structure/2).
:- multifile(social_caste/2).
:- multifile(typical_colony_size_range/3).
:- multifile(colony_size_max/2).
:- multifile(communication/2).
:- multifile(communication_function/3).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(dangerous_when_hive_defending/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh/2).
:- multifile(flight_range_km/2).
:- multifile(flight_range_max_km/2).
:- multifile(can_fly/2).
:- multifile(color_variation/2).
:- multifile(unique_trait/2).
:- multifile(insect/1).
:- multifile(same_family/2).
:- multifile(same_taxon_rank/3).
:- multifile(closely_related/2).
:- multifile(not_same_subfamily/2).
:- multifile(not_same_genus/2).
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
:- multifile(requires_caution_near_hive/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(apidae, family).
taxon_rank(apinae, subfamily).
taxon_rank(bombinae, subfamily).
taxon_rank(apis, genus).
taxon_rank(bombus, genus).

taxon_rank(apis_mellifera, species).
taxon_rank(bombus_terrestris, species).
taxon_rank(bombus_impatiens, species).

taxon_parent(apinae, apidae).
taxon_parent(bombinae, apidae).
taxon_parent(apis, apinae).
taxon_parent(bombus, bombinae).

taxon_parent(apis_mellifera, apis).
taxon_parent(bombus_terrestris, bombus).
taxon_parent(bombus_impatiens, bombus).

% ============================================================
% HONEY BEE
% ============================================================

insect(honey_bee).

common_name(honey_bee, 'Honey Bee').
scientific_name(honey_bee, 'Apis mellifera').

taxon(honey_bee, apidae).
taxon(honey_bee, apinae).
taxon(honey_bee, apis).
taxon(honey_bee, apis_mellifera).

family_name(honey_bee, 'Apidae').
subfamily_name(honey_bee, 'Apinae').
genus_name(honey_bee, 'Apis').
species_name(honey_bee, 'Apis mellifera').

% --- Classification ---

class_name(honey_bee, 'Insecta').
order_name(honey_bee, 'Hymenoptera').

% --- Distribution ---

continent(honey_bee, 'Worldwide').

% --- Habitat ---

habitat_type(honey_bee, 'Woodland').
habitat_type(honey_bee, 'Garden').
habitat_type(honey_bee, 'Urban_area').
habitat_type(honey_bee, 'Meadow').
habitat_type(honey_bee, 'Orchard').

nest_type(honey_bee, hive).

% --- Diet ---

diet_type(honey_bee, herbivore).

diet_item(honey_bee, nectar).
diet_item(honey_bee, pollen).
diet_item(honey_bee, honey).

diet_description(
    honey_bee,
    'Herbivore feeding primarily on nectar and pollen from flowers, storing honey for winter.'
).

% --- Physical characteristics ---

length_mm(honey_bee, 15).
length_range_mm(honey_bee, 12, 18).

weight_kg(honey_bee, 0.0001).

% --- Life history ---

lifespan_days_worker(honey_bee, 45).
lifespan_days_worker_range(honey_bee, 30, 60).

lifespan_years_queen(honey_bee, 5).
lifespan_years_queen_max(honey_bee, 7).

lifespan_months_drone(honey_bee, 2).

offspring_count_queen_daily(honey_bee, 1500).
offspring_count_queen_daily_range(honey_bee, 1000, 2000).

offspring_unit(honey_bee, egg).

sexual_maturity_days_worker(honey_bee, 21).
sexual_maturity_days_queen(honey_bee, 16).

% --- Social behavior ---

social_structure(honey_bee, highly_eusocial).

social_caste(honey_bee, queen).
social_caste(honey_bee, worker).
social_caste(honey_bee, drone).

typical_colony_size_range(honey_bee, 20000, 60000).
colony_size_max(honey_bee, 80000).

% --- Communication ---

communication(honey_bee, waggle_dance).
communication(honey_bee, pheromone).
communication(honey_bee, vibration).
communication(honey_bee, tactile).

communication_function(honey_bee, waggle_dance, food_location).
communication_function(honey_bee, pheromone, alarm).
communication_function(honey_bee, pheromone, queen_recognition).

% --- Conservation ---

conservation_status(honey_bee, 'VU').
conservation_authority(honey_bee, 'IUCN').

population_trend(honey_bee, decreasing).

threats(honey_bee, colony_collapse_disorder).
threats(honey_bee, pesticides).
threats(honey_bee, habitat_loss).
threats(honey_bee, varroa_mites).
threats(honey_bee, disease).

% --- Behavior toward humans ---

wild(honey_bee).
domesticated(honey_bee, true).
domestication_status(honey_bee, domesticated_insect).

normally_avoids_humans(honey_bee, false).
dangerous_to_humans(honey_bee, true).
dangerous_when_threatened(honey_bee, true).
dangerous_when_hive_defending(honey_bee, true).

human_interaction_risk(honey_bee, moderate).

friendly_to_humans(honey_bee, false).

% Honey bees are generally docile when foraging but
% will defend their hive aggressively when threatened.

% --- Locomotion ---

speed_kmh(honey_bee, 15).
flight_range_km(honey_bee, 5).
flight_range_max_km(honey_bee, 10).

can_fly(honey_bee, true).

% --- Color variation ---

color_variation(honey_bee, orange_brown_black_bands).

% --- Unique traits ---

unique_trait(
    honey_bee,
    'Pollinate approximately 80% of flowering plant species.'
).

unique_trait(
    honey_bee,
    'Waggle dance communicates precise location of food sources.'
).

unique_trait(
    honey_bee,
    'Produce honey for winter food storage.'
).

unique_trait(
    honey_bee,
    'Highly eusocial society with division of labor.'
).

% ============================================================
% BUMBLE BEE
% ============================================================

insect(bumble_bee).

common_name(bumble_bee, 'Bumble Bee').
scientific_name(bumble_bee, 'Bombus terrestris').

taxon(bumble_bee, apidae).
taxon(bumble_bee, bombinae).
taxon(bumble_bee, bombus).
taxon(bumble_bee, bombus_terrestris).

family_name(bumble_bee, 'Apidae').
subfamily_name(bumble_bee, 'Bombinae').
genus_name(bumble_bee, 'Bombus').
species_name(bumble_bee, 'Bombus terrestris').

% --- Classification ---

class_name(bumble_bee, 'Insecta').
order_name(bumble_bee, 'Hymenoptera').

% --- Distribution ---

continent(bumble_bee, 'Europe').
continent(bumble_bee, 'Asia').
continent(bumble_bee, 'North America').

% --- Habitat ---

habitat_type(bumble_bee, 'Grassland').
habitat_type(bumble_bee, 'Meadow').
habitat_type(bumble_bee, 'Garden').
habitat_type(bumble_bee, 'Woodland_edge').

nest_type(bumble_bee, ground_nest).
nest_type(bumble_bee, abandoned_rodent_burrow).

% --- Diet ---

diet_type(bumble_bee, herbivore).

diet_item(bumble_bee, nectar).
diet_item(bumble_bee, pollen).

diet_description(
    bumble_bee,
    'Herbivore feeding on nectar and pollen from a wide variety of flowers.'
).

% --- Physical characteristics ---

length_mm(bumble_bee, 20).
length_range_mm(bumble_bee, 15, 25).

weight_kg(bumble_bee, 0.0002).

% --- Life history ---

lifespan_weeks_worker(bumble_bee, 6).
lifespan_years_queen(bumble_bee, 1).

offspring_count_queen_first_batch(bumble_bee, 8).
offspring_count_queen_first_batch_range(bumble_bee, 6, 12).

% --- Social behavior ---

social_structure(bumble_bee, eusocial).

social_caste(bumble_bee, queen).
social_caste(bumble_bee, worker).
social_caste(bumble_bee, drone).

typical_colony_size_range(bumble_bee, 50, 500).

% --- Communication ---

communication(bumble_bee, pheromone).
communication(bumble_bee, vibration).
communication(bumble_bee, buzz_pollination).

% --- Conservation ---

conservation_status(bumble_bee, 'LC').
conservation_authority(bumble_bee, 'IUCN').

population_trend(bumble_bee, decreasing).

threats(bumble_bee, pesticides).
threats(bumble_bee, habitat_loss).
threats(bumble_bee, climate_change).

% --- Behavior toward humans ---

wild(bumble_bee).
domesticated(bumble_bee, true).
domestication_status(bumble_bee, domesticated_insect).

normally_avoids_humans(bumble_bee, false).
dangerous_to_humans(bumble_bee, true).
dangerous_when_threatened(bumble_bee, true).

human_interaction_risk(bumble_bee, low).
friendly_to_humans(bumble_bee, false).

% Bumble bees are generally docile but will sting when threatened.

% --- Locomotion ---

speed_kmh(bumble_bee, 10).

can_fly(bumble_bee, true).

% --- Color variation ---

color_variation(bumble_bee, black_yellow_bands).

% --- Unique traits ---

unique_trait(
    bumble_bee,
    'Buzz pollination - vibrates flowers to release pollen.'
).

unique_trait(
    bumble_bee,
    'Can fly in cooler temperatures than honey bees.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(honey_bee, bumble_bee).

closely_related(honey_bee, bumble_bee).

not_same_subfamily(honey_bee, bumble_bee).
not_same_genus(honey_bee, bumble_bee).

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

potentially_dangerous_to_humans(honey_bee).
potentially_dangerous_to_humans(bumble_bee).

requires_caution_near_hive(honey_bee).
requires_caution_near_nest(bumble_bee).

% ============================================================
% END OF FILE
% ============================================================
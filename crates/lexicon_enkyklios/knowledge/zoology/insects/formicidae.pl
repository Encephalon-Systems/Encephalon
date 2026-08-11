% insects/formicidae.pl
%
% Formicidae knowledge base - Ants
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
:- multifile(nest_type/2).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(hunting_method/2).
:- multifile(colony_daily_prey_kg/2).
:- multifile(colony_daily_prey_range_kg/3).
:- multifile(length_mm_worker/2).
:- multifile(length_range_mm_worker/3).
:- multifile(length_mm_queen/2).
:- multifile(length_range_mm_queen/3).
:- multifile(weight_kg_worker/2).
:- multifile(lifespan_years_queen/2).
:- multifile(lifespan_years_queen_max/2).
:- multifile(lifespan_months_worker/2).
:- multifile(offspring_count_queen_daily/2).
:- multifile(offspring_count_queen_daily_range/3).
:- multifile(offspring_unit/2).
:- multifile(social_structure/2).
:- multifile(social_caste/2).
:- multifile(typical_colony_size_range/3).
:- multifile(colony_size_max/2).
:- multifile(migration_frequency_days/2).
:- multifile(migration_frequency_range_days/3).
:- multifile(communication/2).
:- multifile(communication_function/3).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(dangerous_when_swarming/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(can_fly/2).
:- multifile(flightless/2).
:- multifile(vision/2).
:- multifile(senses/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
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
:- multifile(requires_caution_around_swarms/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(formicidae, family).
taxon_rank(formicinae, subfamily).
taxon_rank(myrmicinae, subfamily).
taxon_rank(eciton, genus).
taxon_rank(camponotus, genus).
taxon_rank(formica, genus).

taxon_rank(eciton_burchellii, species).
taxon_rank(camponotus_pennsylvanicus, species).
taxon_rank(formica_rufa, species).

taxon_parent(formicinae, formicidae).
taxon_parent(myrmicinae, formicidae).
taxon_parent(eciton, myrmicinae).
taxon_parent(camponotus, formicinae).
taxon_parent(formica, formicinae).

taxon_parent(eciton_burchellii, eciton).
taxon_parent(camponotus_pennsylvanicus, camponotus).
taxon_parent(formica_rufa, formica).

% ============================================================
% ARMY ANT
% ============================================================

insect(army_ant).

common_name(army_ant, 'Army Ant').
scientific_name(army_ant, 'Eciton burchellii').

taxon(army_ant, formicidae).
taxon(army_ant, myrmicinae).
taxon(army_ant, eciton).
taxon(army_ant, eciton_burchellii).

family_name(army_ant, 'Formicidae').
subfamily_name(army_ant, 'Myrmicinae').
genus_name(army_ant, 'Eciton').
species_name(army_ant, 'Eciton burchellii').

% --- Classification ---

class_name(army_ant, 'Insecta').
order_name(army_ant, 'Hymenoptera').

% --- Distribution ---

continent(army_ant, 'Central America').
continent(army_ant, 'South America').

country(army_ant, 'Costa Rica').
country(army_ant, 'Panama').
country(army_ant, 'Brazil').
country(army_ant, 'Peru').

% --- Habitat ---

habitat_type(army_ant, 'Tropical_rainforest').

nest_type(army_ant, bivouac).
nest_type(army_ant, nomadic).

% --- Diet ---

diet_type(army_ant, carnivore).

diet_item(army_ant, ant).
diet_item(army_ant, termite).
diet_item(army_ant, beetle).
diet_item(army_ant, caterpillar).
diet_item(army_ant, spider).
diet_item(army_ant, scorpion).

diet_description(
    army_ant,
    'Carnivorous predator hunting in swarm raids, consuming a wide variety of arthropods.'
).

hunting_method(army_ant, swarm_raiding).

colony_daily_prey_kg(army_ant, 7).
colony_daily_prey_range_kg(army_ant, 5, 10).

% --- Physical characteristics ---

length_mm_worker(army_ant, 8).
length_range_mm_worker(army_ant, 6, 10).

length_mm_queen(army_ant, 25).
length_range_mm_queen(army_ant, 20, 30).

weight_kg_worker(army_ant, 0.00001).

% --- Life history ---

lifespan_years_queen(army_ant, 5).
lifespan_years_queen_max(army_ant, 10).

lifespan_months_worker(army_ant, 6).

offspring_count_queen_daily(army_ant, 250000).
offspring_count_queen_daily_range(army_ant, 200000, 300000).

offspring_unit(army_ant, egg).

% --- Social behavior ---

social_structure(army_ant, highly_complex_eusocial).

social_caste(army_ant, queen).
social_caste(army_ant, worker).
social_caste(army_ant, soldier).

typical_colony_size_range(army_ant, 500000, 1000000).
colony_size_max(army_ant, 1500000).

migration_frequency_days(army_ant, 18).
migration_frequency_range_days(army_ant, 15, 20).

% --- Communication ---

communication(army_ant, pheromone).
communication(army_ant, tactile).
communication(army_ant, stridulation).

communication_function(army_ant, pheromone, trail_following).
communication_function(army_ant, pheromone, alarm).
communication_function(army_ant, tactile, recruitment).
communication_function(army_ant, stridulation, alarm).

% --- Conservation ---

conservation_status(army_ant, 'LC').
conservation_authority(army_ant, 'IUCN').

population_trend(army_ant, unknown).

threats(army_ant, habitat_loss).

% --- Behavior toward humans ---

wild(army_ant).
domesticated(army_ant, false).

normally_avoids_humans(army_ant, false).
dangerous_to_humans(army_ant, true).
dangerous_when_threatened(army_ant, true).
dangerous_when_swarming(army_ant, true).

human_interaction_risk(army_ant, moderate).

friendly_to_humans(army_ant, false).

% Army ants can deliver painful stings and bites.
% They do not form permanent nests but create temporary bivouacs.

% --- Locomotion ---

can_fly(army_ant, false).
flightless(army_ant, true).

% --- Sensory ---

vision(army_ant, blind).
senses(army_ant, pheromone_detection).
senses(army_ant, vibration_detection).

% --- Color variation ---

color_variation(army_ant, reddish_brown).

distinctive_marking(army_ant, large_mandibles).

% --- Unique traits ---

unique_trait(
    army_ant,
    'Nomadic lifestyle - no permanent nest, moves every 15-20 days.'
).

unique_trait(
    army_ant,
    'Form living bridges with their bodies to cross gaps.'
).

unique_trait(
    army_ant,
    'Workers are completely blind, relying on chemical and tactile cues.'
).

unique_trait(
    army_ant,
    'Follow complex chemical pheromone trails for foraging and migration.'
).

unique_trait(
    army_ant,
    'Highly coordinated swarm raids can overwhelm large prey.'
).

% ============================================================
% CARPENTER ANT
% ============================================================

insect(carpenter_ant).

common_name(carpenter_ant, 'Carpenter Ant').
scientific_name(carpenter_ant, 'Camponotus pennsylvanicus').

taxon(carpenter_ant, formicidae).
taxon(carpenter_ant, formicinae).
taxon(carpenter_ant, camponotus).
taxon(carpenter_ant, camponotus_pennsylvanicus).

family_name(carpenter_ant, 'Formicidae').
subfamily_name(carpenter_ant, 'Formicinae').
genus_name(carpenter_ant, 'Camponotus').
species_name(carpenter_ant, 'Camponotus pennsylvanicus').

% --- Classification ---

class_name(carpenter_ant, 'Insecta').
order_name(carpenter_ant, 'Hymenoptera').

% --- Distribution ---

continent(carpenter_ant, 'North America').

country(carpenter_ant, 'USA').
country(carpenter_ant, 'Canada').

% --- Habitat ---

habitat_type(carpenter_ant, 'Forest').
habitat_type(carpenter_ant, 'Woodland').
habitat_type(carpenter_ant, 'Urban_area').

nest_type(carpenter_ant, wood).
nest_type(carpenter_ant, dead_tree).

% --- Diet ---

diet_type(carpenter_ant, omnivore).

diet_item(carpenter_ant, insect).
diet_item(carpenter_ant, honeydew).
diet_item(carpenter_ant, nectar).
diet_item(carpenter_ant, sap).

diet_description(
    carpenter_ant,
    'Omnivorous diet including insects, honeydew, and plant sugars.'
).

% --- Physical characteristics ---

length_mm_worker(carpenter_ant, 12).
length_range_mm_worker(carpenter_ant, 8, 15).

length_mm_queen(carpenter_ant, 18).

% --- Life history ---

lifespan_years_queen(carpenter_ant, 15).
lifespan_years_queen_max(carpenter_ant, 20).

lifespan_months_worker(carpenter_ant, 18).

% --- Social behavior ---

social_structure(carpenter_ant, eusocial).

social_caste(carpenter_ant, queen).
social_caste(carpenter_ant, worker).
social_caste(carpenter_ant, major).

typical_colony_size_range(carpenter_ant, 3000, 10000).

% --- Communication ---

communication(carpenter_ant, pheromone).
communication(carpenter_ant, tactile).

% --- Conservation ---

conservation_status(carpenter_ant, 'LC').

% --- Behavior toward humans ---

wild(carpenter_ant).
domesticated(carpenter_ant, false).

normally_avoids_humans(carpenter_ant, false).
dangerous_to_humans(carpenter_ant, true).
dangerous_when_threatened(carpenter_ant, true).

human_interaction_risk(carpenter_ant, moderate).

friendly_to_humans(carpenter_ant, false).

% Carpenter ants can bite and spray formic acid when threatened.
% They are known to damage wooden structures.

% --- Color variation ---

color_variation(carpenter_ant, black).
color_variation(carpenter_ant, dark_brown).

distinctive_marking(carpenter_ant, large_size).
distinctive_marking(carpenter_ant, round_thorax).

% --- Unique traits ---

unique_trait(
    carpenter_ant,
    'Excavates wood to create nests - does not eat wood.'
).

unique_trait(
    carpenter_ant,
    'Forms large polydomous colonies with multiple nest sites.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(army_ant, carpenter_ant).

closely_related(army_ant, carpenter_ant).

not_same_subfamily(army_ant, carpenter_ant).
not_same_genus(army_ant, carpenter_ant).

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

potentially_dangerous_to_humans(army_ant).
potentially_dangerous_to_humans(carpenter_ant).

requires_caution_around_swarms(army_ant).

% ============================================================
% END OF FILE
% ============================================================
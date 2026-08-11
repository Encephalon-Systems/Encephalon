% mammals/canidae.pl
%
% Canidae knowledge base
% Purpose:
%   Structured zoological facts for Lexicon Grammaticae.
%
% Design principles:
%   - Keep taxonomic ranks explicit.
%   - Prefer structured values over descriptive strings.
%   - Separate factual properties from prose descriptions.
%   - Use relationships instead of embedding relationships in sentences.
%   - Avoid unsupported universal claims.
%
% NOTE:
%   Source citations and confidence metadata can be added later.
%   Values that vary substantially by population, sex, subspecies,
%   individual, or source should eventually carry qualifiers.

% ============================================================
% MULTIFILE DECLARATIONS
% ============================================================
%
% Every predicate defined in this file that may also be defined
% in other species files must be declared multifile here so
% Scryer accumulates clauses instead of overwriting them.

:- multifile(taxon_rank/2).
:- multifile(taxon_parent/2).
:- multifile(common_name/2).
:- multifile(scientific_name/2).
:- multifile(alternative_scientific_name/2).
:- multifile(taxon/2).
:- multifile(family_name/2).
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
:- multifile(hunting_style/2).
:- multifile(hunting_success_rate/2).
:- multifile(hunting_success_rate_unit/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_male/2).
:- multifile(weight_kg_female/2).
:- multifile(height_m/2).
:- multifile(length_m/2).
:- multifile(tail_length_m/2).
:- multifile(lifespan_years/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(weaning_age_months/2).
:- multifile(social_structure/2).
:- multifile(typical_pack_size_range/3).
:- multifile(pack_leadership/2).
:- multifile(territory_size_sqkm_range/3).
:- multifile(sleep_hours/2).
:- multifile(communication/2).
:- multifile(communication_function/3).
:- multifile(howl_range_km/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(normally_avoids_humans/2).
:- multifile(human_interaction_risk/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(dangerous_when_cornered/2).
:- multifile(friendly_to_humans/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(threats/2).
:- multifile(conservation_status_applicable/1).
:- multifile(speed_kmh/2).
:- multifile(endurance_distance_km/2).
:- multifile(endurance_gait/2).
:- multifile(jump_distance_m/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(adaptation/2).
:- multifile(mammal/1).
:- multifile(same_family/2).
:- multifile(same_genus/2).
:- multifile(closely_related/2).
:- multifile(not_same_genus/2).
:- multifile(same_taxon_rank/3).
:- multifile(species_of/2).
:- multifile(family_of/2).
:- multifile(genus_of/2).
:- multifile(is_family/1).
:- multifile(is_genus/1).
:- multifile(is_species/1).
:- multifile(is_subspecies/1).
:- multifile(wild_animal/1).
:- multifile(not_domesticated/1).
:- multifile(potentially_dangerous_to_humans/1).
:- multifile(requires_wild_animal_caution/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(canidae, family).
taxon_rank(canis, genus).
taxon_rank(vulpes, genus).
taxon_rank(canis_lupus, species).
taxon_rank(canis_familiaris, species).
taxon_rank(canis_lupus_familiaris, subspecies).
taxon_rank(vulpes_vulpes, species).

taxon_parent(canis, canidae).
taxon_parent(vulpes, canidae).

taxon_parent(canis_lupus, canis).
taxon_parent(canis_familiaris, canis).
taxon_parent(canis_lupus_familiaris, canis_lupus).
taxon_parent(vulpes_vulpes, vulpes).

% ============================================================
% GRAY WOLF
% ============================================================

mammal(gray_wolf).

common_name(gray_wolf, 'Gray Wolf').
scientific_name(gray_wolf, 'Canis lupus').

taxon(gray_wolf, canidae).
taxon(gray_wolf, canis).
taxon(gray_wolf, canis_lupus).

family_name(gray_wolf, 'Canidae').
genus_name(gray_wolf, 'Canis').
species_name(gray_wolf, 'Canis lupus').

% --- Classification ---

class_name(gray_wolf, 'Mammalia').
order_name(gray_wolf, 'Carnivora').

% --- Distribution ---

continent(gray_wolf, 'North America').
continent(gray_wolf, 'Europe').
continent(gray_wolf, 'Asia').

% --- Habitat ---

habitat_type(gray_wolf, 'Forest').
habitat_type(gray_wolf, 'Grassland').
habitat_type(gray_wolf, 'Tundra').
habitat_type(gray_wolf, 'Mountains').

% --- Diet ---

diet_type(gray_wolf, carnivore).

diet_item(gray_wolf, deer).
diet_item(gray_wolf, moose).
diet_item(gray_wolf, elk).
diet_item(gray_wolf, bison).
diet_item(gray_wolf, beaver).
diet_item(gray_wolf, rabbit).
diet_item(gray_wolf, rodent).
diet_item(gray_wolf, bird).
diet_item(gray_wolf, carrion).

diet_description(
    gray_wolf,
    'Primarily consumes mammals and may also consume birds, smaller animals, and carrion.'
).

daily_food_kg(gray_wolf, 5).

% --- Hunting ---

hunting_style(gray_wolf, cooperative_pack_hunting).

hunting_success_rate(gray_wolf, 20).
hunting_success_rate_unit(gray_wolf, percent).

% NOTE:
% Hunting success varies considerably by prey, location, season,
% pack composition, and methodology. This value should eventually
% carry a source and population/context qualifier.

% --- Physical characteristics ---

weight_kg(gray_wolf, 40).
weight_range_kg(gray_wolf, 20, 60).

weight_kg_male(gray_wolf, 45).
weight_kg_female(gray_wolf, 35).

height_m(gray_wolf, 0.8).
length_m(gray_wolf, 1.6).
tail_length_m(gray_wolf, 0.5).

% --- Life history ---

lifespan_years(gray_wolf, 10).

gestation_days(gray_wolf, 63).

offspring_count_range(gray_wolf, 4, 6).
offspring_unit(gray_wolf, pups).

birth_weight_kg(gray_wolf, 0.5).

weaning_age_months(gray_wolf, 2).

% --- Social behavior ---

social_structure(gray_wolf, pack).

typical_pack_size_range(gray_wolf, 5, 12).

% Avoid treating the outdated "alpha pair" concept as a universal
% description of wild wolf social organization.
pack_leadership(gray_wolf, breeding_pair).

territory_size_sqkm_range(gray_wolf, 100, 1000).

sleep_hours(gray_wolf, 8).

% --- Communication ---

communication(gray_wolf, howl).
communication(gray_wolf, bark).
communication(gray_wolf, growl).
communication(gray_wolf, body_language).
communication(gray_wolf, facial_expression).

communication_function(gray_wolf, howl, long_distance_communication).
communication_function(gray_wolf, bark, warning_or_alert).
communication_function(gray_wolf, growl, threat_or_aggression_signal).

howl_range_km(gray_wolf, 10).

% NOTE:
% Effective howl distance depends on terrain, weather, background noise,
% and other environmental conditions.

% --- Behavior toward humans ---

wild(gray_wolf).
domesticated(gray_wolf, false).

normally_avoids_humans(gray_wolf, true).

human_interaction_risk(gray_wolf, context_dependent).

dangerous_when_threatened(gray_wolf, true).

dangerous_when_cornered(gray_wolf, true).

friendly_to_humans(gray_wolf, false).

% These predicates are intentionally separate.
% "Not normally aggressive toward humans" must NOT be interpreted
% as "friendly" or "safe."

% --- Conservation ---

conservation_status(gray_wolf, 'LC').
conservation_authority(gray_wolf, 'IUCN').

threats(gray_wolf, habitat_loss).
threats(gray_wolf, hunting).
threats(gray_wolf, trapping).
threats(gray_wolf, human_wildlife_conflict).

% --- Locomotion ---

speed_kmh(gray_wolf, 60).

endurance_distance_km(gray_wolf, 20).
endurance_gait(gray_wolf, trot).

jump_distance_m(gray_wolf, 5).

% --- Color variation ---

color_variation(gray_wolf, gray).
color_variation(gray_wolf, white).
color_variation(gray_wolf, black).
color_variation(gray_wolf, brown).

% ============================================================
% RED FOX
% ============================================================

mammal(red_fox).

common_name(red_fox, 'Red Fox').
scientific_name(red_fox, 'Vulpes vulpes').

taxon(red_fox, canidae).
taxon(red_fox, vulpes).
taxon(red_fox, vulpes_vulpes).

family_name(red_fox, 'Canidae').
genus_name(red_fox, 'Vulpes').
species_name(red_fox, 'Vulpes vulpes').

% --- Classification ---

class_name(red_fox, 'Mammalia').
order_name(red_fox, 'Carnivora').

% --- Distribution ---

continent(red_fox, 'North America').
continent(red_fox, 'Europe').
continent(red_fox, 'Asia').
continent(red_fox, 'Australia').

% --- Habitat ---

habitat_type(red_fox, 'Forest').
habitat_type(red_fox, 'Grassland').
habitat_type(red_fox, 'Urban areas').
habitat_type(red_fox, 'Desert').

% --- Diet ---

diet_type(red_fox, omnivore).

diet_item(red_fox, small_mammal).
diet_item(red_fox, bird).
diet_item(red_fox, insect).
diet_item(red_fox, fruit).
diet_item(red_fox, berry).

diet_description(
    red_fox,
    'An opportunistic omnivore with a broad and variable diet.'
).

daily_food_kg(red_fox, 1).

% --- Hunting ---

hunting_style(red_fox, solitary).

hunting_technique(red_fox, pouncing).

hunting_technique_description(
    red_fox,
    'May leap into the air and pounce onto prey concealed beneath snow or vegetation.'
).

% --- Physical characteristics ---

weight_kg(red_fox, 6).

weight_kg_male(red_fox, 7).
weight_kg_female(red_fox, 5).

height_m(red_fox, 0.4).
length_m(red_fox, 0.9).
tail_length_m(red_fox, 0.4).

% --- Life history ---

lifespan_years(red_fox, 5).

gestation_days(red_fox, 52).

offspring_count_range(red_fox, 4, 5).
offspring_unit(red_fox, kits).

birth_weight_kg(red_fox, 0.1).

weaning_age_months(red_fox, 1.5).

% --- Social behavior ---

social_structure(red_fox, solitary_or_family_group).

territorial(red_fox, true).

territory_size_sqkm_range(red_fox, 2, 8).

% --- Conservation ---

conservation_status(red_fox, 'LC').
conservation_authority(red_fox, 'IUCN').

threats(red_fox, hunting).
threats(red_fox, road_traffic).

% --- Behavior and adaptations ---

adaptation(red_fox, urban_environment).
adaptation(red_fox, pouncing_hunting).

unique_trait(
    red_fox,
    'Bushy tail used for balance, communication, and insulation.'
).

% --- Locomotion ---

speed_kmh(red_fox, 50).

jump_distance_m(red_fox, 3).

% --- Color and markings ---

color_variation(red_fox, reddish_orange).
color_variation(red_fox, black).
color_variation(red_fox, silver).

distinctive_marking(
    red_fox,
    white_tipped_tail
).

% ============================================================
% DOMESTIC DOG
% ============================================================

mammal(domestic_dog).

common_name(domestic_dog, 'Domestic Dog').

% Canis familiaris is a commonly used scientific name.
% Canis lupus familiaris is also used for the domestic dog.
scientific_name(domestic_dog, 'Canis familiaris').
alternative_scientific_name(
    domestic_dog,
    'Canis lupus familiaris'
).

taxon(domestic_dog, canidae).
taxon(domestic_dog, canis).

family_name(domestic_dog, 'Canidae').
genus_name(domestic_dog, 'Canis').

class_name(domestic_dog, 'Mammalia').
order_name(domestic_dog, 'Carnivora').

% --- Relationship to gray wolf ---

domesticated(domestic_dog, true).

domestication_status(domestic_dog, domesticated_canid).

close_relative(domestic_dog, gray_wolf).

shared_genus(domestic_dog, gray_wolf, canis).
shared_family(domestic_dog, gray_wolf, canidae).

% Domestic dogs are commonly classified as a domesticated form
% or subspecies of Canis lupus, depending on taxonomic convention.
taxonomic_relationship(
    domestic_dog,
    gray_wolf,
    domesticated_form_or_subspecies
).

common_ancestor(domestic_dog, gray_wolf, true).

% --- Distribution ---

continent(domestic_dog, worldwide).

% --- Habitat ---

habitat_type(domestic_dog, domestic).

% --- Diet ---

diet_type(domestic_dog, omnivore).

diet_description(
    domestic_dog,
    'Domestic dogs are omnivorous and can consume a varied diet.'
).

% --- Physical characteristics ---

% Breed variation makes a single average misleading.
weight_range_kg(domestic_dog, 1, 90).

weight_is_highly_breed_dependent(domestic_dog, true).

% --- Life history ---

lifespan_years(domestic_dog, 13).

gestation_days(domestic_dog, 63).

offspring_count_range(domestic_dog, 1, 12).
offspring_unit(domestic_dog, puppies).

% --- Behavior ---

social_structure(domestic_dog, human_social_group).

% --- Human relationship ---

relationship_to_humans(domestic_dog, domesticated_companion).

human_bond(domestic_dog, true).

% --- Conservation ---

% Domestic dogs are not assigned an IUCN wild-species conservation
% category in the same manner as wild species.
conservation_status_applicable(domestic_dog, false).

% --- Notable facts ---

unique_trait(
    domestic_dog,
    'One of the earliest animals domesticated by humans.'
).

% Breed count and cognitive-language claims should be represented
% with sources and definitions before being treated as authoritative.
% Do not encode "understands 250 words" as a universal fact.

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(gray_wolf, domestic_dog).
same_genus(gray_wolf, domestic_dog).

same_family(gray_wolf, red_fox).
same_family(red_fox, domestic_dog).

closely_related(gray_wolf, domestic_dog).

not_same_genus(gray_wolf, red_fox).
not_same_genus(red_fox, domestic_dog).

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

% These rules allow the engine to distinguish statements such as:
%
%   "Canidae is a family."        -> true
%   "Canidae is a species."       -> false
%
% This is important for validating LM-generated responses.

is_family(X) :-
    taxon_rank(X, family).

is_genus(X) :-
    taxon_rank(X, genus).

is_species(X) :-
    taxon_rank(X, species).

is_subspecies(X) :-
    taxon_rank(X, subspecies).

% ============================================================
% HUMAN-SAFETY INTERPRETATION HELPERS
% ============================================================

% These predicates deliberately avoid equating "normally avoids humans"
% with "safe" or "friendly."

wild_animal(X) :-
    wild(X).

not_domesticated(X) :-
    domesticated(X, false).

potentially_dangerous_to_humans(gray_wolf).

requires_wild_animal_caution(gray_wolf).

% ============================================================
% END OF FILE
% ============================================================
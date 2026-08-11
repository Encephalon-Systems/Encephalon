% birds/spheniscidae.pl
%
% Spheniscidae knowledge base - Penguins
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
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(daily_food_kg/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_male/2).
:- multifile(weight_kg_female/2).
:- multifile(height_m/2).
:- multifile(height_range_m/3).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(fledging_days/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_structure/2).
:- multifile(typical_colony_size/2).
:- multifile(colony_size_max/2).
:- multifile(activity_pattern/2).
:- multifile(huddling_behavior/1).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_size/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(normally_avoids_humans/2).
:- multifile(human_interaction_risk/2).
:- multifile(dangerous_to_humans/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh_swim/2).
:- multifile(speed_kmh_walk/2).
:- multifile(can_fly/2).
:- multifile(flightless/2).
:- multifile(dive_depth_max_m/2).
:- multifile(breath_hold_max_min/2).
:- multifile(communication/2).
:- multifile(vocalization_description/2).
:- multifile(plumage_color/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(bird/1).
:- multifile(same_family/2).
:- multifile(same_subfamily/2).
:- multifile(same_genus/2).
:- multifile(closely_related/2).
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

taxon_rank(spheniscidae, family).
taxon_rank(spheniscinae, subfamily).
taxon_rank(aptenodytes, genus).
taxon_rank(pygoscelis, genus).
taxon_rank(spheniscus, genus).

taxon_rank(aptenodytes_forsteri, species).
taxon_rank(aptenodytes_patagonicus, species).
taxon_rank(pygoscelis_adeliae, species).
taxon_rank(spheniscus_magellanicus, species).

taxon_parent(spheniscinae, spheniscidae).
taxon_parent(aptenodytes, spheniscinae).
taxon_parent(pygoscelis, spheniscinae).
taxon_parent(spheniscus, spheniscinae).

taxon_parent(aptenodytes_forsteri, aptenodytes).
taxon_parent(aptenodytes_patagonicus, aptenodytes).
taxon_parent(pygoscelis_adeliae, pygoscelis).
taxon_parent(spheniscus_magellanicus, spheniscus).

% ============================================================
% EMPEROR PENGUIN
% ============================================================

bird(emperor_penguin).

common_name(emperor_penguin, 'Emperor Penguin').
scientific_name(emperor_penguin, 'Aptenodytes forsteri').

taxon(emperor_penguin, spheniscidae).
taxon(emperor_penguin, spheniscinae).
taxon(emperor_penguin, aptenodytes).
taxon(emperor_penguin, aptenodytes_forsteri).

family_name(emperor_penguin, 'Spheniscidae').
subfamily_name(emperor_penguin, 'Spheniscinae').
genus_name(emperor_penguin, 'Aptenodytes').
species_name(emperor_penguin, 'Aptenodytes forsteri').

% --- Classification ---

class_name(emperor_penguin, 'Aves').
order_name(emperor_penguin, 'Sphenisciformes').

% --- Distribution ---

continent(emperor_penguin, 'Antarctica').

% --- Habitat ---

habitat_type(emperor_penguin, 'Sea_ice').
habitat_type(emperor_penguin, 'Coastal').
habitat_type(emperor_penguin, 'Antarctic_waters').

% --- Diet ---

diet_type(emperor_penguin, carnivore).

diet_item(emperor_penguin, fish).
diet_item(emperor_penguin, krill).
diet_item(emperor_penguin, squid).
diet_item(emperor_penguin, crustacean).

diet_description(
    emperor_penguin,
    'Carnivore feeding on fish, krill, and squid.'
).

daily_food_kg(emperor_penguin, 5).

% --- Physical characteristics ---

weight_kg(emperor_penguin, 40).
weight_range_kg(emperor_penguin, 30, 45).

weight_kg_male(emperor_penguin, 40).
weight_kg_female(emperor_penguin, 35).

height_m(emperor_penguin, 1.2).
height_range_m(emperor_penguin, 1.0, 1.3).

% --- Life history ---

lifespan_years(emperor_penguin, 20).
lifespan_years_max(emperor_penguin, 30).

clutch_size_range(emperor_penguin, 1, 1).
offspring_unit(emperor_penguin, egg).

incubation_days(emperor_penguin, 65).  % Male incubates

fledging_days(emperor_penguin, 150).

sexual_maturity_years_female(emperor_penguin, 4).
sexual_maturity_years_male(emperor_penguin, 5).

% --- Social behavior ---

social_structure(emperor_penguin, large_colonies).

typical_colony_size(emperor_penguin, thousands).
colony_size_max(emperor_penguin, 20000).

activity_pattern(emperor_penguin, diurnal).

huddling_behavior(emperor_penguin, true).

% --- Conservation ---

conservation_status(emperor_penguin, 'NT').
conservation_authority(emperor_penguin, 'IUCN').

population_size(emperor_penguin, 600000).
population_trend(emperor_penguin, decreasing).

threats(emperor_penguin, climate_change).
threats(emperor_penguin, sea_ice_loss).

% --- Behavior toward humans ---

wild(emperor_penguin).
domesticated(emperor_penguin, false).

normally_avoids_humans(emperor_penguin, false).
human_interaction_risk(emperor_penguin, low).
dangerous_to_humans(emperor_penguin, false).
friendly_to_humans(emperor_penguin, false).

% Emperor penguins have no natural fear of humans due to
% lack of land predators in Antarctica.

% --- Locomotion ---

speed_kmh_swim(emperor_penguin, 36).
speed_kmh_walk(emperor_penguin, 2).

can_fly(emperor_penguin, false).
flightless(emperor_penguin, true).

dive_depth_max_m(emperor_penguin, 500).
breath_hold_max_min(emperor_penguin, 20).

% --- Communication ---

communication(emperor_penguin, vocalization).
communication(emperor_penguin, body_language).

vocalization_description(
    emperor_penguin,
    'Complex vocalizations used for individual recognition.'
).

% --- Plumage ---

plumage_color(emperor_penguin, black_back).
plumage_color(emperor_penguin, white_belly).
plumage_color(emperor_penguin, yellow_gold_ear_patches).

distinctive_marking(emperor_penguin, yellow_orange_patches_on_head).
distinctive_marking(emperor_penguin, counter_shading).

% --- Unique traits ---

unique_trait(
    emperor_penguin,
    'Largest penguin species.'
).

unique_trait(
    emperor_penguin,
    'Male incubates the single egg for 65 days during Antarctic winter.'
).

unique_trait(
    emperor_penguin,
    'Can dive to depths of 500 meters.'
).

unique_trait(
    emperor_penguin,
    'Can hold breath for up to 20 minutes.'
).

unique_trait(
    emperor_penguin,
    'Huddle together in massive groups for warmth during extreme cold.'
).

% ============================================================
% KING PENGUIN
% ============================================================

bird(king_penguin).

common_name(king_penguin, 'King Penguin').
scientific_name(king_penguin, 'Aptenodytes patagonicus').

taxon(king_penguin, spheniscidae).
taxon(king_penguin, spheniscinae).
taxon(king_penguin, aptenodytes).
taxon(king_penguin, aptenodytes_patagonicus).

family_name(king_penguin, 'Spheniscidae').
subfamily_name(king_penguin, 'Spheniscinae').
genus_name(king_penguin, 'Aptenodytes').
species_name(king_penguin, 'Aptenodytes patagonicus').

% --- Classification ---

class_name(king_penguin, 'Aves').
order_name(king_penguin, 'Sphenisciformes').

% --- Distribution ---

continent(king_penguin, 'South America').
continent(king_penguin, 'Antarctica').
continent(king_penguin, 'Subantarctic_islands').

country(king_penguin, 'Falkland_Islands').
country(king_penguin, 'South_Georgia').

% --- Habitat ---

habitat_type(king_penguin, 'Coastal').
habitat_type(king_penguin, 'Subantarctic_islands').
habitat_type(king_penguin, 'Temperate_waters').

% --- Diet ---

diet_type(king_penguin, carnivore).

diet_item(king_penguin, fish).
diet_item(king_penguin, krill).
diet_item(king_penguin, squid).

diet_description(
    king_penguin,
    'Carnivore feeding primarily on fish and krill.'
).

% --- Physical characteristics ---

weight_kg(king_penguin, 14).
weight_range_kg(king_penguin, 10, 18).

height_m(king_penguin, 0.9).
height_range_m(king_penguin, 0.8, 1.0).

% --- Life history ---

lifespan_years(king_penguin, 25).
lifespan_years_max(king_penguin, 30).

clutch_size_range(king_penguin, 1, 1).
offspring_unit(king_penguin, egg).

incubation_days(king_penguin, 55).

fledging_days(king_penguin, 150).

% --- Social behavior ---

social_structure(king_penguin, large_colonies).

activity_pattern(king_penguin, diurnal).

% --- Conservation ---

conservation_status(king_penguin, 'LC').
conservation_authority(king_penguin, 'IUCN').

population_trend(king_penguin, increasing).

threats(king_penguin, climate_change).

% --- Behavior toward humans ---

wild(king_penguin).
domesticated(king_penguin, false).

normally_avoids_humans(king_penguin, false).
human_interaction_risk(king_penguin, low).

% --- Locomotion ---

can_fly(king_penguin, false).
flightless(king_penguin, true).

dive_depth_max_m(king_penguin, 300).
breath_hold_max_min(king_penguin, 15).

% --- Plumage ---

plumage_color(king_penguin, black_back).
plumage_color(king_penguin, white_belly).
plumage_color(king_penguin, orange_gold_ear_patches).

distinctive_marking(king_penguin, bright_orange_gold_patches).

% --- Unique traits ---

unique_trait(
    king_penguin,
    'Second largest penguin species.'
).

unique_trait(
    king_penguin,
    'Bright orange-gold ear and neck patches.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(emperor_penguin, king_penguin).
same_subfamily(emperor_penguin, king_penguin).

same_genus(emperor_penguin, king_penguin).

closely_related(emperor_penguin, king_penguin).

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

% Penguins are not dangerous to humans.

% ============================================================
% END OF FILE
% ============================================================
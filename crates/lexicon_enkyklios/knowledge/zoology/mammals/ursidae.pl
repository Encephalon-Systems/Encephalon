% mammals/ursidae.pl
%
% Ursidae knowledge base - Bears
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
:- multifile(height_m/2).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(claw_length_cm/2).
:- multifile(claw_length_range_cm/3).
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
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(hibernation/1).
:- multifile(hibernation_months/2).
:- multifile(hibernation_month_range/3).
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
:- multifile(dangerous_when_cornered/2).
:- multifile(dangerous_when_surprised/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh/2).
:- multifile(swim_ability/1).
:- multifile(swim_speed_kmh/2).
:- multifile(swim_distance_km/2).
:- multifile(breath_hold_min/2).
:- multifile(climb_ability/1).
:- multifile(climb_ability_cubs/1).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(mammal/1).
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
:- multifile(potentially_dangerous_to_humans/1).
:- multifile(requires_wild_animal_caution/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(ursidae, family).
taxon_rank(ursinae, subfamily).
taxon_rank(ursus, genus).
taxon_rank(ailuropoda, genus).
taxon_rank(melursus, genus).

taxon_rank(ursus_arctos, species).
taxon_rank(ursus_maritimus, species).
taxon_rank(ursus_americanus, species).
taxon_rank(ailuropoda_melanoleuca, species).
taxon_rank(melursus_ursinus, species).

taxon_parent(ursinae, ursidae).
taxon_parent(ursus, ursinae).
taxon_parent(ailuropoda, ursinae).
taxon_parent(melursus, ursinae).

taxon_parent(ursus_arctos, ursus).
taxon_parent(ursus_maritimus, ursus).
taxon_parent(ursus_americanus, ursus).
taxon_parent(ailuropoda_melanoleuca, ailuropoda).
taxon_parent(melursus_ursinus, melursus).

% ============================================================
% BROWN BEAR (GRIZZLY)
% ============================================================

mammal(brown_bear).

common_name(brown_bear, 'Brown Bear').
common_name(brown_bear, 'Grizzly Bear').
scientific_name(brown_bear, 'Ursus arctos').

taxon(brown_bear, ursidae).
taxon(brown_bear, ursinae).
taxon(brown_bear, ursus).
taxon(brown_bear, ursus_arctos).

family_name(brown_bear, 'Ursidae').
subfamily_name(brown_bear, 'Ursinae').
genus_name(brown_bear, 'Ursus').
species_name(brown_bear, 'Ursus arctos').

% --- Classification ---

class_name(brown_bear, 'Mammalia').
order_name(brown_bear, 'Carnivora').

% --- Distribution ---

continent(brown_bear, 'North America').
continent(brown_bear, 'Europe').
continent(brown_bear, 'Asia').

country(brown_bear, 'USA').
country(brown_bear, 'Canada').
country(brown_bear, 'Russia').
country(brown_bear, 'Finland').
country(brown_bear, 'Romania').

% --- Habitat ---

habitat_type(brown_bear, 'Forest').
habitat_type(brown_bear, 'Mountains').
habitat_type(brown_bear, 'Tundra').
habitat_type(brown_bear, 'Taiga').

elevation_max_m(brown_bear, 5000).

% --- Diet ---

diet_type(brown_bear, omnivore).

diet_item(brown_bear, berry).
diet_item(brown_bear, nut).
diet_item(brown_bear, root).
diet_item(brown_bear, fish).
diet_item(brown_bear, small_mammal).
diet_item(brown_bear, carrion).
diet_item(brown_bear, insect).

diet_description(
    brown_bear,
    'Omnivore with diet varying seasonally from vegetation to fish and meat.'
).

daily_food_kg(brown_bear, 20).
daily_food_kg_max(brown_bear, 40).  % Before hibernation

% --- Physical characteristics ---

weight_kg(brown_bear, 350).
weight_range_kg(brown_bear, 200, 600).

weight_kg_male(brown_bear, 350).
weight_range_kg_male(brown_bear, 250, 600).

weight_kg_female(brown_bear, 200).
weight_range_kg_female(brown_bear, 150, 300).

height_m(brown_bear, 1.5).  % Shoulder height
length_m(brown_bear, 2.5).
length_range_m(brown_bear, 2.0, 3.0).

claw_length_cm(brown_bear, 8).
claw_length_range_cm(brown_bear, 5, 10).

% --- Life history ---

lifespan_years(brown_bear, 25).
lifespan_years_wild(brown_bear, 20).

gestation_days(brown_bear, 210).  % Includes delayed implantation

offspring_count_range(brown_bear, 1, 3).
offspring_unit(brown_bear, cub).

birth_weight_kg(brown_bear, 0.5).
birth_weight_range_kg(brown_bear, 0.3, 0.7).

weaning_age_months(brown_bear, 18).

sexual_maturity_years_female(brown_bear, 4).
sexual_maturity_years_male(brown_bear, 6).

% --- Social behavior ---

social_structure(brown_bear, solitary).

territory_size_sqkm(brown_bear, 200).
territory_size_range_sqkm(brown_bear, 50, 500).

activity_pattern(brown_bear, diurnal_crepuscular).

hibernation(brown_bear, true).
hibernation_months(brown_bear, 6).
hibernation_month_range(brown_bear, 5, 7).

% --- Conservation ---

conservation_status(brown_bear, 'LC').
conservation_authority(brown_bear, 'IUCN').

population_size(brown_bear, 200000).
population_trend(brown_bear, stable).

threats(brown_bear, habitat_loss).
threats(brown_bear, poaching).
threats(brown_bear, human_bear_conflict).

% --- Behavior toward humans ---

wild(brown_bear).
domesticated(brown_bear, false).

normally_avoids_humans(brown_bear, true).
dangerous_to_humans(brown_bear, true).
dangerous_when_threatened(brown_bear, true).
dangerous_when_cornered(brown_bear, true).
dangerous_when_surprised(brown_bear, true).

human_interaction_risk(brown_bear, high).

friendly_to_humans(brown_bear, false).

% Bears are unpredictable and can be extremely dangerous when
% threatened, cornered, or surprised.

% --- Locomotion ---

speed_kmh(brown_bear, 56).

swim_ability(brown_bear, true).
climb_ability_cubs(brown_bear, true).

% --- Communication ---

communication(brown_bear, growl).
communication(brown_bear, roar).
communication(brown_bear, scent_marking).

% --- Color variation ---

color_variation(brown_bear, brown).
color_variation(brown_bear, blonde).
color_variation(brown_bear, dark_brown).

distinctive_marking(brown_bear, shoulder_hump).
distinctive_marking(brown_bear, long_claws).

% --- Unique traits ---

unique_trait(
    brown_bear,
    'Hibernates during winter months - up to 7 months.'
).

unique_trait(
    brown_bear,
    'Excellent sense of smell - can detect carrion from kilometers away.'
).

unique_trait(
    brown_bear,
    'Can run at 56 km/h despite their size.'
).

unique_trait(
    brown_bear,
    'Powerful shoulder hump of muscle used for digging and fighting.'
).

unique_trait(
    brown_bear,
    'Can stand and walk on hind legs.'
).

% ============================================================
% POLAR BEAR
% ============================================================

mammal(polar_bear).

common_name(polar_bear, 'Polar Bear').
scientific_name(polar_bear, 'Ursus maritimus').

taxon(polar_bear, ursidae).
taxon(polar_bear, ursinae).
taxon(polar_bear, ursus).
taxon(polar_bear, ursus_maritimus).

family_name(polar_bear, 'Ursidae').
subfamily_name(polar_bear, 'Ursinae').
genus_name(polar_bear, 'Ursus').
species_name(polar_bear, 'Ursus maritimus').

% --- Classification ---

class_name(polar_bear, 'Mammalia').
order_name(polar_bear, 'Carnivora').

% --- Distribution ---

continent(polar_bear, 'Arctic').

country(polar_bear, 'Canada').
country(polar_bear, 'Russia').
country(polar_bear, 'Greenland').
country(polar_bear, 'Norway').

% --- Habitat ---

habitat_type(polar_bear, 'Arctic_sea_ice').
habitat_type(polar_bear, 'Coastal_areas').

% --- Diet ---

diet_type(polar_bear, carnivore).

diet_item(polar_bear, seal).
diet_item(polar_bear, fish).
diet_item(polar_bear, carrion).

diet_description(
    polar_bear,
    'Carnivore primarily hunting seals from sea ice.'
).

daily_food_kg(polar_bear, 10).
daily_food_kg_max(polar_bear, 50).  % After long fast

% --- Physical characteristics ---

weight_kg(polar_bear, 600).
weight_range_kg(polar_bear, 400, 800).

weight_kg_male(polar_bear, 600).
weight_kg_female(polar_bear, 300).

height_m(polar_bear, 1.6).  % Shoulder height
length_m(polar_bear, 2.8).

% --- Life history ---

lifespan_years(polar_bear, 25).

gestation_days(polar_bear, 210).  % Includes delayed implantation

offspring_count_range(polar_bear, 1, 2).
offspring_unit(polar_bear, cub).

birth_weight_kg(polar_bear, 0.6).

weaning_age_months(polar_bear, 24).

sexual_maturity_years_female(polar_bear, 5).
sexual_maturity_years_male(polar_bear, 6).

% --- Social behavior ---

social_structure(polar_bear, solitary).

territory_size_sqkm(polar_bear, 1000).
territory_size_range_sqkm(polar_bear, 100, 5000).

activity_pattern(polar_bear, diurnal).

% --- Conservation ---

conservation_status(polar_bear, 'VU').
conservation_authority(polar_bear, 'IUCN').

population_size(polar_bear, 26000).
population_size_range(polar_bear, 22000, 31000).
population_trend(polar_bear, decreasing).

threats(polar_bear, climate_change).
threats(polar_bear, sea_ice_loss).
threats(polar_bear, pollution).

% --- Behavior toward humans ---

wild(polar_bear).
domesticated(polar_bear, false).

normally_avoids_humans(polar_bear, true).
dangerous_to_humans(polar_bear, true).
dangerous_when_threatened(polar_bear, true).
dangerous_when_cornered(polar_bear, true).

human_interaction_risk(polar_bear, high).

friendly_to_humans(polar_bear, false).

% Polar bears are among the most dangerous predators to encounter.

% --- Locomotion ---

speed_kmh(polar_bear, 40).

swim_ability(polar_bear, true).
swim_speed_kmh(polar_bear, 10).
swim_distance_km(polar_bear, 100).
breath_hold_min(polar_bear, 2).

% --- Communication ---

communication(polar_bear, growl).
communication(polar_bear, roar).
communication(polar_bear, scent_marking).

% --- Color variation ---

color_variation(polar_bear, white_cream).

distinctive_marking(polar_bear, black_nose).
distinctive_marking(polar_bear, black_skin).
distinctive_marking(polar_bear, thick_white_fur).

% --- Unique traits ---

unique_trait(
    polar_bear,
    'Largest land carnivore.'
).

unique_trait(
    polar_bear,
    'White fur provides camouflage on snow and ice.'
).

unique_trait(
    polar_bear,
    'Black skin absorbs heat from sunlight.'
).

unique_trait(
    polar_bear,
    'Excellent swimmer capable of swimming for days.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(brown_bear, polar_bear).
same_family(brown_bear, black_bear).
same_family(polar_bear, black_bear).

same_genus(brown_bear, polar_bear).
same_genus(brown_bear, black_bear).
same_genus(polar_bear, black_bear).

same_subfamily(brown_bear, polar_bear).
same_subfamily(brown_bear, black_bear).
same_subfamily(polar_bear, black_bear).

closely_related(brown_bear, polar_bear).
closely_related(brown_bear, black_bear).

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

potentially_dangerous_to_humans(brown_bear).
potentially_dangerous_to_humans(polar_bear).

requires_wild_animal_caution(brown_bear).
requires_wild_animal_caution(polar_bear).
requires_wild_animal_caution(black_bear).

% ============================================================
% END OF FILE
% ============================================================
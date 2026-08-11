% reptiles/pythonidae.pl
%
% Pythonidae knowledge base - Pythons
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
:- multifile(alternative_scientific_name/2).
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
:- multifile(fasting_capacity_months/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_max/2).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(length_m_max/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(incubation_days_range/3).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_structure/2).
:- multifile(activity_pattern/2).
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
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh/2).
:- multifile(swim_ability/1).
:- multifile(swim_ability_description/2).
:- multifile(venomous/2).
:- multifile(hunting_method/2).
:- multifile(senses/2).
:- multifile(heat_pits_location/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(reptile/1).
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

taxon_rank(pythonidae, family).
taxon_rank(pythoninae, subfamily).
taxon_rank(malayopython, genus).
taxon_rank(python, genus).
taxon_rank(antaresia, genus).
taxon_rank(morelia, genus).

taxon_rank(malayopython_reticulatus, species).
taxon_rank(python_regius, species).
taxon_rank(python_bivittatus, species).
taxon_rank(antaresia_childreni, species).

taxon_parent(pythoninae, pythonidae).
taxon_parent(malayopython, pythoninae).
taxon_parent(python, pythoninae).
taxon_parent(antaresia, pythoninae).
taxon_parent(morelia, pythoninae).

taxon_parent(malayopython_reticulatus, malayopython).
taxon_parent(python_regius, python).
taxon_parent(python_bivittatus, python).
taxon_parent(antaresia_childreni, antaresia).

% ============================================================
% RETICULATED PYTHON
% ============================================================

reptile(reticulated_python).

common_name(reticulated_python, 'Reticulated Python').
scientific_name(reticulated_python, 'Malayopython reticulatus').
alternative_scientific_name(reticulated_python, 'Python reticulatus').

taxon(reticulated_python, pythonidae).
taxon(reticulated_python, pythoninae).
taxon(reticulated_python, malayopython).
taxon(reticulated_python, malayopython_reticulatus).

family_name(reticulated_python, 'Pythonidae').
subfamily_name(reticulated_python, 'Pythoninae').
genus_name(reticulated_python, 'Malayopython').
species_name(reticulated_python, 'Malayopython reticulatus').

% --- Classification ---

class_name(reticulated_python, 'Reptilia').
order_name(reticulated_python, 'Squamata').

% --- Distribution ---

continent(reticulated_python, 'Asia').
continent(reticulated_python, 'Southeast_Asia').

country(reticulated_python, 'Indonesia').
country(reticulated_python, 'Malaysia').
country(reticulated_python, 'Philippines').
country(reticulated_python, 'Thailand').
country(reticulated_python, 'Myanmar').

% --- Habitat ---

habitat_type(reticulated_python, 'Tropical_rainforest').
habitat_type(reticulated_python, 'Grassland').
habitat_type(reticulated_python, 'Swamp').
habitat_type(reticulated_python, 'River').
habitat_type(reticulated_python, 'Mangrove').

% --- Diet ---

diet_type(reticulated_python, carnivore).

diet_item(reticulated_python, mammal).
diet_item(reticulated_python, bird).
diet_item(reticulated_python, reptile).
diet_item(reticulated_python, primate).
diet_item(reticulated_python, pig).
diet_item(reticulated_python, deer).

diet_description(
    reticulated_python,
    'Constrictor feeding on a wide range of mammals, birds, and reptiles.'
).

fasting_capacity_months(reticulated_python, 6).

% --- Physical characteristics ---

weight_kg(reticulated_python, 150).
weight_range_kg(reticulated_python, 100, 200).
weight_kg_max(reticulated_python, 250).

length_m(reticulated_python, 7.0).
length_range_m(reticulated_python, 5.0, 8.0).
length_m_max(reticulated_python, 10.0).

% --- Life history ---

lifespan_years(reticulated_python, 25).
lifespan_years_max(reticulated_python, 30).

clutch_size_range(reticulated_python, 40, 80).
offspring_unit(reticulated_python, egg).

incubation_days(reticulated_python, 80).
incubation_days_range(reticulated_python, 70, 90).

sexual_maturity_years_female(reticulated_python, 4).
sexual_maturity_years_male(reticulated_python, 3).

% --- Social behavior ---

social_structure(reticulated_python, solitary).
activity_pattern(reticulated_python, nocturnal).

% --- Conservation ---

conservation_status(reticulated_python, 'LC').
conservation_authority(reticulated_python, 'IUCN').

population_trend(reticulated_python, decreasing).

threats(reticulated_python, habitat_loss).
threats(reticulated_python, poaching_for_leather).
threats(reticulated_python, pet_trade).

% --- Behavior toward humans ---

wild(reticulated_python).
domesticated(reticulated_python, true).
domestication_status(reticulated_python, exotic_pet).

normally_avoids_humans(reticulated_python, true).
dangerous_to_humans(reticulated_python, true).
dangerous_when_threatened(reticulated_python, true).

human_interaction_risk(reticulated_python, moderate).

friendly_to_humans(reticulated_python, false).

% Reticulated pythons are powerful constrictors that can be
% dangerous to humans, though fatalities are rare.

% --- Locomotion ---

speed_kmh(reticulated_python, 2).

swim_ability(reticulated_python, true).
swim_ability_description(reticulated_python, 'Excellent swimmer').

venomous(reticulated_python, false).
hunting_method(reticulated_python, constriction).

% --- Senses ---

senses(reticulated_python, heat_sensing_pits).
senses(reticulated_python, smell).
senses(reticulated_python, vision).

heat_pits_location(reticulated_python, lip_scales).

% --- Color variation ---

color_variation(reticulated_python, brown_reticulated_pattern).
color_variation(reticulated_python, yellow_reticulated_pattern).

distinctive_marking(reticulated_python, complex_geometric_pattern).
distinctive_marking(reticulated_python, heat_pits_on_lip).

% --- Unique traits ---

unique_trait(
    reticulated_python,
    'Longest snake species in the world.'
).

unique_trait(
    reticulated_python,
    'Constrictor - kills prey by suffocation through coiling.'
).

unique_trait(
    reticulated_python,
    'Can unhinge jaw to swallow prey larger than its head.'
).

unique_trait(
    reticulated_python,
    'Heat-sensing pit organs detect warm-blooded prey.'
).

unique_trait(
    reticulated_python,
    'Can go months without eating after a large meal.'
).

% ============================================================
% BALL PYTHON
% ============================================================

reptile(ball_python).

common_name(ball_python, 'Ball Python').
common_name(ball_python, 'Royal Python').
scientific_name(ball_python, 'Python regius').

taxon(ball_python, pythonidae).
taxon(ball_python, pythoninae).
taxon(ball_python, python).
taxon(ball_python, python_regius).

family_name(ball_python, 'Pythonidae').
subfamily_name(ball_python, 'Pythoninae').
genus_name(ball_python, 'Python').
species_name(ball_python, 'Python regius').

% --- Classification ---

class_name(ball_python, 'Reptilia').
order_name(ball_python, 'Squamata').

% --- Distribution ---

continent(ball_python, 'Africa').

country(ball_python, 'Ghana').
country(ball_python, 'Togo').
country(ball_python, 'Benin').
country(ball_python, 'Nigeria').

% --- Habitat ---

habitat_type(ball_python, 'Savanna').
habitat_type(ball_python, 'Grassland').
habitat_type(ball_python, 'Open_forest').

% --- Diet ---

diet_type(ball_python, carnivore).

diet_item(ball_python, rodent).
diet_item(ball_python, bird).
diet_item(ball_python, shrew).

diet_description(
    ball_python,
    'Constrictor feeding primarily on small mammals and birds.'
).

% --- Physical characteristics ---

length_m(ball_python, 1.2).
length_range_m(ball_python, 1.0, 1.5).

weight_kg(ball_python, 1.5).
weight_range_kg(ball_python, 1.0, 2.5).

% --- Life history ---

lifespan_years(ball_python, 25).
lifespan_years_max(ball_python, 40).

clutch_size_range(ball_python, 4, 12).
offspring_unit(ball_python, egg).

incubation_days(ball_python, 65).

sexual_maturity_years_female(ball_python, 4).
sexual_maturity_years_male(ball_python, 3).

% --- Social behavior ---

social_structure(ball_python, solitary).
activity_pattern(ball_python, nocturnal).

% --- Conservation ---

conservation_status(ball_python, 'LC').
conservation_authority(ball_python, 'IUCN').

population_trend(ball_python, decreasing).

threats(ball_python, pet_trade).
threats(ball_python, habitat_loss).

% --- Behavior toward humans ---

wild(ball_python).
domesticated(ball_python, true).
domestication_status(ball_python, popular_pet).

normally_avoids_humans(ball_python, true).
dangerous_to_humans(ball_python, false).

human_interaction_risk(ball_python, low).

friendly_to_humans(ball_python, true).

% Ball pythons are popular pets due to their docile nature.

% --- Locomotion ---

venomous(ball_python, false).
hunting_method(ball_python, constriction).

% --- Color variation ---

color_variation(ball_python, brown_dark_blotches).
color_variation(ball_python, black_and_brown).
color_variation(ball_python, many_morphs_captive).

distinctive_marking(ball_python, distinctive_head_pattern).
distinctive_marking(ball_python, dark_blotches_on_back).

% --- Unique traits ---

unique_trait(
    ball_python,
    'One of the most popular pet reptiles worldwide.'
).

unique_trait(
    ball_python,
    'Named "ball python" for its tendency to curl into a ball when threatened.'
).

unique_trait(
    ball_python,
    'Hundreds of color morphs have been selectively bred in captivity.'
).

% ============================================================
% BURMESE PYTHON
% ============================================================

reptile(burmese_python).

common_name(burmese_python, 'Burmese Python').
scientific_name(burmese_python, 'Python bivittatus').

taxon(burmese_python, pythonidae).
taxon(burmese_python, pythoninae).
taxon(burmese_python, python).
taxon(burmese_python, python_bivittatus).

family_name(burmese_python, 'Pythonidae').
subfamily_name(burmese_python, 'Pythoninae').
genus_name(burmese_python, 'Python').
species_name(burmese_python, 'Python bivittatus').

% --- Classification ---

class_name(burmese_python, 'Reptilia').
order_name(burmese_python, 'Squamata').

% --- Distribution ---

continent(burmese_python, 'Asia').
continent(burmese_python, 'Southeast_Asia').

country(burmese_python, 'Myanmar').
country(burmese_python, 'Thailand').
country(burmese_python, 'Indonesia').
country(burmese_python, 'India').

% --- Habitat ---

habitat_type(burmese_python, 'Tropical_rainforest').
habitat_type(burmese_python, 'Grassland').
habitat_type(burmese_python, 'Swamp').
habitat_type(burmese_python, 'River').

% --- Diet ---

diet_type(burmese_python, carnivore).

diet_item(burmese_python, mammal).
diet_item(burmese_python, bird).
diet_item(burmese_python, reptile).

diet_description(
    burmese_python,
    'Constrictor feeding on mammals, birds, and reptiles.'
).

% --- Physical characteristics ---

length_m(burmese_python, 5.0).
length_range_m(burmese_python, 4.0, 6.0).
length_m_max(burmese_python, 7.0).

weight_kg(burmese_python, 100).
weight_range_kg(burmese_python, 60, 150).

% --- Life history ---

lifespan_years(burmese_python, 25).

clutch_size_range(burmese_python, 30, 60).
offspring_unit(burmese_python, egg).

incubation_days(burmese_python, 80).

% --- Social behavior ---

social_structure(burmese_python, solitary).
activity_pattern(burmese_python, nocturnal).

% --- Conservation ---

conservation_status(burmese_python, 'VU').
conservation_authority(burmese_python, 'IUCN').

population_trend(burmese_python, decreasing).

threats(burmese_python, habitat_loss).
threats(burmese_python, poaching_for_leather).
threats(burmese_python, pet_trade).

% --- Behavior toward humans ---

wild(burmese_python).
domesticated(burmese_python, true).
domestication_status(burmese_python, exotic_pet).

normally_avoids_humans(burmese_python, true).
dangerous_to_humans(burmese_python, true).
dangerous_when_threatened(burmese_python, true).

human_interaction_risk(burmese_python, moderate).

friendly_to_humans(burmese_python, false).

% Burmese pythons are large constrictors that can be dangerous.
% They are invasive in the Florida Everglades.

% --- Locomotion ---

venomous(burmese_python, false).
hunting_method(burmese_python, constriction).

% --- Color variation ---

color_variation(burmese_python, brown_with_dark_blotches).
color_variation(burmese_python, yellow_cream_belly).

distinctive_marking(burmese_python, large_dark_blotches).
distinctive_marking(burmese_python, pale_belly).

% --- Unique traits ---

unique_trait(
    burmese_python,
    'One of the largest snake species in the world.'
).

unique_trait(
    burmese_python,
    'Invasive species in Florida, where it preys on native wildlife.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(reticulated_python, ball_python).
same_family(reticulated_python, burmese_python).
same_family(ball_python, burmese_python).

same_subfamily(reticulated_python, ball_python).
same_subfamily(reticulated_python, burmese_python).
same_subfamily(ball_python, burmese_python).

same_genus(ball_python, burmese_python).

closely_related(ball_python, burmese_python).

not_same_genus(reticulated_python, ball_python).
not_same_genus(reticulated_python, burmese_python).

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

potentially_dangerous_to_humans(reticulated_python).
potentially_dangerous_to_humans(burmese_python).

requires_wild_animal_caution(reticulated_python).
requires_wild_animal_caution(burmese_python).

% ============================================================
% END OF FILE
% ============================================================
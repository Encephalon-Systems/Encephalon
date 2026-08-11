% mammals/bovidae.pl
%
% Bovidae knowledge base - Cattle, Antelopes, Sheep, Goats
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
%
% Every predicate defined in this file that may also be defined
% in other species files must be declared multifile here so
% Scryer accumulates clauses instead of overwriting them.

% Taxonomy / identity:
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

% Distribution:
:- multifile(continent/2).
:- multifile(country/2).

% Habitat:
:- multifile(habitat_type/2).

% Diet:
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(daily_food_kg/2).
:- multifile(daily_water_liters/2).

% Physical characteristics:
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_male/2).
:- multifile(weight_kg_female/2).
:- multifile(height_m/2).
:- multifile(height_range_m/3).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(horn_length_m/2).
:- multifile(horn_length_range_m/3).

% Life history:
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(birth_weight_range_kg/3).
:- multifile(weaning_age_months/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).

% Social behavior:
:- multifile(social_structure/2).
:- multifile(typical_herd_size_range/3).
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(communication/2).

% Conservation:
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_size/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(conservation_status_applicable/1).

% Behavior toward humans:
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(dangerous_when_cornered/2).
:- multifile(dangerous_when_wounded/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).

% Locomotion:
:- multifile(speed_kmh/2).

% Appearance:
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).

% Class membership:
:- multifile(mammal/1).

% Taxonomy relationships:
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

% Human-safety helpers:
:- multifile(wild_animal/1).
:- multifile(not_domesticated/1).
:- multifile(potentially_dangerous_to_humans/1).
:- multifile(requires_wild_animal_caution/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(bovidae, family).
taxon_rank(bovinae, subfamily).
taxon_rank(syncerus, genus).
taxon_rank(bison, genus).
taxon_rank(bos, genus).
taxon_rank(antilopinae, subfamily).
taxon_rank(gazella, genus).
taxon_rank(connochaetes, genus).
taxon_rank(tragelaphus, genus).

taxon_rank(syncerus_caffer, species).
taxon_rank(bison_bison, species).
taxon_rank(bos_taurus, species).
taxon_rank(gazella_thomsonii, species).
taxon_rank(connochaetes_taurinus, species).
taxon_rank(tragelaphus_scriptus, species).

taxon_parent(bovinae, bovidae).
taxon_parent(antilopinae, bovidae).
taxon_parent(syncerus, bovinae).
taxon_parent(bison, bovinae).
taxon_parent(bos, bovinae).
taxon_parent(gazella, antilopinae).
taxon_parent(connochaetes, antilopinae).
taxon_parent(tragelaphus, bovinae).

taxon_parent(syncerus_caffer, syncerus).
taxon_parent(bison_bison, bison).
taxon_parent(bos_taurus, bos).
taxon_parent(gazella_thomsonii, gazella).
taxon_parent(connochaetes_taurinus, connochaetes).
taxon_parent(tragelaphus_scriptus, tragelaphus).

% ============================================================
% AFRICAN BUFFALO
% ============================================================

mammal(african_buffalo).

common_name(african_buffalo, 'African Buffalo').
scientific_name(african_buffalo, 'Syncerus caffer').

taxon(african_buffalo, bovidae).
taxon(african_buffalo, bovinae).
taxon(african_buffalo, syncerus).
taxon(african_buffalo, syncerus_caffer).

family_name(african_buffalo, 'Bovidae').
subfamily_name(african_buffalo, 'Bovinae').
genus_name(african_buffalo, 'Syncerus').
species_name(african_buffalo, 'Syncerus caffer').

% --- Classification ---

class_name(african_buffalo, 'Mammalia').
order_name(african_buffalo, 'Artiodactyla').

% --- Distribution ---

continent(african_buffalo, 'Africa').

country(african_buffalo, 'Kenya').
country(african_buffalo, 'Tanzania').
country(african_buffalo, 'South Africa').
country(african_buffalo, 'Botswana').
country(african_buffalo, 'Zimbabwe').
country(african_buffalo, 'Mozambique').

% --- Habitat ---

habitat_type(african_buffalo, 'Savanna').
habitat_type(african_buffalo, 'Grassland').
habitat_type(african_buffalo, 'Woodland').
habitat_type(african_buffalo, 'Swamps').
habitat_type(african_buffalo, 'Floodplains').

% --- Diet ---

diet_type(african_buffalo, herbivore).

diet_item(african_buffalo, grass).
diet_item(african_buffalo, herb).
diet_item(african_buffalo, shrub).
diet_item(african_buffalo, sedge).

diet_description(
    african_buffalo,
    'Primarily grazes on grasses and sedges, also browses shrubs and herbs.'
).

daily_food_kg(african_buffalo, 20).
daily_water_liters(african_buffalo, 30).

% --- Physical characteristics ---

weight_kg(african_buffalo, 750).
weight_range_kg(african_buffalo, 500, 1000).

weight_kg_male(african_buffalo, 750).
weight_kg_female(african_buffalo, 550).

height_m(african_buffalo, 1.5).
height_range_m(african_buffalo, 1.2, 1.8).

length_m(african_buffalo, 3.0).
length_range_m(african_buffalo, 2.5, 3.5).

horn_length_m(african_buffalo, 1.0).
horn_length_range_m(african_buffalo, 0.8, 1.2).

% --- Life history ---

lifespan_years(african_buffalo, 20).
lifespan_years_max(african_buffalo, 25).

gestation_days(african_buffalo, 330).

offspring_count_range(african_buffalo, 1, 1).
offspring_unit(african_buffalo, calf).

birth_weight_kg(african_buffalo, 35).
birth_weight_range_kg(african_buffalo, 30, 40).

weaning_age_months(african_buffalo, 8).

sexual_maturity_years_female(african_buffalo, 4).
sexual_maturity_years_male(african_buffalo, 5).

% --- Social behavior ---

social_structure(african_buffalo, large_herds).

typical_herd_size_range(african_buffalo, 50, 1000).

territory_size_sqkm(african_buffalo, 30).
territory_size_range_sqkm(african_buffalo, 10, 50).

activity_pattern(african_buffalo, diurnal_crepuscular).
sleep_hours(african_buffalo, 6).

% --- Conservation ---

conservation_status(african_buffalo, 'LC').
conservation_authority(african_buffalo, 'IUCN').

population_size(african_buffalo, 900000).
population_trend(african_buffalo, decreasing).

threats(african_buffalo, habitat_loss).
threats(african_buffalo, poaching).
threats(african_buffalo, disease).
threats(african_buffalo, human_wildlife_conflict).

% --- Behavior toward humans ---

wild(african_buffalo).
domesticated(african_buffalo, false).

dangerous_to_humans(african_buffalo, true).
dangerous_when_threatened(african_buffalo, true).
dangerous_when_cornered(african_buffalo, true).
dangerous_when_wounded(african_buffalo, true).

human_interaction_risk(african_buffalo, high).

friendly_to_humans(african_buffalo, false).

% African buffalo are considered one of Africa's "Big Five" due to their danger.
% They are known to charge and may circle back to ambush hunters.

% --- Locomotion ---

speed_kmh(african_buffalo, 56).

% --- Communication ---

communication(african_buffalo, vocalization).
communication(african_buffalo, body_language).
communication(african_buffalo, scent_marking).

% --- Color variation ---

color_variation(african_buffalo, dark_brown).
color_variation(african_buffalo, black).

distinctive_marking(african_buffalo, curved_horns).
distinctive_marking(african_buffalo, horn_boss).
distinctive_marking(african_buffalo, thick_neck).

% --- Unique traits ---

unique_trait(
    african_buffalo,
    'Large horns fused into a protective bony boss on the forehead.'
).

unique_trait(
    african_buffalo,
    'Powerful herd defense behavior - will mob predators.'
).

unique_trait(
    african_buffalo,
    'Excellent memory and sense of smell.'
).

unique_trait(
    african_buffalo,
    'One of the most dangerous animals in Africa.'
).

% ============================================================
% AMERICAN BISON
% ============================================================

mammal(american_bison).

common_name(american_bison, 'American Bison').
scientific_name(american_bison, 'Bison bison').

taxon(american_bison, bovidae).
taxon(american_bison, bovinae).
taxon(american_bison, bison).
taxon(american_bison, bison_bison).

family_name(american_bison, 'Bovidae').
subfamily_name(american_bison, 'Bovinae').
genus_name(american_bison, 'Bison').
species_name(american_bison, 'Bison bison').

% --- Classification ---

class_name(american_bison, 'Mammalia').
order_name(american_bison, 'Artiodactyla').

% --- Distribution ---

continent(american_bison, 'North America').

country(american_bison, 'USA').
country(american_bison, 'Canada').

% --- Habitat ---

habitat_type(american_bison, 'Grassland').
habitat_type(american_bison, 'Prairie').
habitat_type(american_bison, 'Plains').
habitat_type(american_bison, 'Forest').
habitat_type(american_bison, 'River_valley').

% --- Diet ---

diet_type(american_bison, herbivore).

diet_item(american_bison, grass).
diet_item(american_bison, sedge).
diet_item(american_bison, herb).
diet_item(american_bison, forb).
diet_item(american_bison, shrub).

diet_description(
    american_bison,
    'Primarily grazes on grasses and sedges, also consumes forbs and shrubs.'
).

daily_food_kg(american_bison, 20).
daily_water_liters(american_bison, 25).

% --- Physical characteristics ---

weight_kg(american_bison, 900).
weight_range_kg(american_bison, 500, 1200).

weight_kg_male(american_bison, 900).
weight_kg_female(american_bison, 500).

height_m(american_bison, 1.8).
height_range_m(american_bison, 1.5, 2.0).

length_m(american_bison, 3.5).
length_range_m(american_bison, 2.8, 4.0).

% --- Life history ---

lifespan_years(american_bison, 20).
lifespan_years_max(american_bison, 25).

gestation_days(american_bison, 285).

offspring_count_range(american_bison, 1, 1).
offspring_unit(american_bison, calf).

birth_weight_kg(american_bison, 30).
birth_weight_range_kg(american_bison, 25, 35).

weaning_age_months(american_bison, 6).

sexual_maturity_years_female(american_bison, 3).
sexual_maturity_years_male(american_bison, 6).

% --- Social behavior ---

social_structure(american_bison, herds).

typical_herd_size_range(american_bison, 20, 100).

activity_pattern(american_bison, diurnal).
sleep_hours(american_bison, 5).

% --- Conservation ---

conservation_status(american_bison, 'NT').
conservation_authority(american_bison, 'IUCN').

population_size(american_bison, 31000).
population_trend(american_bison, increasing).

threats(american_bison, historical_hunting).
threats(american_bison, habitat_loss).
threats(american_bison, genetic_introgression).
threats(american_bison, disease_transmission).

% --- Behavior toward humans ---

wild(american_bison).
domesticated(american_bison, false).

dangerous_to_humans(american_bison, true).
dangerous_when_threatened(american_bison, true).
dangerous_when_cornered(american_bison, true).

human_interaction_risk(american_bison, high).

friendly_to_humans(american_bison, false).

% Bison are unpredictable and can be dangerous despite their
% generally docile appearance.

% --- Locomotion ---

speed_kmh(american_bison, 60).

% --- Communication ---

communication(american_bison, vocalization).
communication(american_bison, body_language).
communication(american_bison, scent_marking).

% --- Color variation ---

color_variation(american_bison, dark_brown).
color_variation(american_bison, reddish_brown).

distinctive_marking(american_bison, shoulder_hump).
distinctive_marking(american_bison, thick_dark_coat).
distinctive_marking(american_bison, beard).

% --- Unique traits ---

unique_trait(
    american_bison,
    'Largest land mammal in North America.'
).

unique_trait(
    american_bison,
    'Huge shoulder hump composed of muscle supported by vertebrae.'
).

unique_trait(
    american_bison,
    'Essential keystone species for prairie ecosystem.'
).

unique_trait(
    american_bison,
    'Can run at 60 km/h despite their bulky appearance.'
).

% ============================================================
% DOMESTIC CATTLE
% ============================================================

mammal(domestic_cattle).

common_name(domestic_cattle, 'Domestic Cattle').
scientific_name(domestic_cattle, 'Bos taurus').

taxon(domestic_cattle, bovidae).
taxon(domestic_cattle, bovinae).
taxon(domestic_cattle, bos).
taxon(domestic_cattle, bos_taurus).

family_name(domestic_cattle, 'Bovidae').
subfamily_name(domestic_cattle, 'Bovinae').
genus_name(domestic_cattle, 'Bos').
species_name(domestic_cattle, 'Bos taurus').

% --- Classification ---

class_name(domestic_cattle, 'Mammalia').
order_name(domestic_cattle, 'Artiodactyla').

% --- Distribution ---

continent(domestic_cattle, 'Worldwide').

% --- Habitat ---

habitat_type(domestic_cattle, 'Domestic').
habitat_type(domestic_cattle, 'Pasture').
habitat_type(domestic_cattle, 'Rangeland').

% --- Diet ---

diet_type(domestic_cattle, herbivore).

diet_item(domestic_cattle, grass).
diet_item(domestic_cattle, hay).
diet_item(domestic_cattle, grain).
diet_item(domestic_cattle, silage).
diet_item(domestic_cattle, forage).

diet_description(
    domestic_cattle,
    'Domestic cattle are herbivorous ruminants with a varied diet.'
).

daily_food_kg(domestic_cattle, 20).
daily_water_liters(domestic_cattle, 30).

% --- Physical characteristics ---

% Breed variation makes a single average misleading.
weight_range_kg(domestic_cattle, 400, 1200).
weight_is_highly_breed_dependent(domestic_cattle, true).

weight_kg(domestic_cattle, 700).
height_m(domestic_cattle, 1.3).

% --- Life history ---

lifespan_years(domestic_cattle, 20).
lifespan_years_max(domestic_cattle, 25).

gestation_days(domestic_cattle, 280).

offspring_count_range(domestic_cattle, 1, 1).
offspring_unit(domestic_cattle, calf).

% --- Social behavior ---

social_structure(domestic_cattle, herds).

typical_herd_size_range(domestic_cattle, 10, 100).

% --- Conservation ---

% Domestic cattle are not assigned an IUCN wild-species conservation
% category in the same manner as wild species.
conservation_status_applicable(domestic_cattle, false).

% --- Human relationship ---

domesticated(domestic_cattle, true).
domestication_status(domestic_cattle, domesticated_ungulate).

relationship_to_humans(domestic_cattle, domesticated_livestock).

human_bond(domestic_cattle, false).

% --- Unique traits ---

unique_trait(
    domestic_cattle,
    'Domesticated for approximately 10,000 years.'
).

unique_trait(
    domestic_cattle,
    'Four-chambered stomach for efficient digestion of cellulose.'
).

unique_trait(
    domestic_cattle,
    'One of the most economically important livestock species.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(african_buffalo, american_bison).
same_family(african_buffalo, domestic_cattle).
same_family(american_bison, domestic_cattle).

same_subfamily(african_buffalo, american_bison).
same_subfamily(african_buffalo, domestic_cattle).
same_subfamily(american_bison, domestic_cattle).

closely_related(american_bison, domestic_cattle).
closely_related(african_buffalo, domestic_cattle).

not_same_genus(african_buffalo, american_bison).
not_same_genus(african_buffalo, domestic_cattle).
not_same_genus(american_bison, domestic_cattle).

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

potentially_dangerous_to_humans(african_buffalo).
potentially_dangerous_to_humans(american_bison).

requires_wild_animal_caution(african_buffalo).
requires_wild_animal_caution(american_bison).

% ============================================================
% END OF FILE
% ============================================================
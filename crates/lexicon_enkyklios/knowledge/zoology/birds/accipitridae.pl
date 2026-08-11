% birds/accipitridae.pl
%
% Accipitridae knowledge base - Eagles, Hawks, and Kites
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
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_female/2).
:- multifile(weight_kg_male/2).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(wingspan_m/2).
:- multifile(wingspan_range_m/3).
:- multifile(talon_strength/2).
:- multifile(talon_strength_unit/2).
:- multifile(eye_visual_acuity/2).
:- multifile(eye_visual_acuity_unit/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(fledging_days/2).
:- multifile(sexual_maturity_years/2).
:- multifile(social_structure/2).
:- multifile(territory_size_sqkm/2).
:- multifile(territory_size_range_sqkm/3).
:- multifile(activity_pattern/2).
:- multifile(migratory/2).
:- multifile(migration_altitude_m/2).
:- multifile(migration_altitude_range_m/3).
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
:- multifile(dangerous_when_nesting/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(flight_speed_dive_kmh/2).
:- multifile(flight_speed_cruise_kmh/2).
:- multifile(flight_altitude_m/2).
:- multifile(can_fly/2).
:- multifile(vocalization/2).
:- multifile(plumage_color/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(bird/1).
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

taxon_rank(accipitridae, family).
taxon_rank(accipitrinae, subfamily).
taxon_rank(aquila, genus).
taxon_rank(haliaeetus, genus).
taxon_rank(accipiter, genus).
taxon_rank(buteo, genus).

taxon_rank(aquila_chrysaetos, species).
taxon_rank(haliaeetus_leucocephalus, species).
taxon_rank(accipiter_gentilis, species).
taxon_rank(buteo_jamaicensis, species).

taxon_parent(accipitrinae, accipitridae).
taxon_parent(aquila, accipitrinae).
taxon_parent(haliaeetus, accipitrinae).
taxon_parent(accipiter, accipitrinae).
taxon_parent(buteo, accipitrinae).

taxon_parent(aquila_chrysaetos, aquila).
taxon_parent(haliaeetus_leucocephalus, haliaeetus).
taxon_parent(accipiter_gentilis, accipiter).
taxon_parent(buteo_jamaicensis, buteo).

% ============================================================
% GOLDEN EAGLE
% ============================================================

bird(golden_eagle).

common_name(golden_eagle, 'Golden Eagle').
scientific_name(golden_eagle, 'Aquila chrysaetos').

taxon(golden_eagle, accipitridae).
taxon(golden_eagle, accipitrinae).
taxon(golden_eagle, aquila).
taxon(golden_eagle, aquila_chrysaetos).

family_name(golden_eagle, 'Accipitridae').
subfamily_name(golden_eagle, 'Accipitrinae').
genus_name(golden_eagle, 'Aquila').
species_name(golden_eagle, 'Aquila chrysaetos').

% --- Classification ---

class_name(golden_eagle, 'Aves').
order_name(golden_eagle, 'Accipitriformes').

% --- Distribution ---

continent(golden_eagle, 'North America').
continent(golden_eagle, 'Europe').
continent(golden_eagle, 'Asia').

country(golden_eagle, 'USA').
country(golden_eagle, 'Canada').
country(golden_eagle, 'Russia').
country(golden_eagle, 'Spain').
country(golden_eagle, 'Scotland').

% --- Habitat ---

habitat_type(golden_eagle, 'Mountains').
habitat_type(golden_eagle, 'Cliffs').
habitat_type(golden_eagle, 'Open_grassland').
habitat_type(golden_eagle, 'Steppe').
habitat_type(golden_eagle, 'Tundra').

elevation_max_m(golden_eagle, 5000).

% --- Diet ---

diet_type(golden_eagle, carnivore).

diet_item(golden_eagle, rabbit).
diet_item(golden_eagle, hare).
diet_item(golden_eagle, marmot).
diet_item(golden_eagle, fox).
diet_item(golden_eagle, grouse).
diet_item(golden_eagle, crow).
diet_item(golden_eagle, goose).
diet_item(golden_eagle, snake).
diet_item(golden_eagle, lizard).

diet_description(
    golden_eagle,
    'Apex avian predator feeding on mammals, birds, and reptiles.'
).

daily_food_kg(golden_eagle, 0.5).

% --- Physical characteristics ---

weight_kg(golden_eagle, 4.5).
weight_range_kg(golden_eagle, 3.0, 6.5).

weight_kg_female(golden_eagle, 5.0).
weight_kg_male(golden_eagle, 3.5).

length_m(golden_eagle, 0.9).
length_range_m(golden_eagle, 0.8, 1.0).

wingspan_m(golden_eagle, 2.2).
wingspan_range_m(golden_eagle, 1.8, 2.4).

talon_strength(golden_eagle, 400).
talon_strength_unit(golden_eagle, kg_per_cm2).

eye_visual_acuity(golden_eagle, 8).
eye_visual_acuity_unit(golden_eagle, times_human).

% --- Life history ---

lifespan_years(golden_eagle, 30).
lifespan_years_max(golden_eagle, 40).

clutch_size_range(golden_eagle, 1, 3).
offspring_unit(golden_eagle, chick).

incubation_days(golden_eagle, 45).

fledging_days(golden_eagle, 80).

sexual_maturity_years(golden_eagle, 5).

% --- Social behavior ---

social_structure(golden_eagle, solitary_or_paired).

territory_size_sqkm(golden_eagle, 100).
territory_size_range_sqkm(golden_eagle, 50, 200).

activity_pattern(golden_eagle, diurnal).

migratory(golden_eagle, true).
migration_altitude_m(golden_eagle, 3000).
migration_altitude_range_m(golden_eagle, 2000, 4000).

% --- Conservation ---

conservation_status(golden_eagle, 'LC').
conservation_authority(golden_eagle, 'IUCN').

population_size(golden_eagle, 175000).
population_size_range(golden_eagle, 150000, 200000).
population_trend(golden_eagle, stable).

threats(golden_eagle, poisoning).
threats(golden_eagle, shooting).
threats(golden_eagle, habitat_loss).
threats(golden_eagle, wind_turbine_collisions).

% --- Behavior toward humans ---

wild(golden_eagle).
domesticated(golden_eagle, false).

normally_avoids_humans(golden_eagle, true).
dangerous_to_humans(golden_eagle, true).
dangerous_when_threatened(golden_eagle, true).
dangerous_when_nesting(golden_eagle, true).

human_interaction_risk(golden_eagle, moderate).

friendly_to_humans(golden_eagle, false).

% Golden eagles may defend nests aggressively against intruders.

% --- Locomotion ---

flight_speed_dive_kmh(golden_eagle, 320).
flight_speed_cruise_kmh(golden_eagle, 50).

flight_altitude_m(golden_eagle, 3000).

can_fly(golden_eagle, true).

% --- Communication ---

vocalization(golden_eagle, high_pitched_whistle).
vocalization(golden_eagle, chirp).
vocalization(golden_eagle, bark).

% --- Plumage ---

plumage_color(golden_eagle, dark_brown).
plumage_color(golden_eagle, golden_nape).

distinctive_marking(golden_eagle, golden_neck_feathers).
distinctive_marking(golden_eagle, hooked_beak).
distinctive_marking(golden_eagle, feathered_legs).

% --- Unique traits ---

unique_trait(
    golden_eagle,
    'One of the largest and most powerful eagle species.'
).

unique_trait(
    golden_eagle,
    'Exceptional eyesight - approximately 8x sharper than human vision.'
).

unique_trait(
    golden_eagle,
    'Can dive at speeds exceeding 300 km/h.'
).

unique_trait(
    golden_eagle,
    'Can lift prey weighing up to 20 kg.'
).

unique_trait(
    golden_eagle,
    'Distinctive golden-brown plumage on head and nape.'
).

% ============================================================
% BALD EAGLE
% ============================================================

bird(bald_eagle).

common_name(bald_eagle, 'Bald Eagle').
scientific_name(bald_eagle, 'Haliaeetus leucocephalus').

taxon(bald_eagle, accipitridae).
taxon(bald_eagle, accipitrinae).
taxon(bald_eagle, haliaeetus).
taxon(bald_eagle, haliaeetus_leucocephalus).

family_name(bald_eagle, 'Accipitridae').
subfamily_name(bald_eagle, 'Accipitrinae').
genus_name(bald_eagle, 'Haliaeetus').
species_name(bald_eagle, 'Haliaeetus leucocephalus').

% --- Classification ---

class_name(bald_eagle, 'Aves').
order_name(bald_eagle, 'Accipitriformes').

% --- Distribution ---

continent(bald_eagle, 'North America').

country(bald_eagle, 'USA').
country(bald_eagle, 'Canada').
country(bald_eagle, 'Mexico').

% --- Habitat ---

habitat_type(bald_eagle, 'Coastal_areas').
habitat_type(bald_eagle, 'Lakes').
habitat_type(bald_eagle, 'Rivers').
habitat_type(bald_eagle, 'Forests').

% --- Diet ---

diet_type(bald_eagle, carnivore).

diet_item(bald_eagle, fish).
diet_item(bald_eagle, bird).
diet_item(bald_eagle, mammal).
diet_item(bald_eagle, carrion).

diet_description(
    bald_eagle,
    'Opportunistic carnivore primarily feeding on fish, with birds and mammals as secondary prey.'
).

daily_food_kg(bald_eagle, 0.5).

% --- Physical characteristics ---

weight_kg(bald_eagle, 5.0).
weight_range_kg(bald_eagle, 3.0, 7.0).

weight_kg_female(bald_eagle, 5.5).
weight_kg_male(bald_eagle, 4.0).

length_m(bald_eagle, 0.8).
wingspan_m(bald_eagle, 2.4).
wingspan_range_m(bald_eagle, 2.0, 2.6).

% --- Life history ---

lifespan_years(bald_eagle, 25).
lifespan_years_max(bald_eagle, 35).

clutch_size_range(bald_eagle, 1, 3).
offspring_unit(bald_eagle, chick).

incubation_days(bald_eagle, 35).

fledging_days(bald_eagle, 75).

sexual_maturity_years(bald_eagle, 5).

% --- Social behavior ---

social_structure(bald_eagle, solitary_or_paired).

activity_pattern(bald_eagle, diurnal).

migratory(bald_eagle, true).

% --- Conservation ---

conservation_status(bald_eagle, 'LC').
conservation_authority(bald_eagle, 'IUCN').

population_trend(bald_eagle, increasing).

threats(bald_eagle, habitat_loss).
threats(bald_eagle, deforestation).
threats(bald_eagle, pollution).

% --- Behavior toward humans ---

wild(bald_eagle).
domesticated(bald_eagle, false).

normally_avoids_humans(bald_eagle, true).
dangerous_to_humans(bald_eagle, false).
dangerous_when_nesting(bald_eagle, true).

human_interaction_risk(bald_eagle, low).

friendly_to_humans(bald_eagle, false).

% --- Locomotion ---

flight_speed_dive_kmh(bald_eagle, 160).
flight_speed_cruise_kmh(bald_eagle, 50).

can_fly(bald_eagle, true).

% --- Plumage ---

plumage_color(bald_eagle, dark_brown_body).
plumage_color(bald_eagle, white_head).
plumage_color(bald_eagle, white_tail).

distinctive_marking(bald_eagle, white_head_and_tail).
distinctive_marking(bald_eagle, yellow_beak).

% --- Unique traits ---

unique_trait(
    bald_eagle,
    'National bird and symbol of the United States.'
).

unique_trait(
    bald_eagle,
    'Distinctive white head and tail with dark brown body.'
).

unique_trait(
    bald_eagle,
    'Excellent fisherman with specialized hunting techniques.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(golden_eagle, bald_eagle).
same_subfamily(golden_eagle, bald_eagle).

closely_related(golden_eagle, bald_eagle).

not_same_genus(golden_eagle, bald_eagle).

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

potentially_dangerous_to_humans(golden_eagle).

requires_wild_animal_caution(golden_eagle).
requires_wild_animal_caution(bald_eagle).
% Bald eagles may defend nests but are generally not dangerous.

% ============================================================
% END OF FILE
% ============================================================
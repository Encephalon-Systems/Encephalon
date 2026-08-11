% birds/psittacidae.pl
%
% Psittacidae knowledge base - Parrots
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
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(wingspan_m/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(fledging_days/2).
:- multifile(sexual_maturity_years/2).
:- multifile(social_structure/2).
:- multifile(typical_flock_size_range/3).
:- multifile(activity_pattern/2).
:- multifile(migratory/2).
:- multifile(migration_description/2).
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
:- multifile(relationship_to_humans/2).
:- multifile(human_bond/1).
:- multifile(speed_kmh/2).
:- multifile(can_fly/2).
:- multifile(communication/2).
:- multifile(mimicry_ability/1).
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

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(psittacidae, family).
taxon_rank(psittacinae, subfamily).
taxon_rank(psittacus, genus).
taxon_rank(ara, genus).
taxon_rank(cacatua, genus).

taxon_rank(psittacus_erithacus, species).
taxon_rank(ara_macao, species).
taxon_rank(cacatua_galerita, species).

taxon_parent(psittacinae, psittacidae).
taxon_parent(psittacus, psittacinae).
taxon_parent(ara, psittacinae).
taxon_parent(cacatua, psittacinae).

taxon_parent(psittacus_erithacus, psittacus).
taxon_parent(ara_macao, ara).
taxon_parent(cacatua_galerita, cacatua).

% ============================================================
% AFRICAN GREY PARROT
% ============================================================

bird(african_grey_parrot).

common_name(african_grey_parrot, 'African Grey Parrot').
scientific_name(african_grey_parrot, 'Psittacus erithacus').

taxon(african_grey_parrot, psittacidae).
taxon(african_grey_parrot, psittacinae).
taxon(african_grey_parrot, psittacus).
taxon(african_grey_parrot, psittacus_erithacus).

family_name(african_grey_parrot, 'Psittacidae').
subfamily_name(african_grey_parrot, 'Psittacinae').
genus_name(african_grey_parrot, 'Psittacus').
species_name(african_grey_parrot, 'Psittacus erithacus').

% --- Classification ---

class_name(african_grey_parrot, 'Aves').
order_name(african_grey_parrot, 'Psittaciformes').

% --- Distribution ---

continent(african_grey_parrot, 'Africa').

country(african_grey_parrot, 'Congo').
country(african_grey_parrot, 'Ghana').
country(african_grey_parrot, 'Uganda').
country(african_grey_parrot, 'Kenya').
country(african_grey_parrot, 'Ivory Coast').

% --- Habitat ---

habitat_type(african_grey_parrot, 'Tropical_rainforest').
habitat_type(african_grey_parrot, 'Coastal_forest').
habitat_type(african_grey_parrot, 'Woodland').

% --- Diet ---

diet_type(african_grey_parrot, herbivore).

diet_item(african_grey_parrot, fruit).
diet_item(african_grey_parrot, nut).
diet_item(african_grey_parrot, seed).
diet_item(african_grey_parrot, berry).
diet_item(african_grey_parrot, flower).

diet_description(
    african_grey_parrot,
    'Primarily frugivorous, feeding on fruits, nuts, and seeds.'
).

% --- Physical characteristics ---

weight_kg(african_grey_parrot, 0.4).
weight_range_kg(african_grey_parrot, 0.35, 0.5).

length_m(african_grey_parrot, 0.35).
length_range_m(african_grey_parrot, 0.30, 0.40).

wingspan_m(african_grey_parrot, 0.6).

% --- Life history ---

lifespan_years(african_grey_parrot, 50).
lifespan_years_max(african_grey_parrot, 80).

clutch_size_range(african_grey_parrot, 2, 3).
offspring_unit(african_grey_parrot, chick).

incubation_days(african_grey_parrot, 28).

fledging_days(african_grey_parrot, 80).

sexual_maturity_years(african_grey_parrot, 4).

% --- Social behavior ---

social_structure(african_grey_parrot, flock).

typical_flock_size_range(african_grey_parrot, 10, 100).

activity_pattern(african_grey_parrot, diurnal).

migratory(african_grey_parrot, true).
migration_description(
    african_grey_parrot,
    'Locally nomadic in response to food availability.'
).

% --- Conservation ---

conservation_status(african_grey_parrot, 'EN').
conservation_authority(african_grey_parrot, 'IUCN').

population_trend(african_grey_parrot, decreasing).

threats(african_grey_parrot, pet_trade).
threats(african_grey_parrot, habitat_loss).
threats(african_grey_parrot, deforestation).

% --- Behavior toward humans ---

wild(african_grey_parrot).
domesticated(african_grey_parrot, true).
domestication_status(african_grey_parrot, domesticated_companion).

normally_avoids_humans(african_grey_parrot, false).
human_interaction_risk(african_grey_parrot, low).
dangerous_to_humans(african_grey_parrot, false).
friendly_to_humans(african_grey_parrot, true).

relationship_to_humans(african_grey_parrot, pet_and_companion).

human_bond(african_grey_parrot, true).

% --- Locomotion ---

speed_kmh(african_grey_parrot, 50).

can_fly(african_grey_parrot, true).

% --- Communication ---

communication(african_grey_parrot, vocalization).
communication(african_grey_parrot, mimicry).
communication(african_grey_parrot, body_language).

mimicry_ability(african_grey_parrot, true).

% --- Plumage ---

plumage_color(african_grey_parrot, gray_body).
plumage_color(african_grey_parrot, red_tail).

distinctive_marking(african_grey_parrot, white_facial_mask).
distinctive_marking(african_grey_parrot, hooked_beak).

% --- Unique traits ---

unique_trait(
    african_grey_parrot,
    'One of the most intelligent bird species.'
).

unique_trait(
    african_grey_parrot,
    'Can mimic human speech with remarkable accuracy.'
).

unique_trait(
    african_grey_parrot,
    'Demonstrates understanding of numerical and conceptual tasks.'
).

unique_trait(
    african_grey_parrot,
    'Extremely long-lived, with lifespans up to 80 years.'
).

% ============================================================
% SCARLET MACAW
% ============================================================

bird(scarlet_macaw).

common_name(scarlet_macaw, 'Scarlet Macaw').
scientific_name(scarlet_macaw, 'Ara macao').

taxon(scarlet_macaw, psittacidae).
taxon(scarlet_macaw, psittacinae).
taxon(scarlet_macaw, ara).
taxon(scarlet_macaw, ara_macao).

family_name(scarlet_macaw, 'Psittacidae').
subfamily_name(scarlet_macaw, 'Psittacinae').
genus_name(scarlet_macaw, 'Ara').
species_name(scarlet_macaw, 'Ara macao').

% --- Classification ---

class_name(scarlet_macaw, 'Aves').
order_name(scarlet_macaw, 'Psittaciformes').

% --- Distribution ---

continent(scarlet_macaw, 'Central America').
continent(scarlet_macaw, 'South America').

country(scarlet_macaw, 'Mexico').
country(scarlet_macaw, 'Costa Rica').
country(scarlet_macaw, 'Brazil').
country(scarlet_macaw, 'Peru').

% --- Habitat ---

habitat_type(scarlet_macaw, 'Tropical_rainforest').
habitat_type(scarlet_macaw, 'Lowland_forest').

% --- Diet ---

diet_type(scarlet_macaw, herbivore).

diet_item(scarlet_macaw, fruit).
diet_item(scarlet_macaw, nut).
diet_item(scarlet_macaw, seed).
diet_item(scarlet_macaw, flower).

diet_description(
    scarlet_macaw,
    'Frugivorous with a diet of fruits, nuts, and seeds.'
).

% --- Physical characteristics ---

weight_kg(scarlet_macaw, 1.0).
weight_range_kg(scarlet_macaw, 0.8, 1.2).

length_m(scarlet_macaw, 0.9).
length_range_m(scarlet_macaw, 0.8, 1.0).

wingspan_m(scarlet_macaw, 1.2).

% --- Life history ---

lifespan_years(scarlet_macaw, 40).
lifespan_years_max(scarlet_macaw, 60).

clutch_size_range(scarlet_macaw, 2, 4).
offspring_unit(scarlet_macaw, chick).

incubation_days(scarlet_macaw, 28).

sexual_maturity_years(scarlet_macaw, 5).

% --- Social behavior ---

social_structure(scarlet_macaw, flock).
social_structure(scarlet_macaw, paired).

typical_flock_size_range(scarlet_macaw, 10, 30).

activity_pattern(scarlet_macaw, diurnal).

% --- Conservation ---

conservation_status(scarlet_macaw, 'LC').
conservation_authority(scarlet_macaw, 'IUCN').

population_trend(scarlet_macaw, decreasing).

threats(scarlet_macaw, pet_trade).
threats(scarlet_macaw, habitat_loss).
threats(scarlet_macaw, deforestation).

% --- Behavior toward humans ---

wild(scarlet_macaw).
domesticated(scarlet_macaw, true).
domestication_status(scarlet_macaw, domesticated_companion).

normally_avoids_humans(scarlet_macaw, false).
human_interaction_risk(scarlet_macaw, low).
dangerous_to_humans(scarlet_macaw, false).
friendly_to_humans(scarlet_macaw, true).

% --- Plumage ---

plumage_color(scarlet_macaw, red_body).
plumage_color(scarlet_macaw, blue_wing).
plumage_color(scarlet_macaw, yellow_wing).

distinctive_marking(scarlet_macaw, colorful_plumage).
distinctive_marking(scarlet_macaw, large_hooked_beak).

% --- Unique traits ---

unique_trait(
    scarlet_macaw,
    'One of the most recognizable and colorful parrots.'
).

unique_trait(
    scarlet_macaw,
    'Pairs often mate for life.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(african_grey_parrot, scarlet_macaw).
same_subfamily(african_grey_parrot, scarlet_macaw).

closely_related(african_grey_parrot, scarlet_macaw).

not_same_genus(african_grey_parrot, scarlet_macaw).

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

% Parrots are not dangerous to humans.

% ============================================================
% END OF FILE
% ============================================================
% reptiles/crocodylidae.pl
%
% Crocodylidae knowledge base - Crocodiles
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
:- multifile(weight_kg_male/2).
:- multifile(weight_range_kg_male/3).
:- multifile(weight_kg_female/2).
:- multifile(weight_range_kg_female/3).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(length_m_male/2).
:- multifile(length_range_m_male/3).
:- multifile(length_m_female/2).
:- multifile(length_range_m_female/3).
:- multifile(bite_force_psi/2).
:- multifile(bite_force_description/2).
:- multifile(tooth_count/2).
:- multifile(tooth_count_range/3).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(incubation_days_range/3).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(temperature_dependent_sex_determination/1).
:- multifile(social_structure/2).
:- multifile(social_group_description/2).
:- multifile(activity_pattern/2).
:- multifile(maternal_care/1).
:- multifile(maternal_care_description/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(dangerous_when_hunting/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh_land/2).
:- multifile(swim_speed_kmh/2).
:- multifile(breath_hold_max_min/2).
:- multifile(communication/2).
:- multifile(vocalization_description/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(reptile/1).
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

taxon_rank(crocodylidae, family).
taxon_rank(crocodylinae, subfamily).
taxon_rank(crocodylus, genus).
taxon_rank(osteolaemus, genus).
taxon_rank(meleposuchus, genus).

taxon_rank(crocodylus_niloticus, species).
taxon_rank(crocodylus_porosus, species).
taxon_rank(osteolaemus_tetraspis, species).

taxon_parent(crocodylinae, crocodylidae).
taxon_parent(crocodylus, crocodylinae).
taxon_parent(osteolaemus, crocodylinae).
taxon_parent(meleposuchus, crocodylinae).

taxon_parent(crocodylus_niloticus, crocodylus).
taxon_parent(crocodylus_porosus, crocodylus).
taxon_parent(osteolaemus_tetraspis, osteolaemus).

% ============================================================
% NILE CROCODILE
% ============================================================

reptile(nile_crocodile).

common_name(nile_crocodile, 'Nile Crocodile').
scientific_name(nile_crocodile, 'Crocodylus niloticus').

taxon(nile_crocodile, crocodylidae).
taxon(nile_crocodile, crocodylinae).
taxon(nile_crocodile, crocodylus).
taxon(nile_crocodile, crocodylus_niloticus).

family_name(nile_crocodile, 'Crocodylidae').
subfamily_name(nile_crocodile, 'Crocodylinae').
genus_name(nile_crocodile, 'Crocodylus').
species_name(nile_crocodile, 'Crocodylus niloticus').

% --- Classification ---

class_name(nile_crocodile, 'Reptilia').
order_name(nile_crocodile, 'Crocodylia').

% --- Distribution ---

continent(nile_crocodile, 'Africa').

country(nile_crocodile, 'Kenya').
country(nile_crocodile, 'Tanzania').
country(nile_crocodile, 'South Africa').
country(nile_crocodile, 'Egypt').
country(nile_crocodile, 'Zimbabwe').
country(nile_crocodile, 'Botswana').
country(nile_crocodile, 'Madagascar').

% --- Habitat ---

habitat_type(nile_crocodile, 'River').
habitat_type(nile_crocodile, 'Lake').
habitat_type(nile_crocodile, 'Swamp').
habitat_type(nile_crocodile, 'Estuary').
habitat_type(nile_crocodile, 'Marsh').

% --- Diet ---

diet_type(nile_crocodile, carnivore).

diet_item(nile_crocodile, fish).
diet_item(nile_crocodile, zebra).
diet_item(nile_crocodile, wildebeest).
diet_item(nile_crocodile, bird).
diet_item(nile_crocodile, crocodile).
diet_item(nile_crocodile, antelope).
diet_item(nile_crocodile, carrion).

diet_description(
    nile_crocodile,
    'Opportunistic apex predator feeding on fish, mammals, birds, and other reptiles.'
).

% --- Physical characteristics ---

weight_kg(nile_crocodile, 500).
weight_range_kg(nile_crocodile, 300, 700).

weight_kg_male(nile_crocodile, 500).
weight_range_kg_male(nile_crocodile, 400, 700).

weight_kg_female(nile_crocodile, 250).
weight_range_kg_female(nile_crocodile, 200, 350).

length_m_male(nile_crocodile, 5.0).
length_range_m_male(nile_crocodile, 4.0, 6.0).

length_m_female(nile_crocodile, 3.5).
length_range_m_female(nile_crocodile, 3.0, 4.0).

length_m(nile_crocodile, 5.0).
length_range_m(nile_crocodile, 3.0, 6.0).

bite_force_psi(nile_crocodile, 5000).
bite_force_description(nile_crocodile, 'Strongest bite force of any living animal').

tooth_count(nile_crocodile, 60).
tooth_count_range(nile_crocodile, 50, 70).

% --- Life history ---

lifespan_years(nile_crocodile, 70).
lifespan_years_max(nile_crocodile, 100).

clutch_size_range(nile_crocodile, 40, 60).
offspring_unit(nile_crocodile, egg).

incubation_days(nile_crocodile, 85).
incubation_days_range(nile_crocodile, 75, 95).

sexual_maturity_years_female(nile_crocodile, 10).
sexual_maturity_years_male(nile_crocodile, 12).

temperature_dependent_sex_determination(nile_crocodile, true).

% --- Social behavior ---

social_structure(nile_crocodile, solitary_or_groups).
social_group_description(nile_crocodile, 'Sometimes forms groups basking on riverbanks').

activity_pattern(nile_crocodile, nocturnal).

maternal_care(nile_crocodile, true).
maternal_care_description(nile_crocodile, 'Mothers carry hatchlings in mouth to water').

% --- Conservation ---

conservation_status(nile_crocodile, 'LC').
conservation_authority(nile_crocodile, 'IUCN').

population_trend(nile_crocodile, stable).

threats(nile_crocodile, hunting_for_leather).
threats(nile_crocodile, habitat_loss).
threats(nile_crocodile, human_wildlife_conflict).

% --- Behavior toward humans ---

wild(nile_crocodile).
domesticated(nile_crocodile, false).

normally_avoids_humans(nile_crocodile, false).
dangerous_to_humans(nile_crocodile, true).
dangerous_when_threatened(nile_crocodile, true).
dangerous_when_hunting(nile_crocodile, true).

human_interaction_risk(nile_crocodile, high).

friendly_to_humans(nile_crocodile, false).

% Nile crocodiles are responsible for more human fatalities
% than any other crocodilian species.

% --- Locomotion ---

speed_kmh_land(nile_crocodile, 30).  % Short bursts
swim_speed_kmh(nile_crocodile, 20).
breath_hold_max_min(nile_crocodile, 30).

% --- Communication ---

communication(nile_crocodile, vocalization).
communication(nile_crocodile, body_language).
communication(nile_crocodile, bellowing).

vocalization_description(nile_crocodile, 'Deep growls, bellows, and hisses').

% --- Color variation ---

color_variation(nile_crocodile, olive_green).
color_variation(nile_crocodile, dark_brown).

distinctive_marking(nile_crocodile, bony_ridges_on_back).
distinctive_marking(nile_crocodile, v_shaped_snout).

% --- Unique traits ---

unique_trait(
    nile_crocodile,
    'Strongest bite force of any animal - up to 5,000 PSI.'
).

unique_trait(
    nile_crocodile,
    'Can survive for months without food.'
).

unique_trait(
    nile_crocodile,
    'Mothers carry hatchlings to water gently in their mouths.'
).

unique_trait(
    nile_crocodile,
    'Temperature-dependent sex determination - gender determined by incubation temperature.'
).

unique_trait(
    nile_crocodile,
    'One of the most dangerous animals in Africa.'
).

% ============================================================
% SALTWATER CROCODILE
% ============================================================

reptile(saltwater_crocodile).

common_name(saltwater_crocodile, 'Saltwater Crocodile').
common_name(saltwater_crocodile, 'Estuarine Crocodile').
common_name(saltwater_crocodile, 'Salty').
scientific_name(saltwater_crocodile, 'Crocodylus porosus').

taxon(saltwater_crocodile, crocodylidae).
taxon(saltwater_crocodile, crocodylinae).
taxon(saltwater_crocodile, crocodylus).
taxon(saltwater_crocodile, crocodylus_porosus).

family_name(saltwater_crocodile, 'Crocodylidae').
subfamily_name(saltwater_crocodile, 'Crocodylinae').
genus_name(saltwater_crocodile, 'Crocodylus').
species_name(saltwater_crocodile, 'Crocodylus porosus').

% --- Classification ---

class_name(saltwater_crocodile, 'Reptilia').
order_name(saltwater_crocodile, 'Crocodylia').

% --- Distribution ---

continent(saltwater_crocodile, 'Asia').
continent(saltwater_crocodile, 'Australia').

country(saltwater_crocodile, 'India').
country(saltwater_crocodile, 'Indonesia').
country(saltwater_crocodile, 'Australia').
country(saltwater_crocodile, 'Philippines').
country(saltwater_crocodile, 'Malaysia').
country(saltwater_crocodile, 'Papua_New_Guinea').

% --- Habitat ---

habitat_type(saltwater_crocodile, 'Estuary').
habitat_type(saltwater_crocodile, 'Coastal_waters').
habitat_type(saltwater_crocodile, 'River').
habitat_type(saltwater_crocodile, 'Mangrove_swamp').
habitat_type(saltwater_crocodile, 'Open_ocean').

% --- Diet ---

diet_type(saltwater_crocodile, carnivore).

diet_item(saltwater_crocodile, fish).
diet_item(saltwater_crocodile, mammal).
diet_item(saltwater_crocodile, bird).
diet_item(saltwater_crocodile, reptile).
diet_item(saltwater_crocodile, crustacean).

diet_description(
    saltwater_crocodile,
    'Apex predator with an extremely broad diet including fish, mammals, birds, and reptiles.'
).

% --- Physical characteristics ---

weight_kg(saltwater_crocodile, 600).
weight_range_kg(saltwater_crocodile, 400, 1000).

weight_kg_male(saltwater_crocodile, 700).
weight_range_kg_male(saltwater_crocodile, 500, 1000).

weight_kg_female(saltwater_crocodile, 350).
weight_range_kg_female(saltwater_crocodile, 250, 450).

length_m_male(saltwater_crocodile, 5.5).
length_range_m_male(saltwater_crocodile, 4.5, 7.0).

length_m_female(saltwater_crocodile, 3.5).

bite_force_psi(saltwater_crocodile, 3700).

% --- Life history ---

lifespan_years(saltwater_crocodile, 70).
lifespan_years_max(saltwater_crocodile, 100).

clutch_size_range(saltwater_crocodile, 40, 70).
offspring_unit(saltwater_crocodile, egg).

incubation_days(saltwater_crocodile, 85).

sexual_maturity_years_female(saltwater_crocodile, 12).
sexual_maturity_years_male(saltwater_crocodile, 16).

temperature_dependent_sex_determination(saltwater_crocodile, true).

% --- Social behavior ---

social_structure(saltwater_crocodile, solitary).
activity_pattern(saltwater_crocodile, nocturnal).

maternal_care(saltwater_crocodile, true).

% --- Conservation ---

conservation_status(saltwater_crocodile, 'LC').
conservation_authority(saltwater_crocodile, 'IUCN').

population_trend(saltwater_crocodile, increasing).

threats(saltwater_crocodile, hunting_for_leather).
threats(saltwater_crocodile, habitat_loss).

% --- Behavior toward humans ---

wild(saltwater_crocodile).
domesticated(saltwater_crocodile, false).

normally_avoids_humans(saltwater_crocodile, false).
dangerous_to_humans(saltwater_crocodile, true).
dangerous_when_threatened(saltwater_crocodile, true).
dangerous_when_hunting(saltwater_crocodile, true).

human_interaction_risk(saltwater_crocodile, high).

friendly_to_humans(saltwater_crocodile, false).

% Saltwater crocodiles are the most dangerous crocodilian
% to humans in Australia and Southeast Asia.

% --- Locomotion ---

swim_speed_kmh(saltwater_crocodile, 25).
breath_hold_max_min(saltwater_crocodile, 30).

% --- Color variation ---

color_variation(saltwater_crocodile, dark_gray).
color_variation(saltwater_crocodile, brown).

distinctive_marking(saltwater_crocodile, broader_snout_than_nile).
distinctive_marking(saltwater_crocodile, bony_ridges).

% --- Unique traits ---

unique_trait(
    saltwater_crocodile,
    'Largest living reptile and crocodilian species.'
).

unique_trait(
    saltwater_crocodile,
    'Can travel long distances in open ocean.'
).

unique_trait(
    saltwater_crocodile,
    'Tolerates saltwater through specialized salt glands.'
).

unique_trait(
    saltwater_crocodile,
    'Most dangerous crocodilian to humans.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(nile_crocodile, saltwater_crocodile).
same_subfamily(nile_crocodile, saltwater_crocodile).

same_genus(nile_crocodile, saltwater_crocodile).

closely_related(nile_crocodile, saltwater_crocodile).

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

potentially_dangerous_to_humans(nile_crocodile).
potentially_dangerous_to_humans(saltwater_crocodile).

requires_wild_animal_caution(nile_crocodile).
requires_wild_animal_caution(saltwater_crocodile).

% ============================================================
% END OF FILE
% ============================================================
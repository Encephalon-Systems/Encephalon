% reptiles/testudinidae.pl
%
% Testudinidae (tortoises) knowledge base
% Purpose:
%   Structured zoological facts for Lexicon Grammaticae.
%
% NOTE:
%   This file covers true tortoises (family Testudinidae, land-
%   dwelling) specifically. Sea turtles (Cheloniidae) and
%   freshwater turtles (e.g. Emydidae) are taxonomically distinct
%   families and are NOT represented here -- they would need their
%   own family file(s) rather than being folded into this one.
%
% Design principles: see mammals/canidae.pl for the shared
% conventions (explicit taxonomic ranks, structured values over
% prose, avoid unsupported universal claims).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(testudinidae, family).
taxon_rank(chelonoidis, genus).
taxon_rank(centrochelys, genus).
taxon_rank(chelonoidis_niger, species).
taxon_rank(centrochelys_sulcata, species).

taxon_parent(chelonoidis, testudinidae).
taxon_parent(centrochelys, testudinidae).
taxon_parent(chelonoidis_niger, chelonoidis).
taxon_parent(centrochelys_sulcata, centrochelys).

% ============================================================
% GALAPAGOS TORTOISE
% ============================================================

reptile(galapagos_tortoise).

common_name(galapagos_tortoise, 'Galapagos Tortoise').
scientific_name(galapagos_tortoise, 'Chelonoidis niger').

% NOTE: "Chelonoidis niger" is treated here as a species complex
% covering multiple island subspecies (some sources list these as
% full species). Traits below are representative of the complex,
% not any single island population -- shell shape in particular
% varies considerably by island (see shell_shape note).

taxon(galapagos_tortoise, testudinidae).
taxon(galapagos_tortoise, chelonoidis).
taxon(galapagos_tortoise, chelonoidis_niger).

family_name(galapagos_tortoise, 'Testudinidae').
genus_name(galapagos_tortoise, 'Chelonoidis').
species_name(galapagos_tortoise, 'Chelonoidis niger').

class_name(galapagos_tortoise, 'Reptilia').
order_name(galapagos_tortoise, 'Testudines').

% --- Distribution ---

continent(galapagos_tortoise, 'South America').
country(galapagos_tortoise, 'Ecuador').

% --- Habitat ---

habitat_type(galapagos_tortoise, 'Grassland').
habitat_type(galapagos_tortoise, 'Scrubland').
habitat_type(galapagos_tortoise, 'Volcanic highlands').

% --- Diet ---

diet_type(galapagos_tortoise, herbivore).

diet_item(galapagos_tortoise, grass).
diet_item(galapagos_tortoise, cactus).
diet_item(galapagos_tortoise, fruit).
diet_item(galapagos_tortoise, leaves).

diet_description(
    galapagos_tortoise,
    'Grazes on grasses, cactus pads and fruit, and other low vegetation; food accessibility relates closely to shell shape.'
).

% --- Physical characteristics ---

weight_kg(galapagos_tortoise, 250).
weight_range_kg(galapagos_tortoise, 90, 300).

length_m(galapagos_tortoise, 1.2).
height_m(galapagos_tortoise, 0.75).

shell_shape(galapagos_tortoise, variable_dome_or_saddleback).

% NOTE: Domed shells are associated with humid highland populations
% grazing low vegetation; saddleback shells (raised at the front)
% are associated with arid lowland populations browsing taller
% cactus and scrub. This is a population-level pattern, not a
% fixed species trait.

% --- Life history ---

lifespan_years(galapagos_tortoise, 100).

% NOTE: Some individuals are documented well past 150 years; wild
% lifespan data is inherently harder to verify than captive
% records. Treat the value above as a well-supported baseline,
% not a maximum.

clutch_size_range(galapagos_tortoise, 2, 20).
incubation_days_range(galapagos_tortoise, 120, 140).
offspring_unit(galapagos_tortoise, hatchlings).

% --- Behavior ---

social_structure(galapagos_tortoise, solitary).
activity_pattern(galapagos_tortoise, diurnal).

speed_kmh(galapagos_tortoise, 0.3).

% --- Behavior toward humans ---

wild(galapagos_tortoise).
domesticated(galapagos_tortoise, false).
dangerous_to_humans(galapagos_tortoise, false).

% --- Conservation ---

conservation_status(galapagos_tortoise, 'CR').
conservation_authority(galapagos_tortoise, 'IUCN').

% NOTE: Status varies significantly by island population/subspecies
% -- some are Vulnerable, others Critically Endangered, and the
% Fernandina population was presumed extinct for over a century
% before a living individual was confirmed in 2019. This entry
% uses the more cautious end of that range rather than averaging
% across very different population statuses.

threats(galapagos_tortoise, introduced_species).
threats(galapagos_tortoise, historical_hunting).
threats(galapagos_tortoise, habitat_loss).

% --- Notable facts ---

unique_trait(
    galapagos_tortoise,
    'Largest living tortoise species; acts as an ecosystem engineer, shaping vegetation and dispersing seeds across its island habitat.'
).

% ============================================================
% SULCATA TORTOISE
% ============================================================

reptile(sulcata_tortoise).

common_name(sulcata_tortoise, 'Sulcata Tortoise').
alternative_scientific_name(sulcata_tortoise, 'African Spurred Tortoise').
scientific_name(sulcata_tortoise, 'Centrochelys sulcata').

taxon(sulcata_tortoise, testudinidae).
taxon(sulcata_tortoise, centrochelys).
taxon(sulcata_tortoise, centrochelys_sulcata).

family_name(sulcata_tortoise, 'Testudinidae').
genus_name(sulcata_tortoise, 'Centrochelys').
species_name(sulcata_tortoise, 'Centrochelys sulcata').

class_name(sulcata_tortoise, 'Reptilia').
order_name(sulcata_tortoise, 'Testudines').

% --- Distribution ---

continent(sulcata_tortoise, 'Africa').

% --- Habitat ---

habitat_type(sulcata_tortoise, 'Desert').
habitat_type(sulcata_tortoise, 'Savanna').
habitat_type(sulcata_tortoise, 'Grassland').

% --- Diet ---

diet_type(sulcata_tortoise, herbivore).

diet_item(sulcata_tortoise, grass).
diet_item(sulcata_tortoise, weed).
diet_item(sulcata_tortoise, succulent).

diet_description(
    sulcata_tortoise,
    'Grazes primarily on grasses and low, tough vegetation; well adapted to arid conditions with strict water conservation.'
).

% --- Physical characteristics ---

weight_kg(sulcata_tortoise, 70).
weight_range_kg(sulcata_tortoise, 30, 105).

length_m(sulcata_tortoise, 0.75).

% --- Life history ---

lifespan_years(sulcata_tortoise, 70).

% --- Behavior ---

social_structure(sulcata_tortoise, solitary).
activity_pattern(sulcata_tortoise, diurnal).

burrowing_behavior(sulcata_tortoise, true).

% NOTE: Burrows (sometimes several meters deep) provide refuge from
% extreme desert heat; this is a defining behavioral adaptation for
% the species, not an occasional habit.

% --- Behavior toward humans ---

wild(sulcata_tortoise).
domesticated(sulcata_tortoise, false).
dangerous_to_humans(sulcata_tortoise, false).

% --- Conservation ---

conservation_status(sulcata_tortoise, 'VU').
conservation_authority(sulcata_tortoise, 'IUCN').

% NOTE: IUCN's official Red List assessment (1996) lists Vulnerable;
% a 2013 provisional reassessment by the IUCN Tortoise and
% Freshwater Turtle Specialist Group suggested Endangered. This
% entry uses the current official Red List category.

threats(sulcata_tortoise, habitat_loss).
threats(sulcata_tortoise, pet_trade_collection).

% --- Notable facts ---

unique_trait(
    sulcata_tortoise,
    'Third-largest tortoise species in the world; digs extensive burrows to escape extreme desert heat.'
).

% NOTE: Frequently sold in the exotic pet trade while still small;
% its eventual size (up to 100+ kg) and decades-long lifespan make
% it a poor fit for most home enclosures, contributing to a well-
% documented pattern of abandonment and rehoming later in life.

% ============================================================
% END OF FILE
% ============================================================
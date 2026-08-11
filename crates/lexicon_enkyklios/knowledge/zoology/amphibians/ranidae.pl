% amphibians/ranidae.pl
%
% Ranidae knowledge base - True Frogs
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
:- multifile(preferred_water_temp_c/2).
:- multifile(preferred_water_temp_range_c/3).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(tongue_extension_cm/2).
:- multifile(tongue_extension_percent_body_length/2).
:- multifile(weight_kg/2).
:- multifile(weight_range_kg/3).
:- multifile(length_m/2).
:- multifile(length_range_m/3).
:- multifile(length_max_m/2).
:- multifile(jump_distance_m/2).
:- multifile(jump_distance_body_lengths/2).
:- multifile(swim_speed_kmh/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(incubation_days/2).
:- multifile(tadpole_duration_months/2).
:- multifile(tadpole_duration_range_months/3).
:- multifile(sexual_maturity_years/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(social_structure/2).
:- multifile(territorial_male/1).
:- multifile(activity_pattern/2).
:- multifile(breeding_season/2).
:- multifile(breeding_season_months/2).
:- multifile(breeding_call/1).
:- multifile(vocalization/2).
:- multifile(vocalization_description/2).
:- multifile(call_range_m/2).
:- multifile(call_range_km/2).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(invasive_species/1).
:- multifile(invasive_range/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(oxygen_absorption_skin_percent/2).
:- multifile(oxygen_absorption_lungs_percent/2).
:- multifile(cutaneous_respiration/1).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(amphibian/1).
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

taxon_rank(ranidae, family).
taxon_rank(raninae, subfamily).
taxon_rank(lithobates, genus).
taxon_rank(rana, genus).
taxon_rank(pelophylax, genus).

taxon_rank(lithobates_catesbeianus, species).
taxon_rank(rana_clamitans, species).
taxon_rank(pelophylax_lessonae, species).

taxon_parent(raninae, ranidae).
taxon_parent(lithobates, raninae).
taxon_parent(rana, raninae).
taxon_parent(pelophylax, raninae).

taxon_parent(lithobates_catesbeianus, lithobates).
taxon_parent(rana_clamitans, rana).
taxon_parent(pelophylax_lessonae, pelophylax).

% ============================================================
% AMERICAN BULLFROG
% ============================================================

amphibian(bullfrog).

common_name(bullfrog, 'American Bullfrog').
scientific_name(bullfrog, 'Lithobates catesbeianus').
alternative_scientific_name(bullfrog, 'Rana catesbeiana').

taxon(bullfrog, ranidae).
taxon(bullfrog, raninae).
taxon(bullfrog, lithobates).
taxon(bullfrog, lithobates_catesbeianus).

family_name(bullfrog, 'Ranidae').
subfamily_name(bullfrog, 'Raninae').
genus_name(bullfrog, 'Lithobates').
species_name(bullfrog, 'Lithobates catesbeianus').

% --- Classification ---

class_name(bullfrog, 'Amphibia').
order_name(bullfrog, 'Anura').

% --- Distribution ---

continent(bullfrog, 'North America').

country(bullfrog, 'USA').
country(bullfrog, 'Canada').
country(bullfrog, 'Mexico').

% --- Habitat ---

habitat_type(bullfrog, 'Pond').
habitat_type(bullfrog, 'Lake').
habitat_type(bullfrog, 'Swamp').
habitat_type(bullfrog, 'Slow_stream').
habitat_type(bullfrog, 'Marshes').
habitat_type(bullfrog, 'Canals').

preferred_water_temp_c(bullfrog, 20).
preferred_water_temp_range_c(bullfrog, 15, 25).

% --- Diet ---

diet_type(bullfrog, carnivore).

diet_item(bullfrog, insect).
diet_item(bullfrog, fish).
diet_item(bullfrog, frog).
diet_item(bullfrog, crustacean).
diet_item(bullfrog, small_bird).
diet_item(bullfrog, snake).
diet_item(bullfrog, tadpole).
diet_item(bullfrog, small_mammal).

diet_description(
    bullfrog,
    'Opportunistic carnivore feeding on a wide variety of prey including insects, fish, and other vertebrates.'
).

tongue_extension_cm(bullfrog, 10).
tongue_extension_percent_body_length(bullfrog, 50).

% --- Physical characteristics ---

weight_kg(bullfrog, 0.7).
weight_range_kg(bullfrog, 0.5, 1.0).

length_m(bullfrog, 0.18).
length_range_m(bullfrog, 0.15, 0.20).
length_max_m(bullfrog, 0.25).

jump_distance_m(bullfrog, 3).
jump_distance_body_lengths(bullfrog, 20).

% --- Life history ---

lifespan_years(bullfrog, 10).
lifespan_years_max(bullfrog, 16).

clutch_size_range(bullfrog, 10000, 25000).
offspring_unit(bullfrog, egg).

incubation_days(bullfrog, 5).
tadpole_duration_months(bullfrog, 12).
tadpole_duration_range_months(bullfrog, 6, 18).

sexual_maturity_years_female(bullfrog, 2).
sexual_maturity_years_male(bullfrog, 2).

% --- Social behavior ---

social_structure(bullfrog, solitary).
territorial_male(bullfrog, true).
activity_pattern(bullfrog, nocturnal).

breeding_season(bullfrog, summer).
breeding_season_months(bullfrog, may_july).

% --- Communication ---

vocalization(bullfrog, jug_o_rum).
vocalization_description(bullfrog, 'Deep "jug-o-rum" call').

call_range_m(bullfrog, 100).
call_range_km(bullfrog, 0.1).

breeding_call(bullfrog, true).

% --- Conservation ---

conservation_status(bullfrog, 'LC').
conservation_authority(bullfrog, 'IUCN').

population_trend(bullfrog, stable).

threats(bullfrog, habitat_loss).
threats(bullfrog, pollution).
threats(bullfrog, disease).

invasive_species(bullfrog, true).
invasive_range(bullfrog, 'Introduced to Europe, Asia, and South America').

% --- Behavior toward humans ---

wild(bullfrog).
domesticated(bullfrog, false).

normally_avoids_humans(bullfrog, true).
dangerous_to_humans(bullfrog, false).

human_interaction_risk(bullfrog, low).

friendly_to_humans(bullfrog, false).

% Bullfrogs are not dangerous to humans.

% --- Locomotion ---

swim_speed_kmh(bullfrog, 2).
jump_distance_m(bullfrog, 3).

% --- Physiology ---

oxygen_absorption_skin_percent(bullfrog, 40).
oxygen_absorption_lungs_percent(bullfrog, 60).

cutaneous_respiration(bullfrog, true).

% --- Color variation ---

color_variation(bullfrog, olive_green).
color_variation(bullfrog, brown).
color_variation(bullfrog, dark_brown).

distinctive_marking(bullfrog, webbed_hind_feet).
distinctive_marking(bullfrog, large_tympanum).
distinctive_marking(bullfrog, smooth_skin).

% --- Unique traits ---

unique_trait(
    bullfrog,
    'Largest true frog species in North America.'
).

unique_trait(
    bullfrog,
    'Can leap up to 3 meters - approximately 20 times its body length.'
).

unique_trait(
    bullfrog,
    'Eyes and nostrils positioned on the top of the head for submerged observation.'
).

unique_trait(
    bullfrog,
    'Breathes through both lungs and skin (cutaneous respiration).'
).

unique_trait(
    bullfrog,
    'Considered an invasive species in many regions outside its native range.'
).

% ============================================================
% GREEN FROG
% ============================================================

amphibian(green_frog).

common_name(green_frog, 'Green Frog').
scientific_name(green_frog, 'Rana clamitans').

taxon(green_frog, ranidae).
taxon(green_frog, raninae).
taxon(green_frog, rana).
taxon(green_frog, rana_clamitans).

family_name(green_frog, 'Ranidae').
subfamily_name(green_frog, 'Raninae').
genus_name(green_frog, 'Rana').
species_name(green_frog, 'Rana clamitans').

% --- Classification ---

class_name(green_frog, 'Amphibia').
order_name(green_frog, 'Anura').

% --- Distribution ---

continent(green_frog, 'North America').

country(green_frog, 'USA').
country(green_frog, 'Canada').

% --- Habitat ---

habitat_type(green_frog, 'Pond').
habitat_type(green_frog, 'Lake').
habitat_type(green_frog, 'Stream').
habitat_type(green_frog, 'Swamp').
habitat_type(green_frog, 'Wetland').

% --- Diet ---

diet_type(green_frog, carnivore).

diet_item(green_frog, insect).
diet_item(green_frog, worm).
diet_item(green_frog, small_fish).
diet_item(green_frog, spider).

diet_description(
    green_frog,
    'Carnivore feeding primarily on insects and other small invertebrates.'
).

% --- Physical characteristics ---

weight_kg(green_frog, 0.05).
weight_range_kg(green_frog, 0.02, 0.10).

length_m(green_frog, 0.09).
length_range_m(green_frog, 0.07, 0.11).

jump_distance_m(green_frog, 1.5).

% --- Life history ---

lifespan_years(green_frog, 5).
lifespan_years_max(green_frog, 8).

clutch_size_range(green_frog, 1000, 5000).
offspring_unit(green_frog, egg).

tadpole_duration_months(green_frog, 2).
tadpole_duration_range_months(green_frog, 1.5, 3).

sexual_maturity_years(green_frog, 1).

% --- Social behavior ---

social_structure(green_frog, solitary).
activity_pattern(green_frog, diurnal_nocturnal).

% --- Communication ---

vocalization(green_frog, banjo_twang).
vocalization_description(green_frog, 'Sounds like a banjo string being plucked').

% --- Conservation ---

conservation_status(green_frog, 'LC').
conservation_authority(green_frog, 'IUCN').

population_trend(green_frog, stable).

threats(green_frog, habitat_loss).
threats(green_frog, pollution).

% --- Behavior toward humans ---

wild(green_frog).
domesticated(green_frog, false).

normally_avoids_humans(green_frog, true).
dangerous_to_humans(green_frog, false).

human_interaction_risk(green_frog, low).

% --- Color variation ---

color_variation(green_frog, green).
color_variation(green_frog, brown_green).

distinctive_marking(green_frog, dorsal_ridges).
distinctive_marking(green_frog, webbed_feet).

% --- Unique traits ---

unique_trait(
    green_frog,
    'Distinctive banjo-like call frequently heard near ponds.'
).

unique_trait(
    green_frog,
    'Has prominent dorsal ridges running down the back.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(bullfrog, green_frog).
same_subfamily(bullfrog, green_frog).

closely_related(bullfrog, green_frog).

not_same_genus(bullfrog, green_frog).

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

% Frogs are not dangerous to humans.

% ============================================================
% END OF FILE
% ============================================================
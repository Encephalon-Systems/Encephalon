% mammals/cetacea.pl
%
% Cetacea knowledge base - Whales, Dolphins, and Porpoises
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
:- multifile(genus_name/2).
:- multifile(species_name/2).
:- multifile(subfamily_name/2).
:- multifile(order_name/2).
:- multifile(suborder_name/2).
:- multifile(class_name/2).
:- multifile(continent/2).
:- multifile(ocean/2).
:- multifile(habitat_type/2).
:- multifile(preferred_depth_m/2).
:- multifile(preferred_depth_range_m/3).
:- multifile(dive_depth_max_m/2).
:- multifile(diet_type/2).
:- multifile(feeding_method/2).
:- multifile(feeding_strategy/2).
:- multifile(diet_item/2).
:- multifile(daily_food_kg/2).
:- multifile(daily_food_kg_max/2).
:- multifile(daily_food_percent_body_weight/2).
:- multifile(diet_description/2).
:- multifile(diet_ecotype_variation/1).
:- multifile(baleen_plate_count/2).
:- multifile(baleen_length_m/2).
:- multifile(weight_kg/2).
:- multifile(weight_kg_max/2).
:- multifile(weight_kg_female/2).
:- multifile(weight_kg_male/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_kg_tongue/2).
:- multifile(weight_kg_heart/2).
:- multifile(length_m/2).
:- multifile(length_m_max/2).
:- multifile(length_m_male/2).
:- multifile(length_m_female/2).
:- multifile(length_range_m/3).
:- multifile(length_m_calf/2).
:- multifile(brain_weight_kg/2).
:- multifile(brain_to_body_ratio/2).
:- multifile(dorsal_fin_height_m_male/2).
:- multifile(dorsal_fin_height_m_female/2).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(lifespan_years_female/2).
:- multifile(lifespan_years_male/2).
:- multifile(gestation_days/2).
:- multifile(offspring_count_range/3).
:- multifile(offspring_unit/2).
:- multifile(birth_weight_kg/2).
:- multifile(birth_weight_range_kg/3).
:- multifile(birth_length_m/2).
:- multifile(weaning_age_months/2).
:- multifile(sexual_maturity_years_female/2).
:- multifile(sexual_maturity_years_male/2).
:- multifile(calving_interval_years/2).
:- multifile(social_structure/2).
:- multifile(typical_group_size_range/3).
:- multifile(typical_pod_size_range/3).
:- multifile(pod_size_max/2).
:- multifile(activity_pattern/2).
:- multifile(sleep_hours/2).
:- multifile(sleep_pattern/2).
:- multifile(dive_duration_min/2).
:- multifile(dive_duration_max_min/2).
:- multifile(breath_hold_min/2).
:- multifile(migratory/2).
:- multifile(migration_distance_km/2).
:- multifile(territorial/1).
:- multifile(home_range_sqkm/2).
:- multifile(communication/2).
:- multifile(communication_function/3).
:- multifile(communication_range_km/2).
:- multifile(sound_level_db/2).
:- multifile(echolocation/1).
:- multifile(echolocation_frequency_khz/2).
:- multifile(ecotype_dialects/1).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_size/2).
:- multifile(population_size_range/3).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(normally_avoids_humans/2).
:- multifile(human_interaction_risk/2).
:- multifile(dangerous_to_humans/2).
:- multifile(friendly_to_humans/2).
:- multifile(relationship_to_humans/2).
:- multifile(speed_kmh_cruise/2).
:- multifile(speed_kmh_max/2).
:- multifile(jump_height_m/2).
:- multifile(jump_distance_m/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(mammal/1).
:- multifile(same_family/2).
:- multifile(same_order/2).
:- multifile(same_suborder/2).
:- multifile(same_subfamily/2).
:- multifile(same_genus/2).
:- multifile(closely_related/2).
:- multifile(not_same_family/2).
:- multifile(same_taxon_rank/3).
:- multifile(species_of/2).
:- multifile(family_of/2).
:- multifile(genus_of/2).
:- multifile(order_of/2).
:- multifile(suborder_of/2).
:- multifile(is_family/1).
:- multifile(is_genus/1).
:- multifile(is_species/1).
:- multifile(is_order/1).
:- multifile(is_suborder/1).
:- multifile(wild_animal/1).
:- multifile(not_domesticated/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(cetacea, order).
taxon_rank(mysticeti, suborder).
taxon_rank(odontoceti, suborder).
taxon_rank(balaenopteridae, family).
taxon_rank(delphinidae, family).
taxon_rank(balaenoptera, genus).
taxon_rank(tursiops, genus).
taxon_rank(orcella, genus).
taxon_rank(megaptera, genus).

taxon_rank(balaenoptera_musculus, species).
taxon_rank(tursiops_truncatus, species).
taxon_rank(orcella_orca, species).
taxon_rank(megaptera_novaeangliae, species).

taxon_parent(mysticeti, cetacea).
taxon_parent(odontoceti, cetacea).
taxon_parent(balaenopteridae, mysticeti).
taxon_parent(delphinidae, odontoceti).
taxon_parent(balaenoptera, balaenopteridae).
taxon_parent(megaptera, balaenopteridae).
taxon_parent(tursiops, delphinidae).
taxon_parent(orcella, delphinidae).

taxon_parent(balaenoptera_musculus, balaenoptera).
taxon_parent(megaptera_novaeangliae, megaptera).
taxon_parent(tursiops_truncatus, tursiops).
taxon_parent(orcella_orca, orcella).

% ============================================================
% BLUE WHALE
% ============================================================

mammal(blue_whale).

common_name(blue_whale, 'Blue Whale').
scientific_name(blue_whale, 'Balaenoptera musculus').

taxon(blue_whale, cetacea).
taxon(blue_whale, mysticeti).
taxon(blue_whale, balaenopteridae).
taxon(blue_whale, balaenoptera).
taxon(blue_whale, balaenoptera_musculus).

order_name(blue_whale, 'Cetacea').
suborder_name(blue_whale, 'Mysticeti').
family_name(blue_whale, 'Balaenopteridae').
genus_name(blue_whale, 'Balaenoptera').
species_name(blue_whale, 'Balaenoptera musculus').

% --- Classification ---

class_name(blue_whale, 'Mammalia').

% --- Distribution ---

continent(blue_whale, 'All oceans').

ocean(blue_whale, 'Atlantic').
ocean(blue_whale, 'Pacific').
ocean(blue_whale, 'Indian').
ocean(blue_whale, 'Southern').
ocean(blue_whale, 'Arctic').

% --- Habitat ---

habitat_type(blue_whale, 'Open_ocean').
habitat_type(blue_whale, 'Pelagic_waters').
habitat_type(blue_whale, 'Polar_waters').
habitat_type(blue_whale, 'Temperate_waters').

preferred_depth_m(blue_whale, 100).
dive_depth_max_m(blue_whale, 500).

% --- Diet ---

diet_type(blue_whale, carnivore).
feeding_method(blue_whale, filter_feeder).

diet_item(blue_whale, krill).
diet_item(blue_whale, copepod).
diet_item(blue_whale, small_fish).

daily_food_kg(blue_whale, 4000).
daily_food_kg_max(blue_whale, 8000).

diet_description(
    blue_whale,
    'Primarily feeds on krill, consuming up to 40 million daily during feeding season.'
).

baleen_plate_count(blue_whale, 400).
baleen_length_m(blue_whale, 1.0).

% --- Physical characteristics ---

weight_kg(blue_whale, 200000).
weight_kg_max(blue_whale, 300000).

weight_kg_tongue(blue_whale, 2700).
weight_kg_heart(blue_whale, 600).

length_m(blue_whale, 30).
length_m_max(blue_whale, 33.5).

length_m_calf(blue_whale, 7.0).

% --- Life history ---

lifespan_years(blue_whale, 80).
lifespan_years_max(blue_whale, 110).

gestation_days(blue_whale, 365).

offspring_count_range(blue_whale, 1, 1).
offspring_unit(blue_whale, calf).

birth_weight_kg(blue_whale, 2500).
birth_length_m(blue_whale, 7.0).

weaning_age_months(blue_whale, 8).

sexual_maturity_years_female(blue_whale, 10).
sexual_maturity_years_male(blue_whale, 10).

calving_interval_years(blue_whale, 3).

% --- Social behavior ---

social_structure(blue_whale, solitary).
social_structure(blue_whale, small_groups).

typical_group_size_range(blue_whale, 1, 5).

migratory(blue_whale, true).
migration_distance_km(blue_whale, 10000).

activity_pattern(blue_whale, diurnal_nocturnal).

dive_duration_min(blue_whale, 30).
dive_duration_max_min(blue_whale, 45).

breath_hold_min(blue_whale, 30).

% --- Conservation ---

conservation_status(blue_whale, 'EN').
conservation_authority(blue_whale, 'IUCN').

population_size(blue_whale, 20000).
population_size_range(blue_whale, 10000, 25000).
population_trend(blue_whale, increasing).

threats(blue_whale, historical_whaling).
threats(blue_whale, climate_change).
threats(blue_whale, ship_strikes).
threats(blue_whale, ocean_noise_pollution).
threats(blue_whale, habitat_degradation).

% --- Behavior toward humans ---

wild(blue_whale).
domesticated(blue_whale, false).

normally_avoids_humans(blue_whale, true).

human_interaction_risk(blue_whale, low).
dangerous_to_humans(blue_whale, false).
friendly_to_humans(blue_whale, false).

% --- Locomotion ---

speed_kmh_cruise(blue_whale, 20).
speed_kmh_max(blue_whale, 50).

% --- Communication ---

communication(blue_whale, song).
communication(blue_whale, vocalization).
communication(blue_whale, pulse_call).

communication_range_km(blue_whale, 1600).

sound_level_db(blue_whale, 188).

% --- Color variation ---

color_variation(blue_whale, blue_gray).
color_variation(blue_whale, light_gray).

distinctive_marking(blue_whale, mottled_appearance).
distinctive_marking(blue_whale, small_dorsal_fin).
distinctive_marking(blue_whale, pale_underside).

% --- Unique traits ---

unique_trait(
    blue_whale,
    'Largest animal ever to exist on Earth.'
).

unique_trait(
    blue_whale,
    'Loudest animal - vocalizations reach 188 dB.'
).

unique_trait(
    blue_whale,
    'Heart weighs as much as a small car (600 kg).'
).

unique_trait(
    blue_whale,
    'Tongue weighs as much as an elephant (2700 kg).'
).

unique_trait(
    blue_whale,
    'Migrates up to 10,000 km annually between feeding and breeding grounds.'
).

% ============================================================
% BOTTLENOSE DOLPHIN
% ============================================================

mammal(bottlenose_dolphin).

common_name(bottlenose_dolphin, 'Bottlenose Dolphin').
scientific_name(bottlenose_dolphin, 'Tursiops truncatus').

taxon(bottlenose_dolphin, cetacea).
taxon(bottlenose_dolphin, odontoceti).
taxon(bottlenose_dolphin, delphinidae).
taxon(bottlenose_dolphin, tursiops).
taxon(bottlenose_dolphin, tursiops_truncatus).

order_name(bottlenose_dolphin, 'Cetacea').
suborder_name(bottlenose_dolphin, 'Odontoceti').
family_name(bottlenose_dolphin, 'Delphinidae').
genus_name(bottlenose_dolphin, 'Tursiops').
species_name(bottlenose_dolphin, 'Tursiops truncatus').

% --- Classification ---

class_name(bottlenose_dolphin, 'Mammalia').

% --- Distribution ---

continent(bottlenose_dolphin, 'All_tropical_oceans').
continent(bottlenose_dolphin, 'All_temperate_oceans').

ocean(bottlenose_dolphin, 'Atlantic').
ocean(bottlenose_dolphin, 'Pacific').
ocean(bottlenose_dolphin, 'Indian').

% --- Habitat ---

habitat_type(bottlenose_dolphin, 'Coastal_waters').
habitat_type(bottlenose_dolphin, 'Estuaries').
habitat_type(bottlenose_dolphin, 'Open_ocean').
habitat_type(bottlenose_dolphin, 'Bay').
habitat_type(bottlenose_dolphin, 'Lagoons').

preferred_depth_m(bottlenose_dolphin, 20).
preferred_depth_range_m(bottlenose_dolphin, 5, 30).
dive_depth_max_m(bottlenose_dolphin, 300).

% --- Diet ---

diet_type(bottlenose_dolphin, carnivore).

diet_item(bottlenose_dolphin, fish).
diet_item(bottlenose_dolphin, squid).
diet_item(bottlenose_dolphin, crustacean).
diet_item(bottlenose_dolphin, octopus).

daily_food_kg(bottlenose_dolphin, 15).
daily_food_percent_body_weight(bottlenose_dolphin, 6).

diet_description(
    bottlenose_dolphin,
    'Opportunistic carnivore feeding on fish, squid, and crustaceans.'
).

% --- Physical characteristics ---

weight_kg(bottlenose_dolphin, 250).
weight_range_kg(bottlenose_dolphin, 150, 350).

length_m(bottlenose_dolphin, 3.5).
length_range_m(bottlenose_dolphin, 2.5, 4.0).

brain_weight_kg(bottlenose_dolphin, 1.6).
brain_to_body_ratio(bottlenose_dolphin, 0.0064).

% --- Life history ---

lifespan_years(bottlenose_dolphin, 40).
lifespan_years_max(bottlenose_dolphin, 50).

gestation_days(bottlenose_dolphin, 365).

offspring_count_range(bottlenose_dolphin, 1, 1).
offspring_unit(bottlenose_dolphin, calf).

birth_weight_kg(bottlenose_dolphin, 15).
birth_weight_range_kg(bottlenose_dolphin, 12, 20).

weaning_age_months(bottlenose_dolphin, 18).

sexual_maturity_years_female(bottlenose_dolphin, 8).
sexual_maturity_years_male(bottlenose_dolphin, 10).

calving_interval_years(bottlenose_dolphin, 3).

% --- Social behavior ---

social_structure(bottlenose_dolphin, complex_social_groups).
social_structure(bottlenose_dolphin, fission_fusion_society).

typical_group_size_range(bottlenose_dolphin, 10, 30).
pod_size_max(bottlenose_dolphin, 100).

activity_pattern(bottlenose_dolphin, diurnal).
sleep_hours(bottlenose_dolphin, 8).
sleep_pattern(bottlenose_dolphin, unihemispheric).

dive_duration_min(bottlenose_dolphin, 5).
dive_duration_max_min(bottlenose_dolphin, 15).

breath_hold_min(bottlenose_dolphin, 15).

migratory(bottlenose_dolphin, false).
territorial(bottlenose_dolphin, true).
home_range_sqkm(bottlenose_dolphin, 100).

% --- Communication ---

communication(bottlenose_dolphin, signature_whistle).
communication(bottlenose_dolphin, click).
communication(bottlenose_dolphin, burst_pulse).
communication(bottlenose_dolphin, body_language).

communication_function(bottlenose_dolphin, signature_whistle, individual_identification).
communication_function(bottlenose_dolphin, click, echolocation).
communication_function(bottlenose_dolphin, burst_pulse, emotional_state).

echolocation(bottlenose_dolphin, true).
echolocation_frequency_khz(bottlenose_dolphin, 120).

% --- Conservation ---

conservation_status(bottlenose_dolphin, 'LC').
conservation_authority(bottlenose_dolphin, 'IUCN').

population_size(bottlenose_dolphin, 600000).
population_trend(bottlenose_dolphin, unknown).

threats(bottlenose_dolphin, bycatch).
threats(bottlenose_dolphin, pollution).
threats(bottlenose_dolphin, ship_strikes).
threats(bottlenose_dolphin, noise_pollution).
threats(bottlenose_dolphin, habitat_degradation).

% --- Behavior toward humans ---

wild(bottlenose_dolphin).
domesticated(bottlenose_dolphin, false).

normally_avoids_humans(bottlenose_dolphin, false).
human_interaction_risk(bottlenose_dolphin, low).
dangerous_to_humans(bottlenose_dolphin, false).
friendly_to_humans(bottlenose_dolphin, true).

relationship_to_humans(bottlenose_dolphin, curious_and_interactive).

% --- Locomotion ---

speed_kmh_cruise(bottlenose_dolphin, 25).
speed_kmh_max(bottlenose_dolphin, 55).

jump_height_m(bottlenose_dolphin, 5).
jump_distance_m(bottlenose_dolphin, 10).

% --- Color variation ---

color_variation(bottlenose_dolphin, dark_gray).
color_variation(bottlenose_dolphin, light_gray).
color_variation(bottlenose_dolphin, white).
color_variation(bottlenose_dolphin, pink).

distinctive_marking(bottlenose_dolphin, curved_dorsal_fin).
distinctive_marking(bottlenose_dolphin, bottle_shaped_snout).
distinctive_marking(bottlenose_dolphin, light_underside).

% --- Unique traits ---

unique_trait(
    bottlenose_dolphin,
    'Highly intelligent - exhibits self-awareness and complex cognition.'
).

unique_trait(
    bottlenose_dolphin,
    'Sophisticated echolocation system for navigation and hunting.'
).

unique_trait(
    bottlenose_dolphin,
    'Individual signature whistles for identification.'
).

unique_trait(
    bottlenose_dolphin,
    'Demonstrates tool use (sponging behavior).'
).

unique_trait(
    bottlenose_dolphin,
    'Exhibits cultural transmission of behaviors.'
).

% ============================================================
% ORCA (KILLER WHALE)
% ============================================================

mammal(orca).

common_name(orca, 'Orca').
common_name(orca, 'Killer Whale').
scientific_name(orca, 'Orcinus orca').

taxon(orca, cetacea).
taxon(orca, odontoceti).
taxon(orca, delphinidae).
taxon(orca, orcella).
taxon(orca, orcella_orca).

order_name(orca, 'Cetacea').
suborder_name(orca, 'Odontoceti').
family_name(orca, 'Delphinidae').
genus_name(orca, 'Orcinus').
species_name(orca, 'Orcinus orca').

% --- Classification ---

class_name(orca, 'Mammalia').

% --- Distribution ---

continent(orca, 'All oceans').

ocean(orca, 'Atlantic').
ocean(orca, 'Pacific').
ocean(orca, 'Indian').
ocean(orca, 'Southern').
ocean(orca, 'Arctic').

% --- Habitat ---

habitat_type(orca, 'Open_ocean').
habitat_type(orca, 'Coastal_waters').
habitat_type(orca, 'Polar_waters').
habitat_type(orca, 'Temperate_waters').
habitat_type(orca, 'Tropical_waters').

% --- Diet ---

diet_type(orca, carnivore).
feeding_strategy(orca, apex_predator).

diet_item(orca, fish).
diet_item(orca, seal).
diet_item(orca, sea_lion).
diet_item(orca, whale).
diet_item(orca, dolphin).
diet_item(orca, porpoise).
diet_item(orca, squid).
diet_item(orca, seabird).

diet_ecotype_variation(orca, true).

daily_food_kg(orca, 50).
daily_food_percent_body_weight(orca, 4).

% --- Physical characteristics ---

weight_kg(orca, 5000).
weight_range_kg(orca, 3000, 8000).

weight_kg_male(orca, 6000).
weight_kg_female(orca, 4000).

length_m(orca, 8.0).
length_range_m(orca, 6.0, 9.5).

length_m_male(orca, 8.5).
length_m_female(orca, 7.0).

dorsal_fin_height_m_male(orca, 1.8).
dorsal_fin_height_m_female(orca, 0.9).

% --- Life history ---

lifespan_years(orca, 50).
lifespan_years_max(orca, 90).
lifespan_years_female(orca, 80).
lifespan_years_male(orca, 50).

gestation_days(orca, 540).  % ~18 months

offspring_count_range(orca, 1, 1).
offspring_unit(orca, calf).

birth_weight_kg(orca, 180).
birth_weight_range_kg(orca, 150, 200).
birth_length_m(orca, 2.4).

weaning_age_months(orca, 24).

sexual_maturity_years_female(orca, 15).
sexual_maturity_years_male(orca, 15).

calving_interval_years(orca, 5).

% --- Social behavior ---

social_structure(orca, matrilineal_groups).
social_structure(orca, pods).

typical_pod_size_range(orca, 5, 30).
pod_size_max(orca, 50).

activity_pattern(orca, diurnal_nocturnal).

dive_duration_min(orca, 10).
dive_duration_max_min(orca, 30).

migratory(orca, true).
migration_distance_km(orca, 5000).

% --- Communication ---

communication(orca, vocalization).
communication(orca, click).
communication(orca, whistle).
communication(orca, body_language).

communication_function(orca, vocalization, social_communication).
communication_function(orca, click, echolocation).
communication_function(orca, whistle, contact_call).

ecotype_dialects(orca, true).

% --- Conservation ---

conservation_status(orca, 'DD').
conservation_authority(orca, 'IUCN').

population_size(orca, 50000).
population_trend(orca, unknown).

threats(orca, pollution).
threats(orca, ship_strikes).
threats(orca, noise_pollution).
threats(orca, prey_depletion).
threats(orca, climate_change).

% --- Behavior toward humans ---

wild(orca).
domesticated(orca, false).

normally_avoids_humans(orca, false).
human_interaction_risk(orca, low).
dangerous_to_humans(orca, false).
friendly_to_humans(orca, false).

% Wild orcas have no confirmed fatal attacks on humans.
% Captive orcas present different risks.

% --- Locomotion ---

speed_kmh_cruise(orca, 30).
speed_kmh_max(orca, 56).

% --- Color variation ---

color_variation(orca, black).
color_variation(orca, white).

distinctive_marking(orca, white_eye_patch).
distinctive_marking(orca, white_underside).
distinctive_marking(orca, tall_dorsal_fin).
distinctive_marking(orca, saddle_patch).

% --- Unique traits ---

unique_trait(
    orca,
    'Apex predator of the ocean - no natural predators.'
).

unique_trait(
    orca,
    'Complex social structure with matrilineal pods.'
).

unique_trait(
    orca,
    'Multiple ecotypes with distinct prey preferences and vocal dialects.'
).

unique_trait(
    orca,
    'Among the most widely distributed marine mammals.'
).

unique_trait(
    orca,
    'Sophisticated cooperative hunting strategies.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_family(blue_whale, humpback_whale).
same_family(bottlenose_dolphin, orca).

same_order(blue_whale, bottlenose_dolphin).
same_order(blue_whale, orca).
same_order(bottlenose_dolphin, orca).

not_same_family(blue_whale, bottlenose_dolphin).
not_same_family(blue_whale, orca).

closely_related(bottlenose_dolphin, orca).

% ============================================================
% GENERAL TAXONOMIC RULES
% ============================================================

same_taxon_rank(X, Y, Rank) :-
    taxon(X, TaxonX),
    taxon(Y, TaxonY),
    TaxonX = TaxonY,
    taxon_rank(TaxonX, Rank).

same_order(X, Y) :-
    taxon(X, Order),
    taxon(Y, Order),
    taxon_rank(Order, order).

same_suborder(X, Y) :-
    taxon(X, Suborder),
    taxon(Y, Suborder),
    taxon_rank(Suborder, suborder).

same_family(X, Y) :-
    taxon(X, Family),
    taxon(Y, Family),
    taxon_rank(Family, family).

same_genus(X, Y) :-
    taxon(X, Genus),
    taxon(Y, Genus),
    taxon_rank(Genus, genus).

order_of(X, Order) :-
    taxon(X, Order),
    taxon_rank(Order, order).

suborder_of(X, Suborder) :-
    taxon(X, Suborder),
    taxon_rank(Suborder, suborder).

family_of(X, Family) :-
    taxon(X, Family),
    taxon_rank(Family, family).

genus_of(X, Genus) :-
    taxon(X, Genus),
    taxon_rank(Genus, genus).

% ============================================================
% FACTUAL VALIDATION HELPERS
% ============================================================

is_order(X) :-
    taxon_rank(X, order).

is_suborder(X) :-
    taxon_rank(X, suborder).

is_family(X) :-
    taxon_rank(X, family).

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

% No cetaceans are considered dangerous to humans in the wild.

% ============================================================
% END OF FILE
% ============================================================
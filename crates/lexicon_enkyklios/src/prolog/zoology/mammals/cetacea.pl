% mammals/cetacea.pl
% Family: Cetacea - Whales & Dolphins

mammal(blue_whale).
mammal(bottlenose_dolphin).
mammal(orca).
mammal(humpback_whale).

% ============================================
% BLUE WHALE
% ============================================

family(blue_whale, 'Cetacea').
common_name(blue_whale, 'Blue Whale').
scientific_name(blue_whale, 'Balaenoptera musculus').
continent(blue_whale, 'All oceans').
ocean(blue_whale, 'Atlantic').
ocean(blue_whale, 'Pacific').
ocean(blue_whale, 'Indian').

habitat_type(blue_whale, 'Open ocean').
habitat_type(blue_whale, 'Pelagic waters').
dive_depth_m(blue_whale, 500).

diet_type(blue_whale, 'Filter feeder').
diet_type(blue_whale, 'Carnivore').
diet_details(blue_whale, 'Krill (up to 40 million daily)').
diet_details(blue_whale, 'Copepods').
diet_details(blue_whale, 'Small fish').
daily_food_kg(blue_whale, 4000).
baleen_count(blue_whale, 400).

weight_kg(blue_whale, 200000).
weight_kg_max(blue_whale, 300000).
weight_kg_tongue(blue_whale, 2700).
weight_kg_heart(blue_whale, 600).
length_m(blue_whale, 30).
length_m_max(blue_whale, 33.5).

lifespan_years(blue_whale, 80).
lifespan_years_max(blue_whale, 110).
gestation_days(blue_whale, 365).
offspring_count(blue_whale, '1 calf').
birth_weight_kg(blue_whale, 2500).
birth_length_m(blue_whale, 7.0).
weaning_age_months(blue_whale, 8).

social_structure(blue_whale, 'Solitary or small groups').
group_size(blue_whale, '1-5 individuals').
migration_distance_km(blue_whale, 10000).
dive_duration_min(blue_whale, 30).

conservation_status(blue_whale, 'EN').
population_size(blue_whale, '10,000-25,000').
threats(blue_whale, 'Historical whaling').
threats(blue_whale, 'Climate change').
threats(blue_whale, 'Ship strikes').
threats(blue_whale, 'Ocean noise pollution').

unique_trait(blue_whale, 'Largest animal ever to exist').
unique_trait(blue_whale, 'Loudest animal - 188 dB').
unique_trait(blue_whale, 'Heart size of a small car').
unique_trait(blue_whale, 'Tongue weighs as much as an elephant').
unique_trait(blue_whale, 'Migrates 10,000 km annually').

swim_speed_cruise_kmh(blue_whale, 20).
swim_speed_max_kmh(blue_whale, 50).
communication_range_km(blue_whale, 1600).

color_variation(blue_whale, 'Blue-gray dorsally').
color_variation(blue_whale, 'Light gray ventrally').
distinctive_markings(blue_whale, 'Mottled appearance').
distinctive_markings(blue_whale, 'Small dorsal fin').

% ============================================
% BOTTLENOSE DOLPHIN
% ============================================

family(bottlenose_dolphin, 'Cetacea').
common_name(bottlenose_dolphin, 'Bottlenose Dolphin').
scientific_name(bottlenose_dolphin, 'Tursiops truncatus').
continent(bottlenose_dolphin, 'All tropical oceans').

habitat_type(bottlenose_dolphin, 'Coastal waters').
habitat_type(bottlenose_dolphin, 'Estuaries').
habitat_type(bottlenose_dolphin, 'Open ocean').
preferred_depth_m(bottlenose_dolphin, '5-30').

diet_type(bottlenose_dolphin, 'Carnivore').
diet_details(bottlenose_dolphin, 'Fish, squid, crustaceans').
daily_food_kg(bottlenose_dolphin, 15).

weight_kg(bottlenose_dolphin, 250).
length_m(bottlenose_dolphin, 3.5).
brain_weight_kg(bottlenose_dolphin, 1.6).

lifespan_years(bottlenose_dolphin, 40).
gestation_days(bottlenose_dolphin, 365).
offspring_count(bottlenose_dolphin, '1 calf').
birth_weight_kg(bottlenose_dolphin, 15).

social_structure(bottlenose_dolphin, 'Complex social groups').
group_size(bottlenose_dolphin, '10-30 individuals').
sleep_hours(bottlenose_dolphin, 8). % Unihemispheric
dive_depth_m(bottlenose_dolphin, 300).
breath_hold_min(bottlenose_dolphin, 15).

conservation_status(bottlenose_dolphin, 'LC').
threats(bottlenose_dolphin, 'Bycatch in fishing nets').
threats(bottlenose_dolphin, 'Pollution').
threats(bottlenose_dolphin, 'Ship strikes').

unique_trait(bottlenose_dolphin, 'Highly intelligent').
unique_trait(bottlenose_dolphin, 'Echolocation system').
unique_trait(bottlenose_dolphin, 'Self-awareness').
unique_trait(bottlenose_dolphin, 'Signature whistles').
unique_trait(bottlenose_dolphin, 'Tool use').

swim_speed_max_kmh(bottlenose_dolphin, 55).
jump_height_m(bottlenose_dolphin, 5).
communication(bottlenose_dolphin, 'Signature whistles').
communication(bottlenose_dolphin, 'Clicks').
communication(bottlenose_dolphin, 'Body language').

color_variation(bottlenose_dolphin, 'Dark gray dorsally').
color_variation(bottlenose_dolphin, 'White or pink belly').
distinctive_markings(bottlenose_dolphin, 'Curved dorsal fin').
distinctive_markings(bottlenose_dolphin, 'Bottlenose-shaped snout').
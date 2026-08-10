% fish/salmonidae.pl
% Family: Salmonidae - Salmon

fish(salmon).

% ============================================
% SALMON
% ============================================

family(salmon, 'Salmonidae').
common_name(salmon, 'Atlantic Salmon').
scientific_name(salmon, 'Salmo salar').
continent(salmon, 'North America').
continent(salmon, 'Europe').

habitat_type(salmon, 'Ocean').
habitat_type(salmon, 'Rivers').
habitat_type(salmon, 'Estuaries').

diet_type(salmon, 'Carnivore').
diet_details(salmon, 'Fish, squid, crustaceans in ocean').
diet_details(salmon, 'Insects and smaller fish in rivers').

weight_kg(salmon, 5).
weight_kg_max(salmon, 30).
length_m(salmon, 0.8).
length_m_max(salmon, 1.5).

lifespan_years(salmon, 10).
clutch_size(salmon, '10,000-20,000 eggs').
incubation_days(salmon, 90).

social_structure(salmon, 'Schools').
migration_distance_km(salmon, 3000).

conservation_status(salmon, 'VU').
threats(salmon, 'Overfishing').
threats(salmon, 'Habitat loss').
threats(salmon, 'Dams').

unique_trait(salmon, 'Anadromous - migrate from ocean to rivers').
unique_trait(salmon, 'Returns to birthplace to spawn').
unique_trait(salmon, 'Changes color during spawning').

swim_speed_kmh(salmon, 30).
jump_height_m(salmon, 3).  % Can jump waterfalls

color_variation(salmon, 'Silver (ocean phase)').
color_variation(salmon, 'Red/brown (spawning phase)').
distinctive_markings(salmon, 'Spots on back').
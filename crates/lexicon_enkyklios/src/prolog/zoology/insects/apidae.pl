% insects/apidae.pl
% Family: Apidae - Bees

insect(honey_bee).
insect(bumble_bee).

% ============================================
% HONEY BEE
% ============================================

family(honey_bee, 'Apidae').
common_name(honey_bee, 'Honey Bee').
scientific_name(honey_bee, 'Apis mellifera').
continent(honey_bee, 'Worldwide').

habitat_type(honey_bee, 'Woodlands').
habitat_type(honey_bee, 'Gardens').
habitat_type(honey_bee, 'Urban areas').
nest_type(honey_bee, 'Hives').

diet_type(honey_bee, 'Herbivore').
diet_details(honey_bee, 'Nectar and pollen from flowers').
diet_details(honey_bee, 'Honey (stored)').

length_mm(honey_bee, 15).
weight_kg(honey_bee, 0.0001).

lifespan_days_worker(honey_bee, 45).
lifespan_years_queen(honey_bee, 5).
colony_size(honey_bee, '20,000-60,000').
egg_laying_rate_queen(honey_bee, '1,500 eggs/day').

social_structure(honey_bee, 'Highly eusocial').
social_castes(honey_bee, 'Queen, workers, drones').
communication(honey_bee, 'Waggle dance').
communication(honey_bee, 'Pheromones').

conservation_status(honey_bee, 'VU').
threats(honey_bee, 'Colony collapse disorder').
threats(honey_bee, 'Pesticides').
threats(honey_bee, 'Habitat loss').
threats(honey_bee, 'Varroa mites').

unique_trait(honey_bee, 'Pollinate 80% of flowering plants').
unique_trait(honey_bee, 'Waggle dance communicates food location').
unique_trait(honey_bee, 'Produce honey for winter storage').
unique_trait(honey_bee, 'Can fly 15 km/h').

speed_kmh(honey_bee, 15).
flight_range_km(honey_bee, 5).
color_variation(honey_bee, 'Orange-brown with black bands').
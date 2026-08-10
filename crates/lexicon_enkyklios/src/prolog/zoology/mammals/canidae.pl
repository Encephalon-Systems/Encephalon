% mammals/canidae.pl
% Family: Canidae - Dogs, Wolves, Foxes

% ============================================
% GRAY WOLF
% ============================================

mammal(gray_wolf).
family_name(gray_wolf, 'Canidae').
order_name(gray_wolf, 'Carnivora').
class_name(gray_wolf, 'Mammalia').
common_name(gray_wolf, 'Gray Wolf').
scientific_name(gray_wolf, 'Canis lupus').
continent(gray_wolf, 'North America').
continent(gray_wolf, 'Europe').
continent(gray_wolf, 'Asia').

habitat_type(gray_wolf, 'Forest').
habitat_type(gray_wolf, 'Grassland').
habitat_type(gray_wolf, 'Tundra').
habitat_type(gray_wolf, 'Mountains').

diet_type(gray_wolf, 'Carnivore').
diet_details(gray_wolf, 'Deer, moose, elk, bison, beavers, rabbits').
diet_details(gray_wolf, 'Also eats rodents, birds, and carrion').
daily_food_kg(gray_wolf, 5).
hunting_style(gray_wolf, 'Cooperative pack hunting').
hunting_success_rate(gray_wolf, 20).

weight_kg_male(gray_wolf, 45).
weight_kg_female(gray_wolf, 35).
weight_kg(gray_wolf, 40).
height_m(gray_wolf, 0.8).
length_m(gray_wolf, 1.6).
tail_length_m(gray_wolf, 0.5).

lifespan_years(gray_wolf, 10).
gestation_days(gray_wolf, 63).
offspring_count(gray_wolf, '4-6 pups').
birth_weight_kg(gray_wolf, 0.5).
weaning_age_months(gray_wolf, 2).

social_structure(gray_wolf, 'Pack-based (5-12 individuals)').
pack_hierarchy(gray_wolf, 'Alpha pair leads the pack').
territory_size_sqkm(gray_wolf, '100-1000').
sleep_hours(gray_wolf, 8).
howl_range_km(gray_wolf, 10).

conservation_status(gray_wolf, 'LC'). % Least Concern
threats(gray_wolf, 'Habitat loss').
threats(gray_wolf, 'Hunting and trapping').
threats(gray_wolf, 'Human-wildlife conflict').

unique_trait(gray_wolf, 'Complex social structure with pack hierarchy').
unique_trait(gray_wolf, 'Howl can be heard up to 10 km away').
unique_trait(gray_wolf, 'Highly intelligent and cooperative hunters').
unique_trait(gray_wolf, 'Strong pack bonds and social behavior').

speed_kmh(gray_wolf, 60).
endurance_km(gray_wolf, '20 km at a trot').
jump_distance_m(gray_wolf, 5).

communication(gray_wolf, 'Howling - long-distance communication').
communication(gray_wolf, 'Barking - warning').
communication(gray_wolf, 'Growling - aggression').
communication(gray_wolf, 'Body language and facial expressions').

color_variation(gray_wolf, 'Gray').
color_variation(gray_wolf, 'White (Arctic)').
color_variation(gray_wolf, 'Black').
color_variation(gray_wolf, 'Brown').

% ============================================
% RED FOX
% ============================================

mammal(red_fox).
family_name(red_fox, 'Canidae').
order_name(red_fox, 'Carnivora').
class_name(red_fox, 'Mammalia').
common_name(red_fox, 'Red Fox').
scientific_name(red_fox, 'Vulpes vulpes').
continent(red_fox, 'North America').
continent(red_fox, 'Europe').
continent(red_fox, 'Asia').
continent(red_fox, 'Australia').

habitat_type(red_fox, 'Forest').
habitat_type(red_fox, 'Grassland').
habitat_type(red_fox, 'Urban areas').
habitat_type(red_fox, 'Desert').

diet_type(red_fox, 'Omnivore').
diet_details(red_fox, 'Small mammals, birds, insects, fruit, berries').
daily_food_kg(red_fox, 1).
hunting_style(red_fox, 'Solitary hunter - uses pouncing technique').
hunting_technique(red_fox, 'Leaps high to pounce on prey under snow').

weight_kg_male(red_fox, 7).
weight_kg_female(red_fox, 5).
weight_kg(red_fox, 6).
height_m(red_fox, 0.4).
length_m(red_fox, 0.9).
tail_length_m(red_fox, 0.4).

lifespan_years(red_fox, 5).
gestation_days(red_fox, 52).
offspring_count(red_fox, '4-5 kits').
birth_weight_kg(red_fox, 0.1).
weaning_age_months(red_fox, 1.5).

social_structure(red_fox, 'Solitary or family groups').
territory_size_sqkm(red_fox, '2-8').

conservation_status(red_fox, 'LC'). % Least Concern
threats(red_fox, 'Hunting').
threats(red_fox, 'Road traffic').

unique_trait(red_fox, 'Adapted to urban environments').
unique_trait(red_fox, 'Uses magnetic fields to hunt (aligns with Earth\'s field)').
unique_trait(red_fox, 'Bushy tail used for balance and warmth').
unique_trait(red_fox, 'Can hear a watch ticking from 40 meters away').

speed_kmh(red_fox, 50).
jump_distance_m(red_fox, 3).

color_variation(red_fox, 'Reddish-orange').
color_variation(red_fox, 'White underbelly').
color_variation(red_fox, 'Black legs and ears').
distinctive_markings(red_fox, 'White-tipped bushy tail').

% ============================================
% DOMESTIC DOG (for completeness)
% ============================================

mammal(domestic_dog).
family_name(domestic_dog, 'Canidae').
order_name(domestic_dog, 'Carnivora').
class_name(domestic_dog, 'Mammalia').
common_name(domestic_dog, 'Domestic Dog').
scientific_name(domestic_dog, 'Canis familiaris').
continent(domestic_dog, 'Worldwide').

domestic(domestic_dog).
habitat_type(domestic_dog, 'Domestic').
diet_type(domestic_dog, 'Omnivore').
diet_details(domestic_dog, 'Commercial dog food, meat, vegetables').
weight_kg(domestic_dog, '20 (average)').
lifespan_years(domestic_dog, 13).
gestation_days(domestic_dog, 63).
offspring_count(domestic_dog, '5-10 pups').
social_structure(domestic_dog, 'Pack-based').
conservation_status(domestic_dog, 'LC'). % Least Concern
unique_trait(domestic_dog, 'First domesticated animal').
unique_trait(domestic_dog, 'Over 400 recognized breeds').
unique_trait(domestic_dog, 'Can understand up to 250 human words').
speed_kmh(domestic_dog, '30 (average)').
% mammals/ursidae.pl
% Family: Ursidae - Bears

mammal(brown_bear).
mammal(polar_bear).
mammal(black_bear).
mammal(panda).
mammal(sloth_bear).

% ============================================
% BROWN BEAR (GRIZZLY)
% ============================================

family(brown_bear, 'Ursidae').
common_name(brown_bear, 'Brown Bear / Grizzly Bear').
scientific_name(brown_bear, 'Ursus arctos').
continent(brown_bear, 'North America').
continent(brown_bear, 'Europe').
continent(brown_bear, 'Asia').
country(brown_bear, 'USA').
country(brown_bear, 'Canada').
country(brown_bear, 'Russia').

habitat_type(brown_bear, 'Forests').
habitat_type(brown_bear, 'Mountains').
habitat_type(brown_bear, 'Tundra').
habitat_type(brown_bear, 'Taiga').
elevation_m(brown_bear, 5000).

diet_type(brown_bear, 'Omnivore').
diet_details(brown_bear, 'Berries, nuts, roots, fish (salmon)').
diet_details(brown_bear, 'Small mammals, carrion, insects').
daily_food_kg(brown_bear, 20).
daily_food_kg_max(brown_bear, 40).  % Before hibernation

weight_kg_male(brown_bear, 350).
weight_kg_female(brown_bear, 200).
weight_kg(brown_bear, 350).
height_m(brown_bear, 1.5).  % Shoulder height
length_m(brown_bear, 2.5).

lifespan_years(brown_bear, 25).
lifespan_years_wild(brown_bear, 20).
gestation_days(brown_bear, 210).  % Includes delayed implantation
offspring_count(brown_bear, '1-3 cubs').
birth_weight_kg(brown_bear, 0.5).
weaning_age_months(brown_bear, 18).

social_structure(brown_bear, 'Solitary').
territory_size_sqkm(brown_bear, '50-500').
activity_pattern(brown_bear, 'Diurnal/Crepuscular').
hibernation_months(brown_bear, '5-7 months').
sleep_hours(brown_bear, 0).  % Hibernates

conservation_status(brown_bear, 'LC').
population_size(brown_bear, '200,000').
threats(brown_bear, 'Habitat loss').
threats(brown_bear, 'Poaching').
threats(brown_bear, 'Human-bear conflict').

unique_trait(brown_bear, 'Hibernates during winter').
unique_trait(brown_bear, 'Excellent sense of smell').
unique_trait(brown_bear, 'Can run up to 56 km/h').
unique_trait(brown_bear, 'Powerful hump of muscle on shoulders').
unique_trait(brown_bear, 'Can stand on hind legs').

speed_kmh(brown_bear, 56).
swim_ability(brown_bear, 'Good swimmer').
climb_ability(brown_bear, 'Cubs climb well').
communication(brown_bear, 'Growling').
communication(brown_bear, 'Roaring').
communication(brown_bear, 'Scent-marking').

color_variation(brown_bear, 'Brown').
color_variation(brown_bear, 'Blonde').
color_variation(brown_bear, 'Dark brown').
distinctive_markings(brown_bear, 'Shoulder hump').
distinctive_markings(brown_bear, 'Long claws (5-10cm)').

% ============================================
% POLAR BEAR
% ============================================

family(polar_bear, 'Ursidae').
common_name(polar_bear, 'Polar Bear').
scientific_name(polar_bear, 'Ursus maritimus').
continent(polar_bear, 'Arctic').
country(polar_bear, 'Canada').
country(polar_bear, 'Russia').
country(polar_bear, 'Greenland').
country(polar_bear, 'Norway').

habitat_type(polar_bear, 'Arctic sea ice').
habitat_type(polar_bear, 'Coastal areas').

diet_type(polar_bear, 'Carnivore').
diet_details(polar_bear, 'Seals (ringed and bearded)').
diet_details(polar_bear, 'Fish, carrion').
daily_food_kg(polar_bear, 10).
daily_food_kg_large(polar_bear, 50).  % After long fast

weight_kg_male(polar_bear, 600).
weight_kg_female(polar_bear, 300).
weight_kg(polar_bear, 600).
height_m(polar_bear, 1.6).  % Shoulder height
length_m(polar_bear, 2.8).

lifespan_years(polar_bear, 25).
gestation_days(polar_bear, 210).  % Delayed implantation
offspring_count(polar_bear, '1-2 cubs').
birth_weight_kg(polar_bear, 0.6).
weaning_age_months(polar_bear, 24).

social_structure(polar_bear, 'Solitary').
territory_size_sqkm(polar_bear, '100-5000').
activity_pattern(polar_bear, 'Diurnal').

conservation_status(polar_bear, 'VU').
population_size(polar_bear, '22,000-31,000').
threats(polar_bear, 'Climate change').
threats(polar_bear, 'Sea ice loss').
threats(polar_bear, 'Pollution').

unique_trait(polar_bear, 'Largest land carnivore').
unique_trait(polar_bear, 'White fur provides camouflage').
unique_trait(polar_bear, 'Black skin absorbs heat').
unique_trait(polar_bear, 'Excellent swimmer').
unique_trait(polar_bear, 'Can swim for days').

speed_kmh(polar_bear, 40).
swim_speed_kmh(polar_bear, 10).
swim_distance_km(polar_bear, 100).
breath_hold_min(polar_bear, 2).

color_variation(polar_bear, 'White/cream').
distinctive_markings(polar_bear, 'Black nose and skin').
distinctive_markings(polar_bear, 'Thick white fur').
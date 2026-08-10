% mammals/felidae.pl
% Family: Felidae - Cats

mammal(lion).
mammal(tiger).
mammal(leopard).
mammal(cheetah).
mammal(jaguar).
mammal(puma).
mammal(lynx).
mammal(domestic_cat).

% ============================================
% LION
% ============================================

family(lion, 'Felidae').
common_name(lion, 'Lion').
scientific_name(lion, 'Panthera leo').
continent(lion, 'Africa').
continent(lion, 'Asia').
country(lion, 'Kenya').
country(lion, 'Tanzania').
country(lion, 'South Africa').
country(lion, 'India').

habitat_type(lion, 'Savanna').
habitat_type(lion, 'Grassland').
habitat_type(lion, 'Open woodland').
elevation_m(lion, 1500).

diet_type(lion, 'Carnivore').
diet_details(lion, 'Zebras, wildebeest, antelopes, buffalo, giraffes').
daily_food_kg(lion, 5).
daily_food_kg_large(lion, 40).

weight_kg(lion, 190).
height_m(lion, 1.2).
length_m(lion, 2.5).
tail_length_m(lion, 0.9).

lifespan_years(lion, 15).
lifespan_years_wild(lion, 10).
gestation_days(lion, 110).
offspring_count(lion, '2-4 cubs').
birth_weight_kg(lion, 1.5).

social_structure(lion, 'Pride-based').
group_size(lion, '5-30 individuals').
territory_size_sqkm(lion, '100-500').
activity_pattern(lion, 'Crepuscular/Nocturnal').
sleep_hours(lion, 20).

conservation_status(lion, 'VU').
population_size(lion, '23,000-39,000').
threats(lion, 'Habitat loss').
threats(lion, 'Human-wildlife conflict').
threats(lion, 'Poaching').
threats(lion, 'Prey depletion').

unique_trait(lion, 'Only big cat that lives in social groups').
unique_trait(lion, 'Males have distinctive manes').
unique_trait(lion, 'Females do 90% of hunting').
unique_trait(lion, 'Roar can be heard 8 km away').

speed_kmh(lion, 80).
jump_distance_m(lion, 11).
swim_ability(lion, 'Can swim but avoids water').

communication(lion, 'Roaring').
communication(lion, 'Growling').
communication(lion, 'Purring').
communication(lion, 'Scent-marking').

color_variation(lion, 'Yellowish-brown').
distinctive_markings(lion, 'Black-tipped tail').
distinctive_markings(lion, 'Mane on males').

% ============================================
% TIGER
% ============================================

family(tiger, 'Felidae').
common_name(tiger, 'Tiger').
scientific_name(tiger, 'Panthera tigris').
continent(tiger, 'Asia').
country(tiger, 'India').
country(tiger, 'Bangladesh').
country(tiger, 'Siberia').
country(tiger, 'Indonesia').

habitat_type(tiger, 'Tropical rainforest').
habitat_type(tiger, 'Mangrove swamp').
habitat_type(tiger, 'Grassland').
habitat_type(tiger, 'Snow-covered taiga').
elevation_m(tiger, 4000).

diet_type(tiger, 'Carnivore').
diet_details(tiger, 'Deer, wild boar, buffalo, antelope').
diet_details(tiger, 'Also fish, birds, reptiles').
daily_food_kg(tiger, 7).
daily_food_kg_large(tiger, 40).

weight_kg(tiger, 220).
weight_kg_male(tiger, 260).
weight_kg_female(tiger, 140).
height_m(tiger, 1.1).
length_m(tiger, 3.0).
tail_length_m(tiger, 1.0).

lifespan_years(tiger, 15).
lifespan_years_wild(tiger, 10).
gestation_days(tiger, 105).
offspring_count(tiger, '2-4 cubs').
birth_weight_kg(tiger, 1.0).

social_structure(tiger, 'Solitary').
territory_size_sqkm(tiger, '60-100').
activity_pattern(tiger, 'Nocturnal').
sleep_hours(tiger, 18).

conservation_status(tiger, 'EN').
population_size(tiger, '3,900-4,500').
threats(tiger, 'Habitat loss').
threats(tiger, 'Poaching for traditional medicine').
threats(tiger, 'Human-wildlife conflict').
threats(tiger, 'Prey depletion').

unique_trait(tiger, 'Largest cat species').
unique_trait(tiger, 'Unique stripe pattern like fingerprints').
unique_trait(tiger, 'Excellent swimmer').
unique_trait(tiger, 'Retractable claws up to 10cm').

speed_kmh(tiger, 60).
swim_distance_km(tiger, 10).
jump_distance_m(tiger, 10).

communication(tiger, 'Roaring').
communication(tiger, 'Chuffing').
communication(tiger, 'Growling').
communication(tiger, 'Scent-marking').

color_variation(tiger, 'Orange with black stripes').
color_variation(tiger, 'White with black stripes').
distinctive_markings(tiger, 'Vertical black stripes').

% ============================================
% CHEETAH
% ============================================

family(cheetah, 'Felidae').
common_name(cheetah, 'Cheetah').
scientific_name(cheetah, 'Acinonyx jubatus').
continent(cheetah, 'Africa').
continent(cheetah, 'Iran').

habitat_type(cheetah, 'Savanna').
habitat_type(cheetah, 'Grassland').
habitat_type(cheetah, 'Desert').

diet_type(cheetah, 'Carnivore').
diet_details(cheetah, 'Gazelles, impalas, springbok').
daily_food_kg(cheetah, 4).

weight_kg(cheetah, 55).
height_m(cheetah, 0.9).
length_m(cheetah, 2.0).
tail_length_m(cheetah, 0.8).

lifespan_years(cheetah, 12).
lifespan_years_wild(cheetah, 8).
gestation_days(cheetah, 92).
offspring_count(cheetah, '3-5 cubs').

social_structure(cheetah, 'Solitary or small groups').
group_size(cheetah, '1-5 individuals').
activity_pattern(cheetah, 'Diurnal').

conservation_status(cheetah, 'VU').
population_size(cheetah, '7,000-10,000').
threats(cheetah, 'Habitat loss').
threats(cheetah, 'Human-wildlife conflict').
threats(cheetah, 'Low genetic diversity').

unique_trait(cheetah, 'Fastest land animal - 112 km/h').
unique_trait(cheetah, 'Accelerates 0-100 km/h in 3 seconds').
unique_trait(cheetah, 'Non-retractable claws for grip').
unique_trait(cheetah, 'Tear marks reduce glare').
unique_trait(cheetah, 'Cannot roar - purrs instead').

speed_kmh(cheetah, 112).
jump_distance_m(cheetah, 7).

% ============================================
% DOMESTIC CAT
% ============================================

family(domestic_cat, 'Felidae').
common_name(domestic_cat, 'Domestic Cat').
scientific_name(domestic_cat, 'Felis catus').
continent(domestic_cat, 'Worldwide').

habitat_type(domestic_cat, 'Urban').
habitat_type(domestic_cat, 'Rural').
habitat_type(domestic_cat, 'Suburban').

diet_type(domestic_cat, 'Carnivore').
diet_details(domestic_cat, 'Commercial cat food, small mammals, birds').

weight_kg(domestic_cat, 4.5).
length_m(domestic_cat, 0.5).

lifespan_years(domestic_cat, 15).
lifespan_years_captivity(domestic_cat, 20).
gestation_days(domestic_cat, 65).
offspring_count(domestic_cat, '2-5 kittens').

social_structure(domestic_cat, 'Solitary or social').
activity_pattern(domestic_cat, 'Crepuscular').
sleep_hours(domestic_cat, 16).

conservation_status(domestic_cat, 'LC').
threats(domestic_cat, 'Outdoor hazards').

unique_trait(domestic_cat, 'Retractable claws').
unique_trait(domestic_cat, 'Excellent night vision').
unique_trait(domestic_cat, 'Can rotate ears 180 degrees').

speed_kmh(domestic_cat, 48).
jump_distance_m(domestic_cat, 2.4).

communication(domestic_cat, 'Meowing').
communication(domestic_cat, 'Purring').
communication(domestic_cat, 'Hissing').
communication(domestic_cat, 'Body language').

color_variation(domestic_cat, 'Many colors and patterns').
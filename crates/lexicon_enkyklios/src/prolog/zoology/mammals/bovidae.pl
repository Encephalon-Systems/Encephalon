% mammals/bovidae.pl
% Family: Bovidae - Cattle, Antelopes, Sheep, Goats

mammal(cattle).
mammal(buffalo).
mammal(bison).
mammal(gazelle).
mammal(wildebeest).
mammal(antelope).

% ============================================
% AFRICAN BUFFALO
% ============================================

family(buffalo, 'Bovidae').
common_name(buffalo, 'African Buffalo').
scientific_name(buffalo, 'Syncerus caffer').
continent(buffalo, 'Africa').
country(buffalo, 'Kenya').
country(buffalo, 'Tanzania').
country(buffalo, 'South Africa').
country(buffalo, 'Botswana').

habitat_type(buffalo, 'Savanna').
habitat_type(buffalo, 'Grassland').
habitat_type(buffalo, 'Woodland').
habitat_type(buffalo, 'Swamps').

diet_type(buffalo, 'Herbivore').
diet_details(buffalo, 'Grasses, herbs, shrubs').
daily_food_kg(buffalo, 20).

weight_kg_male(buffalo, 750).
weight_kg_female(buffalo, 550).
weight_kg(buffalo, 750).
height_m(buffalo, 1.5).
length_m(buffalo, 3.0).
horn_length_m(buffalo, 1.0).

lifespan_years(buffalo, 20).
gestation_days(buffalo, 330).
offspring_count(buffalo, '1 calf').
birth_weight_kg(buffalo, 35).
weaning_age_months(buffalo, 8).

social_structure(buffalo, 'Large herds').
group_size(buffalo, '50-1000 individuals').
territory_size_sqkm(buffalo, '10-50').
activity_pattern(buffalo, 'Diurnal/Crepuscular').
sleep_hours(buffalo, 6).

conservation_status(buffalo, 'LC').
population_size(buffalo, '900,000').
threats(buffalo, 'Habitat loss').
threats(buffalo, 'Poaching').
threats(buffalo, 'Diseases').

unique_trait(buffalo, 'One of the most dangerous animals in Africa').
unique_trait(buffalo, 'Powerful herd defense behavior').
unique_trait(buffalo, 'Large horns fused into boss').
unique_trait(buffalo, 'Excellent memory and sense of smell').

speed_kmh(buffalo, 56).
communication(buffalo, 'Vocalizations').
communication(buffalo, 'Body language').

color_variation(buffalo, 'Dark brown to black').
distinctive_markings(buffalo, 'Large curved horns').
distinctive_markings(buffalo, 'Boss on forehead').

% ============================================
% BISON (AMERICAN)
% ============================================

family(bison, 'Bovidae').
common_name(bison, 'American Bison').
scientific_name(bison, 'Bison bison').
continent(bison, 'North America').
country(bison, 'USA').
country(bison, 'Canada').

habitat_type(bison, 'Grassland').
habitat_type(bison, 'Prairie').
habitat_type(bison, 'Plains').
habitat_type(bison, 'Forest').

diet_type(bison, 'Herbivore').
diet_details(bison, 'Grasses, sedges, herbs').
daily_food_kg(bison, 20).

weight_kg_male(bison, 900).
weight_kg_female(bison, 500).
weight_kg(bison, 900).
height_m(bison, 1.8).
length_m(bison, 3.5).

lifespan_years(bison, 20).
gestation_days(bison, 285).
offspring_count(bison, '1 calf').
birth_weight_kg(bison, 30).

social_structure(bison, 'Herds').
group_size(bison, '20-100 individuals').
activity_pattern(bison, 'Diurnal').

conservation_status(bison, 'NT').
population_size(bison, '31,000 wild').
threats(bison, 'Historical hunting').
threats(bison, 'Habitat loss').
threats(bison, 'Genetic introgression with cattle').

unique_trait(bison, 'Largest land mammal in North America').
unique_trait(bison, 'Huge shoulder hump of muscle').
unique_trait(bison, 'Can run at 60 km/h').
unique_trait(bison, 'Useful for prairie ecosystem').

speed_kmh(bison, 60).
color_variation(bison, 'Dark brown').
distinctive_markings(bison, 'Large shoulder hump').
distinctive_markings(bison, 'Thick dark coat').

% ============================================
% CATTLE (Domestic)
% ============================================

family(cattle, 'Bovidae').
common_name(cattle, 'Domestic Cattle').
scientific_name(cattle, 'Bos taurus').
continent(cattle, 'Worldwide').

domestic(cattle).
habitat_type(cattle, 'Domestic').
habitat_type(cattle, 'Pastures').

diet_type(cattle, 'Herbivore').
diet_details(cattle, 'Grasses, hay, grain').
daily_food_kg(cattle, 20).

weight_kg(cattle, 700).
height_m(cattle, 1.3).

lifespan_years(cattle, 20).
gestation_days(cattle, 280).
offspring_count(cattle, '1 calf').

social_structure(cattle, 'Herds').
group_size(cattle, '10-100').

conservation_status(cattle, 'LC').
unique_trait(cattle, 'Domesticated for 10,000 years').
unique_trait(cattle, 'Four-chambered stomach for digestion').
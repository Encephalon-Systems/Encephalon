% mammals/macropodidae.pl
% Family: Macropodidae - Kangaroos, Wallabies, Koalas

mammal(kangaroo).
mammal(wallaby).
mammal(koala).

% ============================================
% KANGAROO
% ============================================

family(kangaroo, 'Macropodidae').
common_name(kangaroo, 'Red Kangaroo').
scientific_name(kangaroo, 'Macropus rufus').
continent(kangaroo, 'Australia').

habitat_type(kangaroo, 'Arid grassland').
habitat_type(kangaroo, 'Desert').
habitat_type(kangaroo, 'Savanna').

diet_type(kangaroo, 'Herbivore').
diet_details(kangaroo, 'Grasses, leaves, shrubs').
daily_food_kg(kangaroo, 2).

weight_kg_male(kangaroo, 85).
weight_kg_female(kangaroo, 35).
weight_kg(kangaroo, 85).
height_m(kangaroo, 1.5).  % Standing
length_m(kangaroo, 2.0).  % Including tail
tail_length_m(kangaroo, 1.0).

lifespan_years(kangaroo, 20).
gestation_days(kangaroo, 33).
offspring_count(kangaroo, '1 joey').
birth_weight_kg(kangaroo, 0.0008).  % 0.8 grams!
joey_in_pouch_months(kangaroo, 8).
weaning_age_months(kangaroo, 12).

social_structure(kangaroo, 'Mob').
group_size(kangaroo, '10-100 individuals').
activity_pattern(kangaroo, 'Crepuscular/Nocturnal').
sleep_hours(kangaroo, 6).

conservation_status(kangaroo, 'LC').
population_size(kangaroo, 'Millions').
threats(kangaroo, 'Hunting').
threats(kangaroo, 'Drought').

unique_trait(kangaroo, 'Marsupial - carries young in pouch').
unique_trait(kangaroo, 'Can jump 9 meters in one leap').
unique_trait(kangaroo, 'Can go long periods without water').
unique_trait(kangaroo, 'Embryonic diapause - can pause pregnancy').
unique_trait(kangaroo, 'Uses tail as fifth limb').

speed_kmh(kangaroo, 70).
jump_distance_m(kangaroo, 9).
jump_height_m(kangaroo, 3).
communication(kangaroo, 'Foot thumping').
communication(kangaroo, 'Vocalizations').

color_variation(kangaroo, 'Reddish-brown (males)').
color_variation(kangaroo, 'Blue-gray (females)').
distinctive_markings(kangaroo, 'Large muscular tail').
distinctive_markings(kangaroo, 'Powerful hind legs').

% ============================================
% KOALA
% ============================================

family(koala, 'Macropodidae').
common_name(koala, 'Koala').
scientific_name(koala, 'Phascolarctos cinereus').
continent(koala, 'Australia').

habitat_type(koala, 'Eucalyptus forests').
habitat_type(koala, 'Woodlands').

diet_type(koala, 'Herbivore').
diet_details(koala, 'Eucalyptus leaves (exclusively)').
diet_details(koala, 'Eats 500-800g daily').
daily_food_kg(koala, 0.7).

weight_kg_male(koala, 12).
weight_kg_female(koala, 9).
weight_kg(koala, 12).
height_m(koala, 0.8).
length_m(koala, 0.8).

lifespan_years(koala, 15).
lifespan_years_wild(koala, 12).
gestation_days(koala, 35).
offspring_count(koala, '1 joey').
birth_weight_kg(koala, 0.0005).  % 0.5 grams
joey_in_pouch_months(koala, 6).
weaning_age_months(koala, 12).

social_structure(koala, 'Solitary').
territory_size_sqkm(koala, '1-3').
activity_pattern(koala, 'Nocturnal').
sleep_hours(koala, 20).

conservation_status(koala, 'EN').
population_size(koala, '50,000-80,000').
threats(koala, 'Bushfires').
threats(koala, 'Habitat loss').
threats(koala, 'Chlamydia disease').

unique_trait(koala, 'Marsupial').
unique_trait(koala, 'Sleeps up to 20 hours per day').
unique_trait(koala, 'Fingerprints similar to humans').
unique_trait(koala, 'Specialized digestion for eucalyptus').
unique_trait(koala, 'Backward-facing pouch').

speed_kmh(koala, 0.1).
climb_ability(koala, 'Excellent climber').
pouch_location(koala, 'Backwards-facing').

color_variation(koala, 'Gray').
color_variation(koala, 'White below').
distinctive_markings(koala, 'Large fluffy ears').
distinctive_markings(koala, 'Large nose').
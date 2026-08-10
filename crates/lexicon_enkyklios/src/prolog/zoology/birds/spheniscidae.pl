% birds/spheniscidae.pl
% Family: Spheniscidae - Penguins

bird(emperor_penguin).
bird(king_penguin).
bird(adelie_penguin).

% ============================================
% EMPEROR PENGUIN
% ============================================

family(emperor_penguin, 'Spheniscidae').
common_name(emperor_penguin, 'Emperor Penguin').
scientific_name(emperor_penguin, 'Aptenodytes forsteri').
continent(emperor_penguin, 'Antarctica').

habitat_type(emperor_penguin, 'Sea ice').
habitat_type(emperor_penguin, 'Coastal').

diet_type(emperor_penguin, 'Carnivore').
diet_details(emperor_penguin, 'Fish, krill, squid').
daily_food_kg(emperor_penguin, 5).

weight_kg_male(emperor_penguin, 40).
weight_kg_female(emperor_penguin, 35).
weight_kg(emperor_penguin, 40).
height_m(emperor_penguin, 1.2).

lifespan_years(emperor_penguin, 20).
clutch_size(emperor_penguin, '1 egg').
incubation_days(emperor_penguin, 65).  % Male incubates
fledging_days(emperor_penguin, 150).

social_structure(emperor_penguin, 'Large colonies').
group_size(emperor_penguin, 'Thousands').
activity_pattern(emperor_penguin, 'Diurnal').

conservation_status(emperor_penguin, 'NT').
population_size(emperor_penguin, '600,000').
threats(emperor_penguin, 'Climate change').
threats(emperor_penguin, 'Sea ice loss').

unique_trait(emperor_penguin, 'Largest penguin species').
unique_trait(emperor_penguin, 'Male incubates egg for 65 days').
unique_trait(emperor_penguin, 'Can dive to 500m').
unique_trait(emperor_penguin, 'Can hold breath for 20 minutes').
unique_trait(emperor_penguin, 'Huddle together for warmth').

speed_kmh_swim(emperor_penguin, 36).
speed_kmh_walk(emperor_penguin, 2).
depth_limit_m(emperor_penguin, 500).
breath_hold_min(emperor_penguin, 20).
cannot_fly(emperor_penguin).

color_variation(emperor_penguin, 'Black and white').
color_variation(emperor_penguin, 'Yellow-gold ear patches').
distinctive_markings(emperor_penguin, 'Yellow-orange patches on head').
distinctive_markings(emperor_penguin, 'Black back, white belly').
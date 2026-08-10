% reptiles/crocodylidae.pl
% Family: Crocodylidae - Crocodiles

reptile(nile_crocodile).
reptile(saltwater_crocodile).

% ============================================
% NILE CROCODILE
% ============================================

family(nile_crocodile, 'Crocodylidae').
common_name(nile_crocodile, 'Nile Crocodile').
scientific_name(nile_crocodile, 'Crocodylus niloticus').
continent(nile_crocodile, 'Africa').
country(nile_crocodile, 'Kenya').
country(nile_crocodile, 'Tanzania').
country(nile_crocodile, 'South Africa').
country(nile_crocodile, 'Egypt').

habitat_type(nile_crocodile, 'Rivers').
habitat_type(nile_crocodile, 'Lakes').
habitat_type(nile_crocodile, 'Swamps').
habitat_type(nile_crocodile, 'Estuaries').

diet_type(nile_crocodile, 'Carnivore').
diet_details(nile_crocodile, 'Fish, zebras, wildebeest').
diet_details(nile_crocodile, 'Birds, smaller crocodiles').
diet_details(nile_crocodile, 'Opportunistic hunter').

weight_kg_male(nile_crocodile, 500).
weight_kg_female(nile_crocodile, 250).
weight_kg(nile_crocodile, 500).
length_m_male(nile_crocodile, 5.0).
length_m_female(nile_crocodile, 3.5).
length_m(nile_crocodile, 5.0).
bite_force_psi(nile_crocodile, 5000).  % 5,000 psi - strongest bite

lifespan_years(nile_crocodile, 70).
clutch_size(nile_crocodile, '40-60 eggs').
incubation_days(nile_crocodile, 85).

social_structure(nile_crocodile, 'Solitary or groups').
activity_pattern(nile_crocodile, 'Nocturnal').

conservation_status(nile_crocodile, 'LC').
threats(nile_crocodile, 'Hunting for leather').
threats(nile_crocodile, 'Habitat loss').

unique_trait(nile_crocodile, 'Strongest bite force of any animal').
unique_trait(nile_crocodile, 'Can survive months without food').
unique_trait(nile_crocodile, 'Mothers carry young in mouth').
unique_trait(nile_crocodile, 'Temperature determines gender of hatchlings').

speed_kmh(nile_crocodile, 30).  % Short bursts
swim_speed_kmh(nile_crocodile, 20).
breath_hold_min(nile_crocodile, 30).

color_variation(nile_crocodile, 'Olive green').
color_variation(nile_crocodile, 'Dark brown').
distinctive_markings(nile_crocodile, 'Bony ridges on back').
distinctive_markings(nile_crocodile, 'V-shaped snout').
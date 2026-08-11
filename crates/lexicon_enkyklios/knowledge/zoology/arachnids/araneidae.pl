% arachnids/araneidae.pl
%
% Araneidae knowledge base - Orb-weaver Spiders
% Purpose:
%   Structured zoological facts for Lexicon Grammaticae.
%
% Design principles:
%   - Keep taxonomic ranks explicit.
%   - Prefer structured values over descriptive strings.
%   - Separate factual properties from prose descriptions.
%   - Use relationships instead of embedding relationships in sentences.
%   - Avoid unsupported universal claims.

% ============================================================
% MULTIFILE DECLARATIONS
% ============================================================

:- multifile(taxon_rank/2).
:- multifile(taxon_parent/2).
:- multifile(common_name/2).
:- multifile(scientific_name/2).
:- multifile(taxon/2).
:- multifile(family_name/2).
:- multifile(subfamily_name/2).
:- multifile(genus_name/2).
:- multifile(species_name/2).
:- multifile(class_name/2).
:- multifile(order_name/2).
:- multifile(continent/2).
:- multifile(country/2).
:- multifile(habitat_type/2).
:- multifile(diet_type/2).
:- multifile(diet_item/2).
:- multifile(diet_description/2).
:- multifile(length_mm/2).
:- multifile(length_range_mm/3).
:- multifile(length_mm_female/2).
:- multifile(length_mm_male/2).
:- multifile(length_cm/2).
:- multifile(length_range_cm/3).
:- multifile(leg_span_cm/2).
:- multifile(leg_span_range_cm/3).
:- multifile(weight_kg/2).
:- multifile(weight_kg_female/2).
:- multifile(weight_range_kg/3).
:- multifile(weight_range_kg_female/3).
:- multifile(lifespan_years/2).
:- multifile(lifespan_years_max/2).
:- multifile(lifespan_years_female/2).
:- multifile(lifespan_years_male/2).
:- multifile(clutch_size_range/3).
:- multifile(offspring_unit/2).
:- multifile(sexual_maturity_months/2).
:- multifile(social_structure/2).
:- multifile(territorial/1).
:- multifile(territorial_behavior/2).
:- multifile(activity_pattern/2).
:- multifile(web_type/2).
:- multifile(web_diameter_cm/2).
:- multifile(web_diameter_range_cm/3).
:- multifile(web_strength_comparison/2).
:- multifile(silk_uses/2).
:- multifile(senses/2).
:- multifile(eye_count/2).
:- multifile(vibration_sensitivity/1).
:- multifile(venomous/1).
:- multifile(venom_risk_to_humans/2).
:- multifile(venom_neurotoxic/1).
:- multifile(urticating_hairs/1).
:- multifile(burrowing/1).
:- multifile(ballooning/1).
:- multifile(conservation_status/2).
:- multifile(conservation_authority/2).
:- multifile(population_trend/2).
:- multifile(threats/2).
:- multifile(wild/1).
:- multifile(domesticated/2).
:- multifile(domestication_status/2).
:- multifile(normally_avoids_humans/2).
:- multifile(dangerous_to_humans/2).
:- multifile(dangerous_when_threatened/2).
:- multifile(human_interaction_risk/2).
:- multifile(friendly_to_humans/2).
:- multifile(speed_kmh/2).
:- multifile(can_fly/2).
:- multifile(color_variation/2).
:- multifile(distinctive_marking/2).
:- multifile(unique_trait/2).
:- multifile(arachnid/1).
:- multifile(same_family/2).
:- multifile(same_order/2).
:- multifile(same_genus/2).
:- multifile(closely_related/2).
:- multifile(not_same_family/2).
:- multifile(same_taxon_rank/3).
:- multifile(species_of/2).
:- multifile(family_of/2).
:- multifile(genus_of/2).
:- multifile(order_of/2).
:- multifile(is_family/1).
:- multifile(is_genus/1).
:- multifile(is_species/1).
:- multifile(is_order/1).
:- multifile(wild_animal/1).
:- multifile(not_domesticated/1).
:- multifile(potentially_dangerous_to_humans/1).
:- multifile(requires_medical_attention_for_bite/1).
:- multifile(requires_caution_around_arachnid/1).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(araneidae, family).
taxon_rank(araneinae, subfamily).
taxon_rank(araneus, genus).
taxon_rank(theridiidae, family).
taxon_rank(latrodectus, genus).
taxon_rank(theraphosidae, family).

taxon_rank(araneus_diadematus, species).
taxon_rank(latrodectus_mactans, species).
taxon_rank(theraphosa_blondi, species).

taxon_parent(araneinae, araneidae).
taxon_parent(araneus, araneinae).

taxon_parent(araneus_diadematus, araneus).
taxon_parent(latrodectus_mactans, latrodectus).
taxon_parent(theraphosa_blondi, theraphosa).

% ============================================================
% GARDEN SPIDER (European Garden Spider / Cross Orb-weaver)
% ============================================================

arachnid(garden_spider).

common_name(garden_spider, 'Garden Spider').
common_name(garden_spider, 'Cross Orb-weaver').
scientific_name(garden_spider, 'Araneus diadematus').

taxon(garden_spider, araneidae).
taxon(garden_spider, araneinae).
taxon(garden_spider, araneus).
taxon(garden_spider, araneus_diadematus).

family_name(garden_spider, 'Araneidae').
subfamily_name(garden_spider, 'Araneinae').
genus_name(garden_spider, 'Araneus').
species_name(garden_spider, 'Araneus diadematus').

% --- Classification ---

class_name(garden_spider, 'Arachnida').
order_name(garden_spider, 'Araneae').

% --- Distribution ---

continent(garden_spider, 'Europe').
continent(garden_spider, 'North America').

country(garden_spider, 'UK').
country(garden_spider, 'Germany').
country(garden_spider, 'France').
country(garden_spider, 'USA').
country(garden_spider, 'Canada').

% --- Habitat ---

habitat_type(garden_spider, 'Garden').
habitat_type(garden_spider, 'Woodland').
habitat_type(garden_spider, 'Field').
habitat_type(garden_spider, 'Hedge').
habitat_type(garden_spider, 'Park').

% --- Diet ---

diet_type(garden_spider, carnivore).

diet_item(garden_spider, flying_insect).
diet_item(garden_spider, aphid).
diet_item(garden_spider, bee).
diet_item(garden_spider, fly).
diet_item(garden_spider, wasp).
diet_item(garden_spider, mosquito).

diet_description(
    garden_spider,
    'Carnivore feeding primarily on flying insects caught in orb webs.'
).

% --- Physical characteristics ---

length_mm(garden_spider, 15).
length_range_mm(garden_spider, 10, 20).

weight_kg(garden_spider, 0.0005).

% --- Life history ---

lifespan_years(garden_spider, 1).
lifespan_years_max(garden_spider, 2).

clutch_size_range(garden_spider, 300, 400).
offspring_unit(garden_spider, egg).

sexual_maturity_months(garden_spider, 6).

% --- Social behavior ---

social_structure(garden_spider, solitary).

territorial(garden_spider).
territorial_behavior(garden_spider, web_defense).

activity_pattern(garden_spider, diurnal_crepuscular).

% --- Conservation ---

conservation_status(garden_spider, 'LC').
conservation_authority(garden_spider, 'IUCN').

population_trend(garden_spider, stable).

threats(garden_spider, pesticides).
threats(garden_spider, habitat_loss).

% --- Behavior toward humans ---

wild(garden_spider).
domesticated(garden_spider, false).

normally_avoids_humans(garden_spider, true).
dangerous_to_humans(garden_spider, false).
dangerous_when_threatened(garden_spider, false).

human_interaction_risk(garden_spider, low).

friendly_to_humans(garden_spider, false).

% Garden spiders are not aggressive and their bite is
% generally harmless to humans.

% --- Locomotion ---

speed_kmh(garden_spider, 0.5).
can_fly(garden_spider, false).
ballooning(garden_spider).  % Spiderlings disperse via silk threads

% --- Web ---

web_type(garden_spider, orb_web).
web_diameter_cm(garden_spider, 30).
web_diameter_range_cm(garden_spider, 20, 40).

web_strength_comparison(garden_spider, stronger_than_steel_by_weight).
silk_uses(garden_spider, prey_capture).
silk_uses(garden_spider, egg_sac).
silk_uses(garden_spider, dispersal).

% --- Senses ---

senses(garden_spider, vibration_detection).
senses(garden_spider, vision).
senses(garden_spider, touch).

eye_count(garden_spider, 8).

vibration_sensitivity(garden_spider).

% --- Venom ---

venomous(garden_spider).
venom_risk_to_humans(garden_spider, low).

% --- Color variation ---

color_variation(garden_spider, brown).
color_variation(garden_spider, orange).
color_variation(garden_spider, dark_brown).

distinctive_marking(garden_spider, white_cross_pattern).
distinctive_marking(garden_spider, cross_shaped_markings).

% --- Unique traits ---

unique_trait(
    garden_spider,
    'Spins large, characteristic orb-shaped webs.'
).

unique_trait(
    garden_spider,
    'Silk is stronger than steel by weight.'
).

unique_trait(
    garden_spider,
    'Has 8 eyes providing wide field of vision.'
).

unique_trait(
    garden_spider,
    'Can sense even minute vibrations on the web.'
).

unique_trait(
    garden_spider,
    'Distinctive white cross-shaped pattern on the back.'
).

% ============================================================
% BLACK WIDOW SPIDER
% ============================================================

arachnid(black_widow).

common_name(black_widow, 'Black Widow Spider').
scientific_name(black_widow, 'Latrodectus mactans').

taxon(black_widow, theridiidae).
taxon(black_widow, latrodectus).
taxon(black_widow, latrodectus_mactans).

family_name(black_widow, 'Theridiidae').
genus_name(black_widow, 'Latrodectus').
species_name(black_widow, 'Latrodectus mactans').

% --- Classification ---

class_name(black_widow, 'Arachnida').
order_name(black_widow, 'Araneae').

% --- Distribution ---

continent(black_widow, 'North America').

country(black_widow, 'USA').
country(black_widow, 'Mexico').
country(black_widow, 'Canada').

% --- Habitat ---

habitat_type(black_widow, 'Urban_area').
habitat_type(black_widow, 'Woodpile').
habitat_type(black_widow, 'Garage').
habitat_type(black_widow, 'Dark_sheltered_areas').

% --- Diet ---

diet_type(black_widow, carnivore).

diet_item(black_widow, insect).
diet_item(black_widow, other_arachnid).

diet_description(
    black_widow,
    'Carnivore feeding on insects and other arachnids.'
).

% --- Physical characteristics ---

length_mm_female(black_widow, 13).
length_mm_male(black_widow, 6).

weight_kg_female(black_widow, 0.001).

% --- Life history ---

lifespan_years_female(black_widow, 3).
lifespan_years_male(black_widow, 0.5).

clutch_size_range(black_widow, 200, 400).
offspring_unit(black_widow, egg).

sexual_maturity_months(black_widow, 3).

% --- Social behavior ---

social_structure(black_widow, solitary).

activity_pattern(black_widow, nocturnal).

% --- Conservation ---

conservation_status(black_widow, 'LC').

% --- Behavior toward humans ---

wild(black_widow).
domesticated(black_widow, false).

normally_avoids_humans(black_widow, true).
dangerous_to_humans(black_widow, true).
dangerous_when_threatened(black_widow, true).

human_interaction_risk(black_widow, high).

friendly_to_humans(black_widow, false).

% Black widow spiders are venomous and can deliver a medically
% significant bite when threatened or accidentally pressed against.

% --- Web ---

web_type(black_widow, tangled_web).
web_type(black_widow, cobweb).

% --- Venom ---

venomous(black_widow).
venom_risk_to_humans(black_widow, high).
venom_neurotoxic(black_widow).

% --- Color variation ---

color_variation(black_widow, black_glossy).
distinctive_marking(black_widow, red_hourglass_ventral).
distinctive_marking(black_widow, red_hourglass_female).

% --- Unique traits ---

unique_trait(
    black_widow,
    'Females are significantly larger than males.'
).

unique_trait(
    black_widow,
    'Characteristic red hourglass marking on the underside of the abdomen.'
).

unique_trait(
    black_widow,
    'Venom contains neurotoxic components that can require medical attention.'
).

% ============================================================
% GOLIATH BIRDEATER (TARANTULA)
% ============================================================

arachnid(goliath_birdeater).

common_name(goliath_birdeater, 'Goliath Birdeater').
common_name(goliath_birdeater, 'Goliath Tarantula').
scientific_name(goliath_birdeater, 'Theraphosa blondi').

taxon(goliath_birdeater, theraphosidae).
taxon(goliath_birdeater, theraphosa).
taxon(goliath_birdeater, theraphosa_blondi).

family_name(goliath_birdeater, 'Theraphosidae').
genus_name(goliath_birdeater, 'Theraphosa').
species_name(goliath_birdeater, 'Theraphosa blondi').

% --- Classification ---

class_name(goliath_birdeater, 'Arachnida').
order_name(goliath_birdeater, 'Araneae').

% --- Distribution ---

continent(goliath_birdeater, 'South America').

country(goliath_birdeater, 'Brazil').
country(goliath_birdeater, 'Venezuela').
country(goliath_birdeater, 'Guyana').

% --- Habitat ---

habitat_type(goliath_birdeater, 'Tropical_rainforest').
habitat_type(goliath_birdeater, 'Swamp').

% --- Diet ---

diet_type(goliath_birdeater, carnivore).

diet_item(goliath_birdeater, insect).
diet_item(goliath_birdeater, frog).
diet_item(goliath_birdeater, rodent).
diet_item(goliath_birdeater, bird).
diet_item(goliath_birdeater, lizard).
diet_item(goliath_birdeater, snake).

diet_description(
    goliath_birdeater,
    'Opportunistic carnivore feeding on insects, amphibians, reptiles, and small mammals.'
).

% --- Physical characteristics ---

length_cm(goliath_birdeater, 11).  % Body length
length_range_cm(goliath_birdeater, 9, 13).

leg_span_cm(goliath_birdeater, 30).
leg_span_range_cm(goliath_birdeater, 25, 35).

weight_kg(goliath_birdeater, 0.17).  % 170g
weight_range_kg(goliath_birdeater, 0.12, 0.22).

% --- Life history ---

lifespan_years_female(goliath_birdeater, 25).
lifespan_years_male(goliath_birdeater, 5).

clutch_size_range(goliath_birdeater, 50, 200).
offspring_unit(goliath_birdeater, egg).

% --- Social behavior ---

social_structure(goliath_birdeater, solitary).

activity_pattern(goliath_birdeater, nocturnal).

burrowing(goliath_birdeater).

% --- Conservation ---

conservation_status(goliath_birdeater, 'LC').

threats(goliath_birdeater, pet_trade).
threats(goliath_birdeater, habitat_loss).

% --- Behavior toward humans ---

wild(goliath_birdeater).
domesticated(goliath_birdeater, true).
domestication_status(goliath_birdeater, exotic_pet).

normally_avoids_humans(goliath_birdeater, true).
dangerous_to_humans(goliath_birdeater, true).
dangerous_when_threatened(goliath_birdeater, true).

human_interaction_risk(goliath_birdeater, moderate).

friendly_to_humans(goliath_birdeater, false).

% Goliath birdeaters have venomous bites and can flick urticating
% hairs as a defense mechanism.

% --- Venom ---

venomous(goliath_birdeater).
venom_risk_to_humans(goliath_birdeater, moderate).

urticating_hairs(goliath_birdeater).

% --- Color variation ---

color_variation(goliath_birdeater, dark_brown).
color_variation(goliath_birdeater, reddish_brown).

% --- Unique traits ---

unique_trait(
    goliath_birdeater,
    'Largest spider species by body length and leg span.'
).

unique_trait(
    goliath_birdeater,
    'Can weigh up to 170 grams.'
).

unique_trait(
    goliath_birdeater,
    'Flicks urticating hairs as a defense mechanism.'
).

unique_trait(
    goliath_birdeater,
    'Despite the name, rarely eats birds.'
).

% ============================================================
% CROSS-SPECIES RELATIONSHIPS
% ============================================================

same_order(garden_spider, black_widow).
same_order(garden_spider, goliath_birdeater).
same_order(black_widow, goliath_birdeater).

closely_related(garden_spider, black_widow).

not_same_family(garden_spider, black_widow).
not_same_family(garden_spider, goliath_birdeater).
not_same_family(black_widow, goliath_birdeater).

% ============================================================
% GENERAL TAXONOMIC RULES
% ============================================================

same_taxon_rank(X, Y, Rank) :-
    taxon(X, TaxonX),
    taxon(Y, TaxonY),
    TaxonX = TaxonY,
    taxon_rank(TaxonX, Rank).

same_family(X, Y) :-
    taxon(X, Family),
    taxon(Y, Family),
    taxon_rank(Family, family).

same_genus(X, Y) :-
    taxon(X, Genus),
    taxon(Y, Genus),
    taxon_rank(Genus, genus).

same_order(X, Y) :-
    taxon(X, Order),
    taxon(Y, Order),
    taxon_rank(Order, order).

species_of(X, Species) :-
    taxon(X, Species),
    taxon_rank(Species, species).

family_of(X, Family) :-
    taxon(X, Family),
    taxon_rank(Family, family).

genus_of(X, Genus) :-
    taxon(X, Genus),
    taxon_rank(Genus, genus).

order_of(X, Order) :-
    taxon(X, Order),
    taxon_rank(Order, order).

% ============================================================
% FACTUAL VALIDATION HELPERS
% ============================================================

is_family(X) :-
    taxon_rank(X, family).

is_genus(X) :-
    taxon_rank(X, genus).

is_species(X) :-
    taxon_rank(X, species).

is_order(X) :-
    taxon_rank(X, order).

% ============================================================
% HUMAN-SAFETY INTERPRETATION HELPERS
% ============================================================

wild_animal(X) :-
    wild(X).

not_domesticated(X) :-
    domesticated(X, false).

potentially_dangerous_to_humans(black_widow).
potentially_dangerous_to_humans(goliath_birdeater).

requires_medical_attention_for_bite(black_widow).
requires_caution_around_arachnid(black_widow).
requires_caution_around_arachnid(goliath_birdeater).

% Garden spiders are not considered dangerous to humans.

% ============================================================
% END OF FILE
% ============================================================
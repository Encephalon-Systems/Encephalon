% amphibians/salamandridae.pl
%
% Salamandridae (salamanders and newts) knowledge base
% Purpose:
%   Structured zoological facts for Lexicon Grammaticae.
%
% Design principles: see mammals/canidae.pl for the shared
% conventions (explicit taxonomic ranks, structured values over
% prose, avoid unsupported universal claims).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(salamandridae, family).
taxon_rank(salamandra, genus).
taxon_rank(notophthalmus, genus).
taxon_rank(salamandra_salamandra, species).
taxon_rank(notophthalmus_viridescens, species).

taxon_parent(salamandra, salamandridae).
taxon_parent(notophthalmus, salamandridae).
taxon_parent(salamandra_salamandra, salamandra).
taxon_parent(notophthalmus_viridescens, notophthalmus).

% ============================================================
% FIRE SALAMANDER
% ============================================================

amphibian(fire_salamander).

common_name(fire_salamander, 'Fire Salamander').
scientific_name(fire_salamander, 'Salamandra salamandra').

taxon(fire_salamander, salamandridae).
taxon(fire_salamander, salamandra).
taxon(fire_salamander, salamandra_salamandra).

family_name(fire_salamander, 'Salamandridae').
genus_name(fire_salamander, 'Salamandra').
species_name(fire_salamander, 'Salamandra salamandra').

class_name(fire_salamander, 'Amphibia').
order_name(fire_salamander, 'Urodela').

% --- Distribution ---

continent(fire_salamander, 'Europe').

% --- Habitat ---

habitat_type(fire_salamander, 'Forest').
habitat_type(fire_salamander, 'Woodland').

% --- Diet ---

diet_type(fire_salamander, carnivore).

diet_item(fire_salamander, insect).
diet_item(fire_salamander, worm).
diet_item(fire_salamander, slug).
diet_item(fire_salamander, spider).

% --- Physical characteristics ---

weight_kg(fire_salamander, 0.04).
length_range_m(fire_salamander, 0.15, 0.25).

color_variation(fire_salamander, black_with_yellow_pattern).
color_variation(fire_salamander, black_with_orange_pattern).

% --- Life history ---

lifespan_years(fire_salamander, 20).

% NOTE: Captive individuals have been documented living
% considerably longer under stable, predator-free conditions; wild
% lifespan data is comparatively sparse.

offspring_unit(fire_salamander, larvae).

% NOTE: Reproductive mode varies by population -- most give birth
% to aquatic larvae directly (larviparous), some populations are
% fully viviparous (fully metamorphosed juveniles). This is
% genuine population-level variation, not a simplification.

% --- Behavior ---

activity_pattern(fire_salamander, nocturnal).
social_structure(fire_salamander, solitary).

% --- Toxicity ---

skin_toxin(fire_salamander, samandarin).
venomous(fire_salamander, false).
dangerous_to_humans(fire_salamander, false).

% NOTE: Fire salamanders are not venomous in the injection sense --
% they secrete the toxin samandarin from skin (parotoid) glands as
% a passive defense against predators. This is deliberately kept
% distinct from "venomous," which requires an injection mechanism
% (fangs, stinger, etc.). Handling can cause mild skin/eye
% irritation; not medically dangerous to humans under normal
% contact.

% --- Behavior toward humans ---

wild(fire_salamander).
domesticated(fire_salamander, false).

% --- Conservation ---

conservation_status(fire_salamander, 'LC').
conservation_authority(fire_salamander, 'IUCN').

threats(fire_salamander, habitat_loss).
threats(fire_salamander, disease).

% NOTE: The chytrid fungus Batrachochytrium salamandrivorans (Bsal)
% has caused severe population declines in European fire
% salamanders where introduced; this is a specific, documented
% threat, not a generic amphibian-decline placeholder.

% --- Notable facts ---

unique_trait(
    fire_salamander,
    'Bold black-and-yellow warning coloration signals its skin toxin (samandarin) to potential predators.'
).

% ============================================================
% EASTERN NEWT
% ============================================================

amphibian(eastern_newt).

common_name(eastern_newt, 'Eastern Newt').
scientific_name(eastern_newt, 'Notophthalmus viridescens').

taxon(eastern_newt, salamandridae).
taxon(eastern_newt, notophthalmus).
taxon(eastern_newt, notophthalmus_viridescens).

family_name(eastern_newt, 'Salamandridae').
genus_name(eastern_newt, 'Notophthalmus').
species_name(eastern_newt, 'Notophthalmus viridescens').

class_name(eastern_newt, 'Amphibia').
order_name(eastern_newt, 'Urodela').

% --- Distribution ---

continent(eastern_newt, 'North America').

% --- Habitat ---

habitat_type(eastern_newt, 'Pond').
habitat_type(eastern_newt, 'Forest').
habitat_type(eastern_newt, 'Wetland').

% --- Diet ---

diet_type(eastern_newt, carnivore).

diet_item(eastern_newt, insect).
diet_item(eastern_newt, small_invertebrate).
diet_item(eastern_newt, amphibian_egg).

% --- Physical characteristics ---

weight_kg(eastern_newt, 0.003).
length_range_m(eastern_newt, 0.07, 0.14).

color_variation(eastern_newt, olive_green).
color_variation(eastern_newt, orange_red).

% NOTE: Color varies by life stage -- olive green describes the
% aquatic adult, orange-red describes the terrestrial juvenile
% ("eft") stage. See unique_trait below.

% --- Life history ---

lifespan_years(eastern_newt, 12).

% --- Behavior ---

activity_pattern(eastern_newt, crepuscular).
social_structure(eastern_newt, solitary).

% --- Toxicity ---

skin_toxin(eastern_newt, tetrodotoxin).
venomous(eastern_newt, false).
dangerous_to_humans(eastern_newt, false).

% --- Behavior toward humans ---

wild(eastern_newt).
domesticated(eastern_newt, false).

% --- Conservation ---

conservation_status(eastern_newt, 'LC').
conservation_authority(eastern_newt, 'IUCN').

threats(eastern_newt, habitat_loss).
threats(eastern_newt, pollution).

% --- Notable facts ---

unique_trait(
    eastern_newt,
    'Undergoes a distinctive three-stage life cycle: aquatic larva, terrestrial juvenile ("eft", bright orange-red), then aquatic adult (olive green).'
).

% ============================================================
% END OF FILE
% ============================================================
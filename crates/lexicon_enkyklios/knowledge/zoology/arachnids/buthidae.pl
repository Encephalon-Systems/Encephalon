% arachnids/buthidae.pl
%
% Buthidae (a scorpion family) knowledge base
% Purpose:
%   Structured zoological facts for Lexicon Grammaticae.
%
% NOTE:
%   Buthidae is the scorpion family containing most of the world's
%   medically significant species, and is the family covered here.
%   The Emperor Scorpion (a common, popular, but comparatively
%   mild-venomed species) belongs to a different family
%   (Scorpionidae) and is intentionally NOT included in this file
%   -- it would need its own family file rather than being folded
%   in here alongside taxonomically distinct Buthidae species.
%
% Design principles: see mammals/canidae.pl for the shared
% conventions (explicit taxonomic ranks, structured values over
% prose, avoid unsupported universal claims).

% ============================================================
% TAXONOMIC HIERARCHY
% ============================================================

taxon_rank(buthidae, family).
taxon_rank(leiurus, genus).
taxon_rank(androctonus, genus).
taxon_rank(leiurus_quinquestriatus, species).
taxon_rank(androctonus_australis, species).

taxon_parent(leiurus, buthidae).
taxon_parent(androctonus, buthidae).
taxon_parent(leiurus_quinquestriatus, leiurus).
taxon_parent(androctonus_australis, androctonus).

% ============================================================
% DEATHSTALKER SCORPION
% ============================================================

arachnid(deathstalker_scorpion).

common_name(deathstalker_scorpion, 'Deathstalker Scorpion').
scientific_name(deathstalker_scorpion, 'Leiurus quinquestriatus').

taxon(deathstalker_scorpion, buthidae).
taxon(deathstalker_scorpion, leiurus).
taxon(deathstalker_scorpion, leiurus_quinquestriatus).

family_name(deathstalker_scorpion, 'Buthidae').
genus_name(deathstalker_scorpion, 'Leiurus').
species_name(deathstalker_scorpion, 'Leiurus quinquestriatus').

class_name(deathstalker_scorpion, 'Arachnida').
order_name(deathstalker_scorpion, 'Scorpiones').

% --- Distribution ---

continent(deathstalker_scorpion, 'Africa').
continent(deathstalker_scorpion, 'Asia').

% --- Habitat ---

habitat_type(deathstalker_scorpion, 'Desert').
habitat_type(deathstalker_scorpion, 'Arid scrubland').

% --- Diet ---

diet_type(deathstalker_scorpion, carnivore).

diet_item(deathstalker_scorpion, insect).
diet_item(deathstalker_scorpion, other_arthropod).

% --- Physical characteristics ---

weight_kg(deathstalker_scorpion, 0.0025).
length_range_m(deathstalker_scorpion, 0.05, 0.09).

color_variation(deathstalker_scorpion, pale_yellow).
color_variation(deathstalker_scorpion, yellowish_brown).

% --- Life history ---

lifespan_years(deathstalker_scorpion, 5).

% --- Behavior ---

activity_pattern(deathstalker_scorpion, nocturnal).
social_structure(deathstalker_scorpion, solitary).

% --- Toxicity ---

venomous(deathstalker_scorpion, true).
venom_risk_to_humans(deathstalker_scorpion, high).
dangerous_to_humans(deathstalker_scorpion, true).

% NOTE: Widely considered one of the most medically significant
% scorpion species. Stings are extremely painful and can be
% dangerous or fatal to children, the elderly, or immunocompromised
% individuals; rarely fatal to otherwise healthy adults. Actual
% risk depends heavily on envenomation amount, victim age/health,
% and access to antivenom -- not a uniform "always deadly" claim.

% --- Behavior toward humans ---

wild(deathstalker_scorpion).
domesticated(deathstalker_scorpion, false).

% --- Conservation ---

% NOTE: Not formally assessed on the IUCN Red List. Invertebrates,
% and arachnids especially, are broadly under-assessed compared to
% vertebrates -- this is an absence of data, not evidence of a
% "safe" or stable population status.

% --- Notable facts ---

unique_trait(
    deathstalker_scorpion,
    'Venom contains a potent neurotoxin mixture studied for medical applications, including an experimental cancer-imaging compound (chlorotoxin).'
).

% ============================================================
% FAT-TAILED SCORPION
% ============================================================

arachnid(fat_tailed_scorpion).

common_name(fat_tailed_scorpion, 'Fat-Tailed Scorpion').
scientific_name(fat_tailed_scorpion, 'Androctonus australis').

taxon(fat_tailed_scorpion, buthidae).
taxon(fat_tailed_scorpion, androctonus).
taxon(fat_tailed_scorpion, androctonus_australis).

family_name(fat_tailed_scorpion, 'Buthidae').
genus_name(fat_tailed_scorpion, 'Androctonus').
species_name(fat_tailed_scorpion, 'Androctonus australis').

class_name(fat_tailed_scorpion, 'Arachnida').
order_name(fat_tailed_scorpion, 'Scorpiones').

% --- Distribution ---

continent(fat_tailed_scorpion, 'Africa').
continent(fat_tailed_scorpion, 'Asia').

% --- Habitat ---

habitat_type(fat_tailed_scorpion, 'Desert').

% --- Diet ---

diet_type(fat_tailed_scorpion, carnivore).

diet_item(fat_tailed_scorpion, insect).

% --- Physical characteristics ---

weight_kg(fat_tailed_scorpion, 0.004).
length_range_m(fat_tailed_scorpion, 0.08, 0.10).

color_variation(fat_tailed_scorpion, dark_brown).
color_variation(fat_tailed_scorpion, blackish).

% --- Life history ---

lifespan_years(fat_tailed_scorpion, 6).

% --- Behavior ---

activity_pattern(fat_tailed_scorpion, nocturnal).
social_structure(fat_tailed_scorpion, solitary).

% --- Toxicity ---

venomous(fat_tailed_scorpion, true).
venom_risk_to_humans(fat_tailed_scorpion, high).
dangerous_to_humans(fat_tailed_scorpion, true).

% NOTE: Responsible for a significant share of scorpion-sting
% fatalities in parts of North Africa. This reflects a combination
% of venom potency and, in some regions, limited access to
% antivenom -- not venom potency in isolation.

% --- Behavior toward humans ---

wild(fat_tailed_scorpion).
domesticated(fat_tailed_scorpion, false).

% --- Conservation ---

% NOTE: Not formally assessed on the IUCN Red List (see note under
% deathstalker_scorpion above; the same data-absence caveat applies).

% --- Notable facts ---

unique_trait(
    fat_tailed_scorpion,
    'Named for its thick, muscular tail segment (metasoma), which houses the venom gland and stinger.'
).

% ============================================================
% END OF FILE
% ============================================================
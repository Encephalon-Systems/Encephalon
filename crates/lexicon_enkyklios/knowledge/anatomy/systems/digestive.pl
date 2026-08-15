% systems/digestive.pl
%
% The gut and its accessory glands.
%
% NOT AN AUTHORITATIVE SOURCE. Approximate adult reference values, rounded
% from published ranges. Not clinical data.

:- multifile(common_name/2).
:- multifile(latin_name/2).
:- multifile(alternative_name/2).
:- multifile(organ/1).
:- multifile(gland/1).
:- multifile(vital_organ/1).
:- multifile(hollow_organ/1).
:- multifile(paired_structure/1).
:- multifile(length_range_cm/3).
:- multifile(part_of/2).
:- multifile(subpart_of/2).
:- multifile(body_region/2).
:- multifile(body_cavity/2).
:- multifile(tissue_type/2).
:- multifile(cell_type/2).
:- multifile(primary_function/2).
:- multifile(secretes/2).
:- multifile(mass_g/2).
:- multifile(mass_range_g/3).
:- multifile(length_cm/2).
:- multifile(lobe_count/2).
:- multifile(blood_supply/2).
:- multifile(innervation/2).
:- multifile(adjacent_to/2).

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(organ/1).
:- discontiguous(gland/1).
:- discontiguous(part_of/2).
:- discontiguous(body_region/2).
:- discontiguous(tissue_type/2).
:- discontiguous(primary_function/2).
:- discontiguous(secretes/2).
:- discontiguous(mass_g/2).
:- discontiguous(length_cm/2).

% ============================================================
% STOMACH
% ============================================================

organ(stomach).
hollow_organ(stomach).

common_name(stomach, 'Stomach').
latin_name(stomach, 'Gaster').

part_of(stomach, digestive_system).
body_region(stomach, abdomen).
body_cavity(stomach, abdominal_cavity).

tissue_type(stomach, smooth_muscle).

primary_function(stomach, food_digestion).
secretes(stomach, hydrochloric_acid).
secretes(stomach, pepsin).

length_cm(stomach, 25).

innervation(stomach, vagus_nerve).

% ============================================================
% LIVER
% ============================================================

organ(liver).
vital_organ(liver).

common_name(liver, 'Liver').
latin_name(liver, 'Hepar').

part_of(liver, digestive_system).
body_region(liver, abdomen).
body_cavity(liver, abdominal_cavity).
adjacent_to(liver, stomach).

tissue_type(liver, glandular_tissue).
cell_type(liver, hepatocyte).

primary_function(liver, metabolic_regulation).
secretes(liver, bile).

mass_g(liver, 1500).
mass_range_g(liver, 1200, 1800).
lobe_count(liver, 4).

blood_supply(liver, hepatic_artery).

% ============================================================
% SMALL INTESTINE
% ============================================================

organ(small_intestine).
hollow_organ(small_intestine).

common_name(small_intestine, 'Small intestine').
latin_name(small_intestine, 'Intestinum tenue').

part_of(small_intestine, digestive_system).
body_region(small_intestine, abdomen).
body_cavity(small_intestine, abdominal_cavity).

tissue_type(small_intestine, smooth_muscle).

primary_function(small_intestine, nutrient_absorption).

length_cm(small_intestine, 600).
length_range_cm(small_intestine, 450, 750).

subpart_of(duodenum, small_intestine).
subpart_of(jejunum, small_intestine).
subpart_of(ileum, small_intestine).

common_name(duodenum, 'Duodenum').
common_name(jejunum, 'Jejunum').
common_name(ileum, 'Ileum').

length_cm(duodenum, 25).

% ============================================================
% LARGE INTESTINE
% ============================================================

organ(large_intestine).
hollow_organ(large_intestine).

common_name(large_intestine, 'Large intestine').
alternative_name(large_intestine, 'Colon').

part_of(large_intestine, digestive_system).
body_region(large_intestine, abdomen).
body_cavity(large_intestine, abdominal_cavity).

tissue_type(large_intestine, smooth_muscle).

primary_function(large_intestine, water_absorption).

length_cm(large_intestine, 150).

% ============================================================
% PANCREAS
% ============================================================

organ(pancreas).
gland(pancreas).

common_name(pancreas, 'Pancreas').
latin_name(pancreas, 'Pancreas').

part_of(pancreas, digestive_system).
body_region(pancreas, abdomen).
body_cavity(pancreas, abdominal_cavity).

tissue_type(pancreas, glandular_tissue).

primary_function(pancreas, enzyme_secretion).
secretes(pancreas, insulin).
secretes(pancreas, glucagon).
secretes(pancreas, digestive_enzyme).

mass_g(pancreas, 80).
length_cm(pancreas, 15).

% ============================================================
% GALLBLADDER
% ============================================================

organ(gallbladder).
hollow_organ(gallbladder).

common_name(gallbladder, 'Gallbladder').
latin_name(gallbladder, 'Vesica biliaris').

part_of(gallbladder, digestive_system).
body_region(gallbladder, abdomen).
adjacent_to(gallbladder, liver).

primary_function(gallbladder, bile_storage).

length_cm(gallbladder, 8).

% ============================================================
% ESOPHAGUS
% ============================================================

organ(esophagus).
hollow_organ(esophagus).

common_name(esophagus, 'Gullet').
latin_name(esophagus, 'Oesophagus').

part_of(esophagus, digestive_system).
body_region(esophagus, thorax).

tissue_type(esophagus, smooth_muscle).

primary_function(esophagus, food_transport).

length_cm(esophagus, 25).

% ============================================================
% KIDNEY
% ============================================================
%
% Filed here rather than under a urinary system of its own -- the pack does
% not model excretion, and inventing a one-organ system to hold it would be
% worse than putting it beside the other abdominal organs. If a urinary
% system is added later, this is the fact to move.

organ(kidney).
vital_organ(kidney).
paired_structure(kidney).

common_name(kidney, 'Kidney').
latin_name(kidney, 'Ren').

part_of(kidney, digestive_system).
body_region(kidney, abdomen).

tissue_type(kidney, glandular_tissue).
cell_type(kidney, nephron).

primary_function(kidney, blood_filtration).

mass_g(kidney, 150).
length_cm(kidney, 11).

blood_supply(kidney, renal_artery).

% ============================================================
% END OF FILE
% ============================================================

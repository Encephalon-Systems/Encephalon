% systems/cardiovascular.pl
%
% The heart and the great vessels.
%
% NOT AN AUTHORITATIVE SOURCE. Approximate adult reference values, rounded
% from published ranges. Not clinical data.

:- multifile(common_name/2).
:- multifile(latin_name/2).
:- multifile(alternative_name/2).
:- multifile(organ/1).
:- multifile(vessel/1).
:- multifile(vital_organ/1).
:- multifile(hollow_organ/1).
:- multifile(paired_structure/1).
:- multifile(part_of/2).
:- multifile(subpart_of/2).
:- multifile(body_region/2).
:- multifile(body_cavity/2).
:- multifile(tissue_type/2).
:- multifile(cell_type/2).
:- multifile(primary_function/2).
:- multifile(mass_g/2).
:- multifile(mass_range_g/3).
:- multifile(length_cm/2).
:- multifile(width_cm/2).
:- multifile(chamber_count/2).
:- multifile(blood_supply/2).
:- multifile(innervation/2).
:- multifile(drains_into/2).
:- multifile(adjacent_to/2).

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(organ/1).
:- discontiguous(vessel/1).
:- discontiguous(part_of/2).
:- discontiguous(subpart_of/2).
:- discontiguous(body_region/2).
:- discontiguous(tissue_type/2).
:- discontiguous(primary_function/2).
:- discontiguous(mass_g/2).
:- discontiguous(length_cm/2).
:- discontiguous(blood_supply/2).

% ============================================================
% HEART
% ============================================================

organ(heart).
vital_organ(heart).
hollow_organ(heart).

common_name(heart, 'Heart').
latin_name(heart, 'Cor').

part_of(heart, cardiovascular_system).
body_region(heart, thorax).
body_cavity(heart, thoracic_cavity).
adjacent_to(heart, lung).

tissue_type(heart, cardiac_muscle).
cell_type(heart, cardiomyocyte).

primary_function(heart, blood_circulation).

mass_g(heart, 300).
mass_range_g(heart, 250, 350).
length_cm(heart, 12).
width_cm(heart, 9).

chamber_count(heart, 4).

blood_supply(heart, coronary_artery).
innervation(heart, vagus_nerve).

% --- Chambers ---

subpart_of(left_ventricle, heart).
subpart_of(right_ventricle, heart).
subpart_of(left_atrium, heart).
subpart_of(right_atrium, heart).

common_name(left_ventricle, 'Left ventricle').
common_name(right_ventricle, 'Right ventricle').
common_name(left_atrium, 'Left atrium').
common_name(right_atrium, 'Right atrium').

primary_function(left_ventricle, systemic_circulation).
primary_function(right_ventricle, pulmonary_circulation).

% --- Valves ---

subpart_of(mitral_valve, left_atrium).
subpart_of(aortic_valve, left_ventricle).
subpart_of(tricuspid_valve, right_atrium).
subpart_of(pulmonary_valve, right_ventricle).

common_name(mitral_valve, 'Mitral valve').
alternative_name(mitral_valve, 'Bicuspid valve').
common_name(aortic_valve, 'Aortic valve').
common_name(tricuspid_valve, 'Tricuspid valve').
common_name(pulmonary_valve, 'Pulmonary valve').

primary_function(mitral_valve, prevents_backflow).
primary_function(aortic_valve, prevents_backflow).
primary_function(tricuspid_valve, prevents_backflow).
primary_function(pulmonary_valve, prevents_backflow).

% ============================================================
% AORTA
% ============================================================

vessel(aorta).

common_name(aorta, 'Aorta').
latin_name(aorta, 'Aorta').

part_of(aorta, cardiovascular_system).
body_region(aorta, thorax).
tissue_type(aorta, elastic_tissue).

primary_function(aorta, systemic_blood_distribution).

length_cm(aorta, 40).
width_cm(aorta, 3).

% ============================================================
% VENA CAVA
% ============================================================

vessel(superior_vena_cava).
common_name(superior_vena_cava, 'Superior vena cava').
part_of(superior_vena_cava, cardiovascular_system).
body_region(superior_vena_cava, thorax).
primary_function(superior_vena_cava, venous_return).
drains_into(superior_vena_cava, right_atrium).
length_cm(superior_vena_cava, 7).

vessel(inferior_vena_cava).
common_name(inferior_vena_cava, 'Inferior vena cava').
part_of(inferior_vena_cava, cardiovascular_system).
body_region(inferior_vena_cava, abdomen).
primary_function(inferior_vena_cava, venous_return).
drains_into(inferior_vena_cava, right_atrium).

% ============================================================
% CAROTID ARTERY
% ============================================================

vessel(carotid_artery).
paired_structure(carotid_artery).
common_name(carotid_artery, 'Carotid artery').
part_of(carotid_artery, cardiovascular_system).
body_region(carotid_artery, neck).
primary_function(carotid_artery, cerebral_blood_supply).

% ============================================================
% END OF FILE
% ============================================================

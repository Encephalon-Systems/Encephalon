% systems/respiratory.pl
%
% The airway and the lungs.
%
% NOT AN AUTHORITATIVE SOURCE. Approximate adult reference values, rounded
% from published ranges. Not clinical data.

:- multifile(common_name/2).
:- multifile(latin_name/2).
:- multifile(organ/1).
:- multifile(muscle/1).
:- multifile(muscle_type/2).
:- multifile(vital_organ/1).
:- multifile(hollow_organ/1).
:- multifile(paired_structure/1).
:- multifile(mass_range_g/3).
:- multifile(width_cm/2).
:- multifile(part_of/2).
:- multifile(subpart_of/2).
:- multifile(body_region/2).
:- multifile(body_cavity/2).
:- multifile(tissue_type/2).
:- multifile(cell_type/2).
:- multifile(primary_function/2).
:- multifile(mass_g/2).
:- multifile(length_cm/2).
:- multifile(lobe_count/2).
:- multifile(blood_supply/2).
:- multifile(innervation/2).
:- multifile(adjacent_to/2).

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(organ/1).
:- discontiguous(part_of/2).
:- discontiguous(subpart_of/2).
:- discontiguous(body_region/2).
:- discontiguous(tissue_type/2).
:- discontiguous(primary_function/2).
:- discontiguous(length_cm/2).
:- discontiguous(lobe_count/2).

% ============================================================
% LUNG
% ============================================================

organ(lung).
vital_organ(lung).
paired_structure(lung).

common_name(lung, 'Lung').
latin_name(lung, 'Pulmo').

part_of(lung, respiratory_system).
body_region(lung, thorax).
body_cavity(lung, thoracic_cavity).
adjacent_to(lung, heart).

tissue_type(lung, spongy_tissue).
cell_type(lung, pneumocyte).

primary_function(lung, gas_exchange).

mass_g(lung, 1000).
mass_range_g(lung, 900, 1100).

blood_supply(lung, pulmonary_artery).
innervation(lung, vagus_nerve).

% The two lungs are not identical: the left is smaller, making room for the
% heart. Stated per side rather than as one lobe_count, because a single
% number here would be wrong for one of them.
lobe_count(right_lung, 3).
lobe_count(left_lung, 2).

subpart_of(right_lung, respiratory_system).
subpart_of(left_lung, respiratory_system).
common_name(right_lung, 'Right lung').
common_name(left_lung, 'Left lung').

% --- Airway subdivisions ---

subpart_of(alveolus, lung).
subpart_of(bronchiole, lung).

common_name(alveolus, 'Alveolus').
primary_function(alveolus, gas_exchange).
tissue_type(alveolus, epithelial_tissue).

common_name(bronchiole, 'Bronchiole').
primary_function(bronchiole, air_conduction).

% ============================================================
% TRACHEA
% ============================================================

organ(trachea).
hollow_organ(trachea).

common_name(trachea, 'Windpipe').
latin_name(trachea, 'Trachea').

part_of(trachea, respiratory_system).
body_region(trachea, neck).

tissue_type(trachea, cartilage).

primary_function(trachea, air_conduction).

length_cm(trachea, 11).
width_cm(trachea, 2).

innervation(trachea, vagus_nerve).

% ============================================================
% BRONCHUS
% ============================================================

organ(bronchus).
hollow_organ(bronchus).
paired_structure(bronchus).

common_name(bronchus, 'Bronchus').
latin_name(bronchus, 'Bronchus').

part_of(bronchus, respiratory_system).
body_region(bronchus, thorax).

tissue_type(bronchus, cartilage).

primary_function(bronchus, air_conduction).

% ============================================================
% DIAPHRAGM
% ============================================================

muscle(diaphragm).

common_name(diaphragm, 'Diaphragm').
latin_name(diaphragm, 'Diaphragma').

part_of(diaphragm, respiratory_system).
body_region(diaphragm, thorax).

tissue_type(diaphragm, skeletal_muscle).
muscle_type(diaphragm, skeletal).

primary_function(diaphragm, breathing).

innervation(diaphragm, phrenic_nerve).

% ============================================================
% LARYNX
% ============================================================

organ(larynx).
hollow_organ(larynx).

common_name(larynx, 'Voice box').
latin_name(larynx, 'Larynx').

part_of(larynx, respiratory_system).
body_region(larynx, neck).

tissue_type(larynx, cartilage).

primary_function(larynx, phonation).

length_cm(larynx, 5).

% ============================================================
% END OF FILE
% ============================================================

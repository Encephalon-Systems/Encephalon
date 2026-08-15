% systems/nervous.pl
%
% The brain, the spinal cord, and the named nerves the other system files
% refer to.
%
% NOT AN AUTHORITATIVE SOURCE. Approximate adult reference values, rounded
% from published ranges. Not clinical data.

:- multifile(common_name/2).
:- multifile(latin_name/2).
:- multifile(organ/1).
:- multifile(nerve/1).
:- multifile(vital_organ/1).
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
:- multifile(lobe_count/2).
:- multifile(blood_supply/2).
:- multifile(adjacent_to/2).

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(organ/1).
:- discontiguous(nerve/1).
:- discontiguous(part_of/2).
:- discontiguous(subpart_of/2).
:- discontiguous(body_region/2).
:- discontiguous(tissue_type/2).
:- discontiguous(primary_function/2).
:- discontiguous(mass_g/2).
:- discontiguous(length_cm/2).

% ============================================================
% BRAIN
% ============================================================

organ(brain).
vital_organ(brain).

common_name(brain, 'Brain').
latin_name(brain, 'Encephalon').

part_of(brain, nervous_system).
body_region(brain, head).
body_cavity(brain, cranial_cavity).

tissue_type(brain, nervous_tissue).
cell_type(brain, neuron).

primary_function(brain, information_processing).

mass_g(brain, 1400).
mass_range_g(brain, 1300, 1500).

blood_supply(brain, carotid_artery).

% --- Major divisions ---

subpart_of(cerebrum, brain).
subpart_of(cerebellum, brain).
subpart_of(brainstem, brain).

common_name(cerebrum, 'Cerebrum').
common_name(cerebellum, 'Cerebellum').
common_name(brainstem, 'Brainstem').

primary_function(cerebrum, higher_cognition).
primary_function(cerebellum, motor_coordination).
primary_function(brainstem, autonomic_regulation).

tissue_type(cerebrum, nervous_tissue).
tissue_type(cerebellum, nervous_tissue).
tissue_type(brainstem, nervous_tissue).

% The cerebrum's lobes -- one level further down, which is what makes the
% transitive `within/2` rule worth having: a frontal lobe is within a brain
% without any fact saying so directly.
subpart_of(frontal_lobe, cerebrum).
subpart_of(parietal_lobe, cerebrum).
subpart_of(temporal_lobe, cerebrum).
subpart_of(occipital_lobe, cerebrum).

common_name(frontal_lobe, 'Frontal lobe').
common_name(parietal_lobe, 'Parietal lobe').
common_name(temporal_lobe, 'Temporal lobe').
common_name(occipital_lobe, 'Occipital lobe').

primary_function(frontal_lobe, executive_function).
primary_function(parietal_lobe, sensory_integration).
primary_function(temporal_lobe, auditory_processing).
primary_function(occipital_lobe, visual_processing).

lobe_count(cerebrum, 4).

% ============================================================
% SPINAL CORD
% ============================================================

organ(spinal_cord).
vital_organ(spinal_cord).

common_name(spinal_cord, 'Spinal cord').
latin_name(spinal_cord, 'Medulla spinalis').

part_of(spinal_cord, nervous_system).
body_region(spinal_cord, back).

tissue_type(spinal_cord, nervous_tissue).
cell_type(spinal_cord, neuron).

primary_function(spinal_cord, signal_conduction).

length_cm(spinal_cord, 45).

% ============================================================
% NAMED NERVES
% ============================================================
%
% These are the nerves the other system files name in their `innervation/2`
% facts. Recorded here so that an innervation answer can itself be looked
% up -- a fact whose value names something the pack cannot then describe is
% a dead end.

nerve(vagus_nerve).
common_name(vagus_nerve, 'Vagus nerve').
latin_name(vagus_nerve, 'Nervus vagus').
part_of(vagus_nerve, nervous_system).
primary_function(vagus_nerve, parasympathetic_regulation).
paired_structure(vagus_nerve).

nerve(phrenic_nerve).
common_name(phrenic_nerve, 'Phrenic nerve').
part_of(phrenic_nerve, nervous_system).
primary_function(phrenic_nerve, diaphragm_control).
paired_structure(phrenic_nerve).

nerve(sciatic_nerve).
common_name(sciatic_nerve, 'Sciatic nerve').
latin_name(sciatic_nerve, 'Nervus ischiadicus').
part_of(sciatic_nerve, nervous_system).
body_region(sciatic_nerve, thigh).
primary_function(sciatic_nerve, lower_limb_innervation).
paired_structure(sciatic_nerve).
length_cm(sciatic_nerve, 90).

nerve(radial_nerve).
common_name(radial_nerve, 'Radial nerve').
part_of(radial_nerve, nervous_system).
body_region(radial_nerve, upper_arm).
primary_function(radial_nerve, arm_extensor_innervation).
paired_structure(radial_nerve).

nerve(femoral_nerve).
common_name(femoral_nerve, 'Femoral nerve').
part_of(femoral_nerve, nervous_system).
body_region(femoral_nerve, thigh).
primary_function(femoral_nerve, thigh_innervation).
paired_structure(femoral_nerve).

nerve(trigeminal_nerve).
common_name(trigeminal_nerve, 'Trigeminal nerve').
part_of(trigeminal_nerve, nervous_system).
body_region(trigeminal_nerve, head).
primary_function(trigeminal_nerve, facial_sensation).
paired_structure(trigeminal_nerve).

nerve(optic_nerve).
common_name(optic_nerve, 'Optic nerve').
latin_name(optic_nerve, 'Nervus opticus').
part_of(optic_nerve, nervous_system).
body_region(optic_nerve, head).
primary_function(optic_nerve, visual_signal_conduction).
paired_structure(optic_nerve).

% ============================================================
% END OF FILE
% ============================================================

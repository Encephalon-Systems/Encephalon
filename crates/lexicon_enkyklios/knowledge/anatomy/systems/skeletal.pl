% systems/skeletal.pl
%
% Bones and joints.
%
% NOT AN AUTHORITATIVE SOURCE. Approximate adult reference values, rounded
% from published ranges. Not clinical data. Bone lengths in particular vary
% with stature; the figures here are mid-range adult values.

:- multifile(common_name/2).
:- multifile(latin_name/2).
:- multifile(bone/1).
:- multifile(paired_structure/1).
:- multifile(part_of/2).
:- multifile(subpart_of/2).
:- multifile(body_region/2).
:- multifile(tissue_type/2).
:- multifile(cell_type/2).
:- multifile(primary_function/2).
:- multifile(mass_g/2).
:- multifile(length_cm/2).
:- multifile(length_range_cm/3).
:- multifile(bone_type/2).
:- multifile(bone_count/2).
:- multifile(vertebra_count/2).
:- multifile(articulates_with/2).
:- multifile(joint_type/2).

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(bone/1).
:- discontiguous(paired_structure/1).
:- discontiguous(part_of/2).
:- discontiguous(body_region/2).
:- discontiguous(tissue_type/2).
:- discontiguous(primary_function/2).
:- discontiguous(length_cm/2).
:- discontiguous(bone_type/2).
:- discontiguous(articulates_with/2).

% ============================================================
% THE SKELETON AS A WHOLE
% ============================================================

bone_count(adult_skeleton, 206).
bone_count(neonatal_skeleton, 270).
vertebra_count(vertebral_column, 33).

% ============================================================
% FEMUR
% ============================================================

bone(femur).
paired_structure(femur).

common_name(femur, 'Thigh bone').
latin_name(femur, 'Os femoris').

part_of(femur, skeletal_system).
body_region(femur, thigh).
tissue_type(femur, osseous_tissue).
cell_type(femur, osteocyte).

primary_function(femur, weight_bearing).

bone_type(femur, long_bone).
length_cm(femur, 48).
length_range_cm(femur, 43, 53).
mass_g(femur, 260).

articulates_with(femur, tibia).
articulates_with(femur, patella).
articulates_with(femur, hip_bone).
joint_type(knee, hinge_joint).

% ============================================================
% HUMERUS
% ============================================================

bone(humerus).
paired_structure(humerus).

common_name(humerus, 'Upper arm bone').
latin_name(humerus, 'Humerus').

part_of(humerus, skeletal_system).
body_region(humerus, upper_arm).
tissue_type(humerus, osseous_tissue).

primary_function(humerus, arm_support).

bone_type(humerus, long_bone).
length_cm(humerus, 36).

articulates_with(humerus, scapula).
articulates_with(humerus, radius).
articulates_with(humerus, ulna).
joint_type(shoulder, ball_and_socket_joint).

% ============================================================
% TIBIA
% ============================================================

bone(tibia).
paired_structure(tibia).

common_name(tibia, 'Shin bone').
latin_name(tibia, 'Tibia').

part_of(tibia, skeletal_system).
body_region(tibia, lower_leg).
tissue_type(tibia, osseous_tissue).

primary_function(tibia, weight_bearing).

bone_type(tibia, long_bone).
length_cm(tibia, 40).

articulates_with(tibia, femur).
articulates_with(tibia, fibula).

% ============================================================
% SKULL
% ============================================================

bone(skull).

common_name(skull, 'Skull').
latin_name(skull, 'Cranium').

part_of(skull, skeletal_system).
body_region(skull, head).
tissue_type(skull, osseous_tissue).

primary_function(skull, brain_protection).

bone_type(skull, flat_bone).
bone_count(skull, 22).

% ============================================================
% STERNUM
% ============================================================

bone(sternum).

common_name(sternum, 'Breastbone').
latin_name(sternum, 'Sternum').

part_of(sternum, skeletal_system).
body_region(sternum, thorax).
tissue_type(sternum, osseous_tissue).

primary_function(sternum, thoracic_protection).

bone_type(sternum, flat_bone).
length_cm(sternum, 17).

articulates_with(sternum, rib).
articulates_with(sternum, clavicle).

% ============================================================
% RIB
% ============================================================

bone(rib).
paired_structure(rib).

common_name(rib, 'Rib').
latin_name(rib, 'Costa').

part_of(rib, skeletal_system).
body_region(rib, thorax).
tissue_type(rib, osseous_tissue).

primary_function(rib, thoracic_protection).

bone_type(rib, flat_bone).
bone_count(rib_cage, 24).

articulates_with(rib, sternum).
articulates_with(rib, vertebra).

% ============================================================
% VERTEBRA
% ============================================================

bone(vertebra).

common_name(vertebra, 'Vertebra').
latin_name(vertebra, 'Vertebra').

part_of(vertebra, skeletal_system).
body_region(vertebra, back).
tissue_type(vertebra, osseous_tissue).

primary_function(vertebra, spinal_cord_protection).

bone_type(vertebra, irregular_bone).

% ============================================================
% SCAPULA
% ============================================================

bone(scapula).
bone(ulna).
bone(radius).
bone(patella).
bone(clavicle).
bone(fibula).
bone(mandible).
bone(calcaneus).
bone(sacrum).
paired_structure(scapula).

common_name(scapula, 'Shoulder blade').
common_name(ulna, 'Ulna').
common_name(radius, 'Radius').
common_name(patella, 'Patella').
common_name(clavicle, 'Clavicle').
common_name(fibula, 'Fibula').
common_name(mandible, 'Mandible').
common_name(calcaneus, 'Calcaneus').
common_name(sacrum, 'Sacrum').
latin_name(scapula, 'Scapula').

part_of(scapula, skeletal_system).
part_of(ulna, skeletal_system).
part_of(radius, skeletal_system).
part_of(patella, skeletal_system).
part_of(clavicle, skeletal_system).
part_of(fibula, skeletal_system).
part_of(mandible, skeletal_system).
part_of(calcaneus, skeletal_system).
part_of(sacrum, skeletal_system).
body_region(scapula, shoulder).
body_region(ulna, forearm).
body_region(radius, forearm).
body_region(patella, knee).
body_region(clavicle, shoulder).
body_region(fibula, lower_leg).
body_region(mandible, jaw).
body_region(calcaneus, foot).
body_region(sacrum, pelvis).
tissue_type(scapula, osseous_tissue).

primary_function(scapula, arm_attachment).
primary_function(ulna, elbow_movement).
primary_function(radius, forearm_rotation).
primary_function(patella, knee_extension).
primary_function(clavicle, shoulder_support).
primary_function(fibula, ankle_stability).
primary_function(mandible, chewing).
primary_function(calcaneus, weight_bearing).
primary_function(sacrum, weight_transfer).

bone_type(scapula, flat_bone).

articulates_with(scapula, humerus).
articulates_with(scapula, clavicle).

% ============================================================
% END OF FILE
% ============================================================

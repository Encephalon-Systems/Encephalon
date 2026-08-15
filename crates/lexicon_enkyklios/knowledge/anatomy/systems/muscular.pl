% systems/muscular.pl
%
% Skeletal muscles, with their attachments and actions.
%
% NOT AN AUTHORITATIVE SOURCE. Approximate adult reference values. Muscle
% origins and insertions are simplified to their principal attachment --
% most of these muscles have several heads or several attachment sites, and
% only the main one is recorded.

:- multifile(common_name/2).
:- multifile(latin_name/2).
:- multifile(muscle/1).
:- multifile(paired_structure/1).
:- multifile(part_of/2).
:- multifile(body_region/2).
:- multifile(tissue_type/2).
:- multifile(cell_type/2).
:- multifile(primary_function/2).
:- multifile(muscle_action/2).
:- multifile(muscle_origin/2).
:- multifile(muscle_insertion/2).
:- multifile(muscle_type/2).
:- multifile(length_cm/2).
:- multifile(mass_g/2).
:- multifile(innervation/2).

:- discontiguous(common_name/2).
:- discontiguous(latin_name/2).
:- discontiguous(muscle/1).
:- discontiguous(part_of/2).
:- discontiguous(body_region/2).
:- discontiguous(tissue_type/2).
:- discontiguous(muscle_action/2).
:- discontiguous(muscle_origin/2).
:- discontiguous(muscle_insertion/2).
:- discontiguous(innervation/2).

% ============================================================
% BICEPS BRACHII
% ============================================================

muscle(biceps_brachii).
paired_structure(biceps_brachii).

common_name(biceps_brachii, 'Biceps').
latin_name(biceps_brachii, 'Musculus biceps brachii').

part_of(biceps_brachii, muscular_system).
body_region(biceps_brachii, upper_arm).

tissue_type(biceps_brachii, skeletal_muscle).
muscle_type(biceps_brachii, skeletal).
cell_type(biceps_brachii, myocyte).

primary_function(biceps_brachii, elbow_flexion).
muscle_action(biceps_brachii, elbow_flexion).
muscle_action(biceps_brachii, forearm_supination).

muscle_origin(biceps_brachii, scapula).
muscle_insertion(biceps_brachii, radius).

innervation(biceps_brachii, musculocutaneous_nerve).

% ============================================================
% TRICEPS BRACHII
% ============================================================

muscle(triceps_brachii).
paired_structure(triceps_brachii).

common_name(triceps_brachii, 'Triceps').
latin_name(triceps_brachii, 'Musculus triceps brachii').

part_of(triceps_brachii, muscular_system).
body_region(triceps_brachii, upper_arm).

tissue_type(triceps_brachii, skeletal_muscle).
muscle_type(triceps_brachii, skeletal).

primary_function(triceps_brachii, elbow_extension).
muscle_action(triceps_brachii, elbow_extension).

muscle_origin(triceps_brachii, scapula).
muscle_insertion(triceps_brachii, ulna).

innervation(triceps_brachii, radial_nerve).

% ============================================================
% QUADRICEPS FEMORIS
% ============================================================

muscle(quadriceps_femoris).
paired_structure(quadriceps_femoris).

common_name(quadriceps_femoris, 'Quadriceps').
latin_name(quadriceps_femoris, 'Musculus quadriceps femoris').

part_of(quadriceps_femoris, muscular_system).
body_region(quadriceps_femoris, thigh).

tissue_type(quadriceps_femoris, skeletal_muscle).
muscle_type(quadriceps_femoris, skeletal).

primary_function(quadriceps_femoris, knee_extension).
muscle_action(quadriceps_femoris, knee_extension).

muscle_origin(quadriceps_femoris, femur).
muscle_insertion(quadriceps_femoris, patella).

innervation(quadriceps_femoris, femoral_nerve).

% ============================================================
% GLUTEUS MAXIMUS
% ============================================================

muscle(gluteus_maximus).
paired_structure(gluteus_maximus).

common_name(gluteus_maximus, 'Gluteus maximus').
latin_name(gluteus_maximus, 'Musculus gluteus maximus').

part_of(gluteus_maximus, muscular_system).
body_region(gluteus_maximus, hip).

tissue_type(gluteus_maximus, skeletal_muscle).
muscle_type(gluteus_maximus, skeletal).

primary_function(gluteus_maximus, hip_extension).
muscle_action(gluteus_maximus, hip_extension).

muscle_origin(gluteus_maximus, hip_bone).
muscle_insertion(gluteus_maximus, femur).

innervation(gluteus_maximus, inferior_gluteal_nerve).

% ============================================================
% GASTROCNEMIUS
% ============================================================

muscle(gastrocnemius).
paired_structure(gastrocnemius).

common_name(gastrocnemius, 'Calf muscle').
latin_name(gastrocnemius, 'Musculus gastrocnemius').

part_of(gastrocnemius, muscular_system).
body_region(gastrocnemius, lower_leg).

tissue_type(gastrocnemius, skeletal_muscle).
muscle_type(gastrocnemius, skeletal).

primary_function(gastrocnemius, ankle_plantarflexion).
muscle_action(gastrocnemius, ankle_plantarflexion).

muscle_origin(gastrocnemius, femur).
muscle_insertion(gastrocnemius, calcaneus).

innervation(gastrocnemius, tibial_nerve).

% ============================================================
% DELTOID
% ============================================================

muscle(deltoid).
paired_structure(deltoid).

common_name(deltoid, 'Deltoid').
latin_name(deltoid, 'Musculus deltoideus').

part_of(deltoid, muscular_system).
body_region(deltoid, shoulder).

tissue_type(deltoid, skeletal_muscle).
muscle_type(deltoid, skeletal).

primary_function(deltoid, shoulder_abduction).
muscle_action(deltoid, shoulder_abduction).

muscle_origin(deltoid, clavicle).
muscle_insertion(deltoid, humerus).

innervation(deltoid, axillary_nerve).

% ============================================================
% MASSETER
% ============================================================

muscle(masseter).
paired_structure(masseter).

common_name(masseter, 'Masseter').
latin_name(masseter, 'Musculus masseter').

part_of(masseter, muscular_system).
body_region(masseter, head).

tissue_type(masseter, skeletal_muscle).
muscle_type(masseter, skeletal).

primary_function(masseter, jaw_elevation).
muscle_action(masseter, jaw_elevation).

muscle_insertion(masseter, mandible).

innervation(masseter, trigeminal_nerve).

% ============================================================
% END OF FILE
% ============================================================

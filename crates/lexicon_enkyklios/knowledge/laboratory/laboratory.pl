:- multifile(common_name/2).
:- multifile(noun_kind/2).
:- multifile(everyday_use/2).

common_name(microscope, 'Microscope').
common_name(centrifuge, 'Centrifuge').
common_name(pipette, 'Pipette').
common_name(prism, 'Prism').
common_name(balance, 'Balance').
common_name(incubator, 'Incubator').

noun_kind(microscope, laboratory_instrument).
noun_kind(centrifuge, laboratory_instrument).
noun_kind(pipette, laboratory_instrument).
noun_kind(prism, laboratory_instrument).
noun_kind(balance, laboratory_instrument).
noun_kind(incubator, laboratory_instrument).

everyday_use(microscope, magnifying_tiny_objects).
everyday_use(centrifuge, separating_mixture_components).
everyday_use(pipette, transferring_small_amounts_of_liquid).
everyday_use(prism, separating_white_light_into_colors).
everyday_use(balance, comparing_masses).
everyday_use(incubator, maintaining_a_controlled_temperature).

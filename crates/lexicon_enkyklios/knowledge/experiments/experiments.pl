% Typical environmental differences, not proof of causality.
:- multifile(environment_factor/2).
:- multifile(factor_level/2).
:- multifile(growth_resource/2).

environment_factor(sunny_window, light).
environment_factor(dark_cupboard, light).
environment_factor(bright_room, light).
environment_factor(dark_room, light).
environment_factor(warm_room, temperature).
environment_factor(cold_room, temperature).
environment_factor(damp_soil, moisture).
environment_factor(dry_soil, moisture).

factor_level(sunny_window, high).
factor_level(dark_cupboard, low).
factor_level(bright_room, high).
factor_level(dark_room, low).
factor_level(warm_room, high).
factor_level(cold_room, low).
factor_level(damp_soil, high).
factor_level(dry_soil, low).

growth_resource(plant, light).
growth_resource(plant, water).
growth_resource(seedling, light).
growth_resource(seedling, water).

:- multifile(loss_process/2).
loss_process(water, evaporation).

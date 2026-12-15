% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(fragility, 'Fragility').
common_name(elasticity, 'Elasticity').
common_name(hardness, 'Hardness').
common_name(flexibility, 'Flexibility').
common_name(conductivity, 'Conductivity').
common_name(absorbency, 'Absorbency').
common_name(buoyancy, 'Buoyancy').

noun_kind(fragility, physical_property).
noun_kind(elasticity, physical_property).
noun_kind(hardness, physical_property).
noun_kind(flexibility, physical_property).
noun_kind(conductivity, physical_property).
noun_kind(absorbency, physical_property).
noun_kind(buoyancy, physical_property).

property_example(fragility, glass).
property_example(elasticity, rubber).
property_example(hardness, diamond).
property_example(flexibility, fabric).
property_example(conductivity, copper).
property_example(absorbency, cotton).
property_example(buoyancy, cork).

surface_type(floor, hard).
surface_type(kitchen_floor, hard).
surface_type(concrete, hard).
surface_type(tile, hard).
surface_type(pavement, hard).
surface_type(hard_floor, hard).
surface_type(pillow, soft).
surface_type(bed, soft).
surface_type(cushion, soft).
surface_type(carpet, soft).
surface_type(blanket, soft).
surface_type(sofa, soft).

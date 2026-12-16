% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(wood, 'Wood').
common_name(steel, 'Steel').
common_name(rubber, 'Rubber').
common_name(cotton, 'Cotton').
common_name(ceramic, 'Ceramic').
common_name(copper, 'Copper').
common_name(wool, 'Wool').
common_name(paper, 'Paper').
common_name(porcelain, 'Porcelain').
common_name(aluminum, 'Aluminum').
common_name(silk, 'Silk').
common_name(linen, 'Linen').
common_name(cork, 'Cork').
common_name(nylon, 'Nylon').
common_name(granite, 'Granite').
common_name(leather, 'Leather').
common_name(bronze, 'Bronze').

noun_kind(wood, material).
noun_kind(steel, material).
noun_kind(rubber, material).
noun_kind(cotton, material).
noun_kind(ceramic, material).
noun_kind(copper, material).
noun_kind(wool, material).
noun_kind(paper, material).
noun_kind(porcelain, material).
noun_kind(aluminum, material).
noun_kind(silk, material).
noun_kind(linen, material).
noun_kind(cork, material).
noun_kind(nylon, material).
noun_kind(granite, material).
noun_kind(leather, material).
noun_kind(bronze, material).

material_property(wood, combustible).
material_property(steel, strong).
material_property(rubber, elastic).
material_property(cotton, absorbent).
material_property(ceramic, brittle).
material_property(copper, conductive).
material_property(wool, insulating).
material_property(paper, absorbent).
material_property(porcelain, brittle).
material_property(glass, brittle).
material_property(fabric, flexible).
material_property(aluminum, lightweight).
material_property(silk, smooth).
material_property(linen, absorbent).
material_property(cork, buoyant).
material_property(nylon, durable).
material_property(granite, hard).
material_property(leather, tough).
material_property(bronze, strong).

% Typical behavior, conditional on material and ordinary conditions.
property_process(absorbent, water_absorption).
property_process(insulating, heat_retention).
property_process(brittle, fracture).
property_process(elastic, elastic_recovery).
property_process(buoyant, flotation).
property_process(transparent, light_transmission).
property_process(magnetic, magnetic_attraction).
property_process(waterproof, water_resistance).
property_process(electrically_conductive, electrical_conduction).
property_process(thermally_conductive, heat_transfer).

% Conductivity depends on the kind of energy being transferred.
material_behavior(copper, electrically_conductive).
material_behavior(aluminum, electrically_conductive).
material_behavior(steel, electrically_conductive).
material_behavior(iron, electrically_conductive).
material_behavior(silver, electrically_conductive).
material_behavior(copper, thermally_conductive).
material_behavior(aluminum, thermally_conductive).
material_behavior(iron, thermally_conductive).
material_behavior(steel, thermally_conductive).
material_behavior(iron, magnetic).
material_behavior(nickel, magnetic).
material_behavior(cobalt, magnetic).
material_behavior(clear_glass, transparent).
material_behavior(wax, waterproof).
material_behavior(rubber, waterproof).

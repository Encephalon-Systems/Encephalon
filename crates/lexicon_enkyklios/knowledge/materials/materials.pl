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

noun_kind(wood, material).
noun_kind(steel, material).
noun_kind(rubber, material).
noun_kind(cotton, material).
noun_kind(ceramic, material).
noun_kind(copper, material).
noun_kind(wool, material).
noun_kind(paper, material).
noun_kind(porcelain, material).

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

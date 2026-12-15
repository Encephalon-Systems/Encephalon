% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(vase, 'Vase').
common_name(mirror, 'Mirror').
common_name(window, 'Window').
common_name(mug, 'Mug').
common_name(pillow, 'Pillow').
common_name(table, 'Table').
common_name(chair, 'Chair').
common_name(spoon, 'Spoon').
common_name(bowl, 'Bowl').
common_name(plate, 'Plate').

noun_kind(vase, household_item).
noun_kind(mirror, household_item).
noun_kind(window, household_item).
noun_kind(mug, household_item).
noun_kind(pillow, household_item).
noun_kind(table, household_item).
noun_kind(chair, household_item).
noun_kind(spoon, household_item).
noun_kind(bowl, household_item).
noun_kind(plate, household_item).

made_of(vase, ceramic).
made_of(mirror, glass).
made_of(window, glass).
made_of(mug, ceramic).
made_of(pillow, fabric).
made_of(table, wood).
made_of(chair, wood).
made_of(spoon, steel).
made_of(bowl, ceramic).
made_of(plate, porcelain).
made_of(glass, glass).
made_of(eraser, rubber).
made_of(towel, cotton).

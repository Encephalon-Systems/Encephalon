% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(made_of/2).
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
common_name(kettle, 'Kettle').
common_name(saucepan, 'Saucepan').
common_name(curtain, 'Curtain').
common_name(rug, 'Rug').
common_name(cutting_board, 'Cutting board').
common_name(whisk, 'Whisk').
common_name(colander, 'Colander').
common_name(teapot, 'Teapot').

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
noun_kind(kettle, household_item).
noun_kind(saucepan, household_item).
noun_kind(curtain, household_item).
noun_kind(rug, household_item).
noun_kind(cutting_board, household_item).
noun_kind(whisk, household_item).
noun_kind(colander, household_item).
noun_kind(teapot, household_item).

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
made_of(kettle, steel).
made_of(saucepan, aluminum).
made_of(curtain, cotton).
made_of(rug, wool).
made_of(cutting_board, wood).
made_of(whisk, steel).
made_of(colander, plastic).
made_of(teapot, ceramic).

% Representative constructions.
made_of(wire, copper).
made_of(nail, iron).
made_of(paper_clip, iron).
made_of(rubber_band, rubber).
made_of(rain_boot, rubber).
made_of(bath_mat, cotton).
made_of(blanket, wool).
made_of(lens, clear_glass).
made_of(stopper, cork).

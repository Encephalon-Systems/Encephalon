:- multifile(common_name/2).
:- multifile(noun_kind/2).
:- multifile(everyday_use/2).

common_name(hammer, 'hammer').
common_name(screwdriver, 'screwdriver').
common_name(wrench, 'wrench').
common_name(clamp, 'clamp').
common_name(hand_saw, 'hand saw').
common_name(spirit_level, 'spirit level').
common_name(paintbrush, 'paintbrush').
common_name(chisel, 'chisel').
common_name(mallet, 'mallet').
common_name(hand_drill, 'hand drill').

noun_kind(hammer, hand_tool).
noun_kind(screwdriver, hand_tool).
noun_kind(wrench, hand_tool).
noun_kind(clamp, hand_tool).
noun_kind(hand_saw, hand_tool).
noun_kind(spirit_level, hand_tool).
noun_kind(paintbrush, hand_tool).
noun_kind(chisel, hand_tool).
noun_kind(mallet, hand_tool).
noun_kind(hand_drill, hand_tool).

everyday_use(hammer, driving_nails).
everyday_use(screwdriver, turning_screws).
everyday_use(wrench, turning_nuts_and_bolts).
everyday_use(clamp, holding_workpieces_together).
everyday_use(hand_saw, cutting_wood).
everyday_use(spirit_level, checking_whether_a_surface_is_level).
everyday_use(paintbrush, applying_paint).
everyday_use(chisel, carving_material).
everyday_use(mallet, tapping_parts_into_place).
everyday_use(hand_drill, boring_holes).

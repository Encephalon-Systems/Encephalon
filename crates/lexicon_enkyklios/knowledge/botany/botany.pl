% Typical examples for noun lookup. Relations are illustrative, not exhaustive.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(root, 'Root').
common_name(stem, 'Stem').
common_name(leaf, 'Leaf').
common_name(petal, 'Petal').
common_name(sepal, 'Sepal').
common_name(stamen, 'Stamen').
common_name(stigma, 'Stigma').
common_name(bark, 'Bark').
common_name(trunk, 'Trunk').
common_name(seed_coat, 'Seed coat').
common_name(root_hair, 'Root hair').
common_name(needle, 'Needle').

noun_kind(root, plant_part).
noun_kind(stem, plant_part).
noun_kind(leaf, plant_part).
noun_kind(petal, plant_part).
noun_kind(sepal, plant_part).
noun_kind(stamen, plant_part).
noun_kind(stigma, plant_part).
noun_kind(bark, plant_part).
noun_kind(trunk, plant_part).
noun_kind(seed_coat, plant_part).
noun_kind(root_hair, plant_part).
noun_kind(needle, plant_part).

plant_whole(root, plant).
plant_whole(stem, plant).
plant_whole(leaf, plant).
plant_whole(petal, flower).
plant_whole(sepal, flower).
plant_whole(stamen, flower).
plant_whole(stigma, flower).
plant_whole(bark, tree).
plant_whole(trunk, tree).
plant_whole(seed_coat, seed).
plant_whole(root_hair, root).
plant_whole(needle, conifer).

plant_role(root, absorbing_water_and_minerals).
plant_role(stem, supporting_leaves).
plant_role(leaf, making_sugars_by_photosynthesis).
plant_role(petal, attracting_pollinators).
plant_role(sepal, protecting_the_flower_bud).
plant_role(stamen, producing_pollen).
plant_role(stigma, receiving_pollen).
plant_role(bark, protecting_inner_tissues).
plant_role(trunk, supporting_branches).
plant_role(seed_coat, protecting_the_embryo).
plant_role(root_hair, increasing_absorbing_surface_area).
plant_role(needle, photosynthesis).

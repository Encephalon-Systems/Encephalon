% Representative examples.
:- multifile(common_name/2).
:- multifile(noun_kind/2).

common_name(coral_reef, 'Coral reef').
common_name(tundra, 'Tundra').
common_name(savanna, 'Savanna').
common_name(rainforest, 'Rainforest').
common_name(desert, 'Desert').
common_name(wetland, 'Wetland').
common_name(mangrove_forest, 'Mangrove forest').
common_name(kelp_forest, 'Kelp forest').

noun_kind(coral_reef, ecosystem).
noun_kind(tundra, ecosystem).
noun_kind(savanna, ecosystem).
noun_kind(rainforest, ecosystem).
noun_kind(desert, ecosystem).
noun_kind(wetland, ecosystem).
noun_kind(mangrove_forest, ecosystem).
noun_kind(kelp_forest, ecosystem).

typical_inhabitant(coral_reef, clownfish).
typical_inhabitant(tundra, arctic_fox).
typical_inhabitant(savanna, giraffe).
typical_inhabitant(rainforest, sloth).
typical_inhabitant(desert, fennec_fox).
typical_inhabitant(wetland, heron).
typical_inhabitant(mangrove_forest, mudskipper).
typical_inhabitant(kelp_forest, sea_otter).

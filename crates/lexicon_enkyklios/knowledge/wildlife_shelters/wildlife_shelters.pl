% Typical examples for noun lookup. Relations are illustrative, not exhaustive.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(beaver, 'Beaver').
common_name(badger, 'Badger').
common_name(rabbit, 'Rabbit').
common_name(fox, 'Fox').
common_name(squirrel, 'Squirrel').
common_name(otter, 'Otter').
common_name(honeybee, 'Honeybee').
common_name(ant, 'Ant').
common_name(eagle, 'Eagle').
common_name(woodpecker, 'Woodpecker').
common_name(bat, 'Bat').
common_name(mole, 'Mole').

noun_kind(beaver, rodent).
noun_kind(badger, mammal).
noun_kind(rabbit, mammal).
noun_kind(fox, mammal).
noun_kind(squirrel, rodent).
noun_kind(otter, mammal).
noun_kind(honeybee, insect).
noun_kind(ant, insect).
noun_kind(eagle, bird).
noun_kind(woodpecker, bird).
noun_kind(bat, mammal).
noun_kind(mole, mammal).

shelter(beaver, lodge).
shelter(badger, sett).
shelter(rabbit, burrow).
shelter(fox, den).
shelter(squirrel, drey).
shelter(otter, holt).
shelter(honeybee, hive).
shelter(ant, nest).
shelter(eagle, eyrie).
shelter(woodpecker, tree_cavity).
shelter(bat, roost).
shelter(mole, burrow).

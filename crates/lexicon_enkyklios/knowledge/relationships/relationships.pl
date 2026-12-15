% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(sibling, 'Sibling').
common_name(aunt, 'Aunt').
common_name(grandparent, 'Grandparent').
common_name(cousin, 'Cousin').
common_name(niece, 'Niece').
common_name(nephew, 'Nephew').

noun_kind(sibling, family_relationship).
noun_kind(aunt, family_relationship).
noun_kind(grandparent, family_relationship).
noun_kind(cousin, family_relationship).
noun_kind(niece, family_relationship).
noun_kind(nephew, family_relationship).

kinship(sibling, brother_or_sister).
kinship(aunt, sister_of_a_parent_or_spouse_of_a_sibling_of_a_parent).
kinship(grandparent, parent_of_a_parent).
kinship(cousin, child_of_an_aunt_or_uncle).
kinship(niece, daughter_of_a_sibling).
kinship(nephew, son_of_a_sibling).

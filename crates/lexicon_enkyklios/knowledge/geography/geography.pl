% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).
:- multifile(continent/2).

common_name(france, 'France').
common_name(japan, 'Japan').
common_name(ghana, 'Ghana').
common_name(canada, 'Canada').
common_name(brazil, 'Brazil').
common_name(india, 'India').
common_name(kenya, 'Kenya').
common_name(peru, 'Peru').

noun_kind(france, country).
noun_kind(japan, country).
noun_kind(ghana, country).
noun_kind(canada, country).
noun_kind(brazil, country).
noun_kind(india, country).
noun_kind(kenya, country).
noun_kind(peru, country).

continent(france, europe).
continent(japan, asia).
continent(ghana, africa).
continent(canada, north_america).
continent(brazil, south_america).
continent(india, asia).
continent(kenya, africa).
continent(peru, south_america).

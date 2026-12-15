% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(mathematics, 'Mathematics').
common_name(biology, 'Biology').
common_name(history, 'History').
common_name(chemistry, 'Chemistry').
common_name(geography, 'Geography').
common_name(astronomy, 'Astronomy').

noun_kind(mathematics, subject).
noun_kind(biology, subject).
noun_kind(history, subject).
noun_kind(chemistry, subject).
noun_kind(geography, subject).
noun_kind(astronomy, subject).

studies(mathematics, numbers_and_patterns).
studies(biology, living_things).
studies(history, past_events).
studies(chemistry, matter_and_its_changes).
studies(geography, places_and_environments).
studies(astronomy, celestial_objects).

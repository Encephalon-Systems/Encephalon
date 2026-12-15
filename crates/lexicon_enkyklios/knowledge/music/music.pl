% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(ukulele, 'Ukulele').
common_name(guitar, 'Guitar').
common_name(violin, 'Violin').
common_name(cello, 'Cello').
common_name(flute, 'Flute').
common_name(clarinet, 'Clarinet').
common_name(trumpet, 'Trumpet').
common_name(trombone, 'Trombone').
common_name(drum, 'Drum').

noun_kind(ukulele, musical_instrument).
noun_kind(guitar, musical_instrument).
noun_kind(violin, musical_instrument).
noun_kind(cello, musical_instrument).
noun_kind(flute, musical_instrument).
noun_kind(clarinet, musical_instrument).
noun_kind(trumpet, musical_instrument).
noun_kind(trombone, musical_instrument).
noun_kind(drum, musical_instrument).

instrument_family(ukulele, string).
instrument_family(guitar, string).
instrument_family(violin, string).
instrument_family(cello, string).
instrument_family(flute, woodwind).
instrument_family(clarinet, woodwind).
instrument_family(trumpet, brass).
instrument_family(trombone, brass).
instrument_family(drum, percussion).

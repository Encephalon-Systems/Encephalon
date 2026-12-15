% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(minute, 'Minute').
common_name(hour, 'Hour').
common_name(day, 'Day').
common_name(week, 'Week').
common_name(fortnight, 'Fortnight').
common_name(decade, 'Decade').
common_name(century, 'Century').

noun_kind(minute, time_unit).
noun_kind(hour, time_unit).
noun_kind(day, time_unit).
noun_kind(week, time_unit).
noun_kind(fortnight, time_unit).
noun_kind(decade, time_unit).
noun_kind(century, time_unit).

duration(minute, '60 seconds').
duration(hour, '60 minutes').
duration(day, '24 hours').
duration(week, '7 days').
duration(fortnight, '14 days').
duration(decade, '10 years').
duration(century, '100 years').

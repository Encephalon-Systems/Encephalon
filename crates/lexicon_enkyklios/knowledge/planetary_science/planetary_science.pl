:- multifile(common_name/2).
:- multifile(noun_kind/2).
:- multifile(planet_class/2).

common_name(mercury, 'Mercury').
common_name(venus, 'Venus').
common_name(earth, 'Earth').
common_name(mars, 'Mars').
common_name(jupiter, 'Jupiter').
common_name(saturn, 'Saturn').
common_name(uranus, 'Uranus').
common_name(neptune, 'Neptune').

noun_kind(mercury, planet).
noun_kind(venus, planet).
noun_kind(earth, planet).
noun_kind(mars, planet).
noun_kind(jupiter, planet).
noun_kind(saturn, planet).
noun_kind(uranus, planet).
noun_kind(neptune, planet).

planet_class(mercury, rocky_planet).
planet_class(venus, rocky_planet).
planet_class(earth, rocky_planet).
planet_class(mars, rocky_planet).
planet_class(jupiter, gas_giant).
planet_class(saturn, gas_giant).
planet_class(uranus, ice_giant).
planet_class(neptune, ice_giant).

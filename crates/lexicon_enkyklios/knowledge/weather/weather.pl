% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(rain, 'Rain').
common_name(snow, 'Snow').
common_name(fog, 'Fog').
common_name(hail, 'Hail').
common_name(frost, 'Frost').
common_name(wind, 'Wind').
common_name(drought, 'Drought').

noun_kind(rain, weather_phenomenon).
noun_kind(snow, weather_phenomenon).
noun_kind(fog, weather_phenomenon).
noun_kind(hail, weather_phenomenon).
noun_kind(frost, weather_phenomenon).
noun_kind(wind, weather_phenomenon).
noun_kind(drought, weather_phenomenon).

weather_effect(rain, wet_surfaces).
weather_effect(snow, reduced_visibility).
weather_effect(fog, reduced_visibility).
weather_effect(hail, impact_damage).
weather_effect(frost, slippery_surfaces).
weather_effect(wind, air_movement).
weather_effect(drought, water_shortage).

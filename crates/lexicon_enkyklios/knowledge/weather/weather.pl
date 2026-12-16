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
common_name(blizzard, 'Blizzard').
common_name(thunderstorm, 'Thunderstorm').
common_name(tornado, 'Tornado').
common_name(heatwave, 'Heatwave').
common_name(sleet, 'Sleet').
common_name(downpour, 'Downpour').
common_name(mist, 'Mist').
common_name(freezing_rain, 'Freezing rain').

noun_kind(rain, weather_phenomenon).
noun_kind(snow, weather_phenomenon).
noun_kind(fog, weather_phenomenon).
noun_kind(hail, weather_phenomenon).
noun_kind(frost, weather_phenomenon).
noun_kind(wind, weather_phenomenon).
noun_kind(drought, weather_phenomenon).
noun_kind(blizzard, weather_phenomenon).
noun_kind(thunderstorm, weather_phenomenon).
noun_kind(tornado, weather_phenomenon).
noun_kind(heatwave, weather_phenomenon).
noun_kind(sleet, weather_phenomenon).
noun_kind(downpour, weather_phenomenon).
noun_kind(mist, weather_phenomenon).
noun_kind(freezing_rain, weather_phenomenon).

weather_effect(rain, wet_surfaces).
weather_effect(snow, reduced_visibility).
weather_effect(fog, reduced_visibility).
weather_effect(hail, impact_damage).
weather_effect(frost, slippery_surfaces).
weather_effect(wind, air_movement).
weather_effect(drought, water_shortage).
weather_effect(blizzard, poor_visibility).
weather_effect(thunderstorm, lightning).
weather_effect(tornado, wind_damage).
weather_effect(heatwave, heat_stress).
weather_effect(sleet, slippery_roads).
weather_effect(downpour, flash_flooding).
weather_effect(mist, reduced_visibility).
weather_effect(freezing_rain, ice_buildup).

% Representative examples.
:- multifile(common_name/2).
:- multifile(noun_kind/2).

common_name(bridge, 'Bridge').
common_name(tunnel, 'Tunnel').
common_name(aqueduct, 'Aqueduct').
common_name(reservoir, 'Reservoir').
common_name(railway, 'Railway').
common_name(lighthouse, 'Lighthouse').
common_name(sewer, 'Sewer').
common_name(power_line, 'Power line').

noun_kind(bridge, infrastructure_feature).
noun_kind(tunnel, infrastructure_feature).
noun_kind(aqueduct, infrastructure_feature).
noun_kind(reservoir, infrastructure_feature).
noun_kind(railway, infrastructure_feature).
noun_kind(lighthouse, infrastructure_feature).
noun_kind(sewer, infrastructure_feature).
noun_kind(power_line, infrastructure_feature).

infrastructure_role(bridge, crossing_obstacles).
infrastructure_role(tunnel, passing_through_obstacles).
infrastructure_role(aqueduct, carrying_water).
infrastructure_role(reservoir, storing_water).
infrastructure_role(railway, transporting_people_and_goods).
infrastructure_role(lighthouse, guiding_ships).
infrastructure_role(sewer, carrying_wastewater).
infrastructure_role(power_line, transmitting_electricity).

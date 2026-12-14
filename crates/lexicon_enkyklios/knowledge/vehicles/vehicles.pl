% English noun entries. Properties describe typical forms or standard play.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(bicycle, 'Bicycle').
common_name(unicycle, 'Unicycle').
common_name(tricycle, 'Tricycle').
common_name(motorcycle, 'Motorcycle').
common_name(car, 'Car').
common_name(electric_car, 'Electric car').
common_name(bus, 'Bus').
common_name(train, 'Train').
common_name(tram, 'Tram').
common_name(skateboard, 'Skateboard').
common_name(canoe, 'Canoe').
common_name(kayak, 'Kayak').
common_name(sailboat, 'Sailboat').
common_name(helicopter, 'Helicopter').
common_name(airplane, 'Airplane').

noun_kind(bicycle, land_vehicle).
noun_kind(unicycle, land_vehicle).
noun_kind(tricycle, land_vehicle).
noun_kind(motorcycle, land_vehicle).
noun_kind(car, land_vehicle).
noun_kind(electric_car, land_vehicle).
noun_kind(bus, land_vehicle).
noun_kind(train, rail_vehicle).
noun_kind(tram, rail_vehicle).
noun_kind(skateboard, land_vehicle).
noun_kind(canoe, watercraft).
noun_kind(kayak, watercraft).
noun_kind(sailboat, watercraft).
noun_kind(helicopter, aircraft).
noun_kind(airplane, aircraft).

wheel_count(bicycle, 2).
wheel_count(unicycle, 1).
wheel_count(tricycle, 3).
wheel_count(motorcycle, 2).
wheel_count(car, 4).
wheel_count(electric_car, 4).
wheel_count(skateboard, 4).
wheel_count(canoe, 0).
wheel_count(kayak, 0).
wheel_count(sailboat, 0).

power_source(bicycle, human_power).
power_source(unicycle, human_power).
power_source(tricycle, human_power).
power_source(motorcycle, engine).
power_source(motorcycle, electric_motor).
power_source(car, engine).
power_source(car, electric_motor).
power_source(electric_car, electric_motor).
power_source(bus, engine).
power_source(bus, electric_motor).
power_source(train, diesel_engine).
power_source(train, electricity).
power_source(tram, electricity).
power_source(skateboard, human_power).
power_source(canoe, human_power).
power_source(kayak, human_power).
power_source(sailboat, wind).
power_source(helicopter, engine).
power_source(airplane, engine).

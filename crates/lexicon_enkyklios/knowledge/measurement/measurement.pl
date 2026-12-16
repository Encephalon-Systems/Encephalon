% Typical examples for noun lookup. Relations are illustrative, not exhaustive.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(barometer, 'Barometer').
common_name(anemometer, 'Anemometer').
common_name(thermometer, 'Thermometer').
common_name(rain_gauge, 'Rain gauge').
common_name(hygrometer, 'Hygrometer').
common_name(wind_vane, 'Wind vane').
common_name(stopwatch, 'Stopwatch').
common_name(ruler, 'Ruler').
common_name(measuring_tape, 'Measuring tape').
common_name(odometer, 'Odometer').
common_name(speedometer, 'Speedometer').
common_name(voltmeter, 'Voltmeter').
common_name(ammeter, 'Ammeter').
common_name(protractor, 'Protractor').
common_name(altimeter, 'Altimeter').
common_name(graduated_cylinder, 'Graduated cylinder').

noun_kind(barometer, measuring_instrument).
noun_kind(anemometer, measuring_instrument).
noun_kind(thermometer, measuring_instrument).
noun_kind(rain_gauge, measuring_instrument).
noun_kind(hygrometer, measuring_instrument).
noun_kind(wind_vane, measuring_instrument).
noun_kind(stopwatch, measuring_instrument).
noun_kind(ruler, measuring_instrument).
noun_kind(measuring_tape, measuring_instrument).
noun_kind(odometer, measuring_instrument).
noun_kind(speedometer, measuring_instrument).
noun_kind(voltmeter, measuring_instrument).
noun_kind(ammeter, measuring_instrument).
noun_kind(protractor, measuring_instrument).
noun_kind(altimeter, measuring_instrument).
noun_kind(graduated_cylinder, measuring_instrument).

measures(barometer, air_pressure).
measures(anemometer, wind_speed).
measures(thermometer, temperature).
measures(rain_gauge, rainfall).
measures(hygrometer, humidity).
measures(wind_vane, wind_direction).
measures(stopwatch, elapsed_time).
measures(ruler, length).
measures(measuring_tape, length).
measures(odometer, distance_traveled).
measures(speedometer, speed).
measures(voltmeter, voltage).
measures(ammeter, electric_current).
measures(protractor, angle).
measures(altimeter, altitude).
measures(graduated_cylinder, liquid_volume).

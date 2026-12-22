:- multifile(common_name/2).
:- multifile(noun_kind/2).
:- multifile(planet_class/2).
:- multifile(orbits/2).
:- multifile(orbital_region/2).
:- multifile(has_moon/2).
:- multifile(moon_count/2).
:- multifile(largest_moon/2).
% Grouped by body below, so three predicates are split within this file.
:- discontiguous(noun_kind/2).
:- discontiguous(planet_class/2).
:- discontiguous(orbits/2).

% The solar system: the Sun, the eight planets, the five dwarf planets the
% IAU recognises, and the major moons. Only settled facts: moon_count is
% stated where the number is long settled (the giants keep gaining small
% moons, so theirs is left out), and has_moon lists the major moons, so a
% list is complete only where moon_count says so.

% ---------------------------------------------------------------- names

common_name(sun, 'the Sun').

common_name(mercury, 'Mercury').
common_name(venus, 'Venus').
common_name(earth, 'Earth').
common_name(mars, 'Mars').
common_name(jupiter, 'Jupiter').
common_name(saturn, 'Saturn').
common_name(uranus, 'Uranus').
common_name(neptune, 'Neptune').

common_name(ceres, 'Ceres').
common_name(pluto, 'Pluto').
common_name(haumea, 'Haumea').
common_name(makemake, 'Makemake').
common_name(eris, 'Eris').

common_name(moon, 'the Moon').
common_name(phobos, 'Phobos').
common_name(deimos, 'Deimos').
common_name(io, 'Io').
common_name(europa, 'Europa').
common_name(ganymede, 'Ganymede').
common_name(callisto, 'Callisto').
common_name(amalthea, 'Amalthea').
common_name(mimas, 'Mimas').
common_name(enceladus, 'Enceladus').
common_name(tethys, 'Tethys').
common_name(dione, 'Dione').
common_name(rhea, 'Rhea').
common_name(titan, 'Titan').
common_name(hyperion, 'Hyperion').
common_name(iapetus, 'Iapetus').
common_name(phoebe, 'Phoebe').
common_name(miranda, 'Miranda').
common_name(ariel, 'Ariel').
common_name(umbriel, 'Umbriel').
common_name(titania, 'Titania').
common_name(oberon, 'Oberon').
common_name(triton, 'Triton').
common_name(proteus, 'Proteus').
common_name(nereid, 'Nereid').
common_name(charon, 'Charon').
common_name(styx, 'Styx').
common_name(nix, 'Nix').
common_name(kerberos, 'Kerberos').
common_name(hydra, 'Hydra').
common_name(dysnomia, 'Dysnomia').
common_name(hiiaka, 'Hiʻiaka').
common_name(namaka, 'Namaka').

common_name(asteroid_belt, 'the asteroid belt').
common_name(kuiper_belt, 'the Kuiper belt').
common_name(scattered_disc, 'the scattered disc').

% ------------------------------------------------------------- planets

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

orbits(mercury, sun).
orbits(venus, sun).
orbits(earth, sun).
orbits(mars, sun).
orbits(jupiter, sun).
orbits(saturn, sun).
orbits(uranus, sun).
orbits(neptune, sun).

% -------------------------------------------------------- dwarf planets

noun_kind(ceres, dwarf_planet).
noun_kind(pluto, dwarf_planet).
noun_kind(haumea, dwarf_planet).
noun_kind(makemake, dwarf_planet).
noun_kind(eris, dwarf_planet).

% "What kind of planet is Pluto?" has a true answer: a dwarf planet.
planet_class(ceres, dwarf_planet).
planet_class(pluto, dwarf_planet).
planet_class(haumea, dwarf_planet).
planet_class(makemake, dwarf_planet).
planet_class(eris, dwarf_planet).

orbits(ceres, sun).
orbits(pluto, sun).
orbits(haumea, sun).
orbits(makemake, sun).
orbits(eris, sun).

orbital_region(ceres, asteroid_belt).
orbital_region(pluto, kuiper_belt).
orbital_region(haumea, kuiper_belt).
orbital_region(makemake, kuiper_belt).
orbital_region(eris, scattered_disc).

% --------------------------------------------------------------- moons

moon_count(mercury, 0).
moon_count(venus, 0).
moon_count(earth, 1).
moon_count(mars, 2).
moon_count(ceres, 0).
moon_count(pluto, 5).
moon_count(haumea, 2).
moon_count(makemake, 1).
moon_count(eris, 1).

has_moon(earth, moon).
has_moon(mars, phobos).
has_moon(mars, deimos).
has_moon(jupiter, io).
has_moon(jupiter, europa).
has_moon(jupiter, ganymede).
has_moon(jupiter, callisto).
has_moon(jupiter, amalthea).
has_moon(saturn, mimas).
has_moon(saturn, enceladus).
has_moon(saturn, tethys).
has_moon(saturn, dione).
has_moon(saturn, rhea).
has_moon(saturn, titan).
has_moon(saturn, hyperion).
has_moon(saturn, iapetus).
has_moon(saturn, phoebe).
has_moon(uranus, miranda).
has_moon(uranus, ariel).
has_moon(uranus, umbriel).
has_moon(uranus, titania).
has_moon(uranus, oberon).
has_moon(neptune, triton).
has_moon(neptune, proteus).
has_moon(neptune, nereid).
has_moon(pluto, charon).
has_moon(pluto, styx).
has_moon(pluto, nix).
has_moon(pluto, kerberos).
has_moon(pluto, hydra).
has_moon(eris, dysnomia).
has_moon(haumea, hiiaka).
has_moon(haumea, namaka).

largest_moon(earth, moon).
largest_moon(mars, phobos).
largest_moon(jupiter, ganymede).
largest_moon(saturn, titan).
largest_moon(uranus, titania).
largest_moon(neptune, triton).
largest_moon(pluto, charon).
largest_moon(eris, dysnomia).
largest_moon(haumea, hiiaka).

orbits(moon, earth).
orbits(phobos, mars).
orbits(deimos, mars).
orbits(io, jupiter).
orbits(europa, jupiter).
orbits(ganymede, jupiter).
orbits(callisto, jupiter).
orbits(amalthea, jupiter).
orbits(mimas, saturn).
orbits(enceladus, saturn).
orbits(tethys, saturn).
orbits(dione, saturn).
orbits(rhea, saturn).
orbits(titan, saturn).
orbits(hyperion, saturn).
orbits(iapetus, saturn).
orbits(phoebe, saturn).
orbits(miranda, uranus).
orbits(ariel, uranus).
orbits(umbriel, uranus).
orbits(titania, uranus).
orbits(oberon, uranus).
orbits(triton, neptune).
orbits(proteus, neptune).
orbits(nereid, neptune).
orbits(charon, pluto).
orbits(styx, pluto).
orbits(nix, pluto).
orbits(kerberos, pluto).
orbits(hydra, pluto).
orbits(dysnomia, eris).
orbits(hiiaka, haumea).
orbits(namaka, haumea).

% Earth's Moon has no noun_kind: "What is a moon?" is the dictionary's to
% answer. Hydra, Styx and Proteus have none either: each name is as often
% the myth (or the dictionary's serpent) as the moon.
noun_kind(phobos, moon).
noun_kind(deimos, moon).
noun_kind(io, moon).
noun_kind(europa, moon).
noun_kind(ganymede, moon).
noun_kind(callisto, moon).
noun_kind(amalthea, moon).
noun_kind(mimas, moon).
noun_kind(enceladus, moon).
noun_kind(tethys, moon).
noun_kind(dione, moon).
noun_kind(rhea, moon).
noun_kind(titan, moon).
noun_kind(hyperion, moon).
noun_kind(iapetus, moon).
noun_kind(phoebe, moon).
noun_kind(miranda, moon).
noun_kind(ariel, moon).
noun_kind(umbriel, moon).
noun_kind(titania, moon).
noun_kind(oberon, moon).
noun_kind(triton, moon).
noun_kind(nereid, moon).
noun_kind(charon, moon).
noun_kind(nix, moon).
noun_kind(kerberos, moon).
noun_kind(dysnomia, moon).
noun_kind(hiiaka, moon).
noun_kind(namaka, moon).

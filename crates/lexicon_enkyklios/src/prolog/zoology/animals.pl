% animals.pl
% Master loader for the animal knowledge base system

:- ensure_loaded('mammals/felidae.pl').
:- ensure_loaded('mammals/canidae.pl').
:- ensure_loaded('mammals/elephantidae.pl').
:- ensure_loaded('mammals/hominidae.pl').
:- ensure_loaded('mammals/cetacea.pl').
:- ensure_loaded('mammals/ursidae.pl').
:- ensure_loaded('mammals/bovidae.pl').
:- ensure_loaded('mammals/macropodidae.pl').
:- ensure_loaded('birds/accipitridae.pl').
:- ensure_loaded('birds/spheniscidae.pl').
:- ensure_loaded('birds/psittacidae.pl').
:- ensure_loaded('reptiles/pythonidae.pl').
:- ensure_loaded('reptiles/crocodylidae.pl').
:- ensure_loaded('reptiles/testudinidae.pl').
:- ensure_loaded('amphibians/ranidae.pl').
:- ensure_loaded('amphibians/salamandridae.pl').
:- ensure_loaded('fish/lamnidae.pl').
:- ensure_loaded('fish/salmonidae.pl').
:- ensure_loaded('insects/formicidae.pl').
:- ensure_loaded('insects/apidae.pl').
:- ensure_loaded('arachnids/araneidae.pl').

% ============================================
% CORE CLASSIFICATION SYSTEM
% ============================================

animal(X) :- vertebrate(X).
animal(X) :- invertebrate(X).

vertebrate(X) :- mammal(X).
vertebrate(X) :- bird(X).
vertebrate(X) :- reptile(X).
vertebrate(X) :- amphibian(X).
vertebrate(X) :- fish(X).

invertebrate(X) :- insect(X).
invertebrate(X) :- arachnid(X).
invertebrate(X) :- mollusk(X).
invertebrate(X) :- crustacean(X).
invertebrate(X) :- annelid(X).

% ============================================
% UNIVERSAL PROPERTIES
% ============================================

needs_water(X) :- animal(X).
needs_food(X) :- animal(X).
needs_oxygen(X) :- animal(X).

% Breathing
breathes_air(X) :- mammal(X).
breathes_air(X) :- bird(X).
breathes_air(X) :- reptile(X).
breathes_air(X) :- amphibian(X).
breathes_air(X) :- insect(X).
breathes_air(X) :- arachnid(X).

breathes_water(X) :- fish(X).

% Reproduction
lays_eggs(X) :- bird(X).
lays_eggs(X) :- reptile(X).
lays_eggs(X) :- amphibian(X).
lays_eggs(X) :- fish(X).
lays_eggs(X) :- insect(X).
lays_eggs(X) :- arachnid(X).

gives_live_birth(X) :- mammal(X).

% Blood temperature
warm_blooded(X) :- mammal(X).
warm_blooded(X) :- bird(X).

cold_blooded(X) :- reptile(X).
cold_blooded(X) :- amphibian(X).
cold_blooded(X) :- fish(X).
cold_blooded(X) :- insect(X).
cold_blooded(X) :- arachnid(X).

% Domestication
domestic(domestic_dog).
domestic(domestic_cat).
domestic(cattle).
domestic(goat).
domestic(sheep).
domestic(pig).

wild(X) :- animal(X), not(domestic(X)).

% ============================================
% HELPER PREDICATES
% ============================================

% Find all animals in a category
list_category(Category) :-
    call(Category, X),
    write(X), nl,
    fail.
list_category(_).

% Get animal's family
get_family(Animal, Family) :-
    family(Animal, Family).

% Get animal's class
get_class(Animal, Class) :-
    (mammal(Animal) -> Class = 'Mammalia'
    ; bird(Animal) -> Class = 'Aves'
    ; reptile(Animal) -> Class = 'Reptilia'
    ; amphibian(Animal) -> Class = 'Amphibia'
    ; fish(Animal) -> Class = 'Pisces'
    ; insect(Animal) -> Class = 'Insecta'
    ; arachnid(Animal) -> Class = 'Arachnida').

% ============================================
% PROFILE DISPLAY (same as before)
% ============================================

profile(Animal) :-
    animal(Animal),
    write('╔══════════════════════════════════════════════════════════════╗'), nl,
    write('║                    ANIMAL PROFILE                           ║'), nl,
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    format('║ Species:       ~w~32t║', [Animal]), nl,
    (common_name(Animal, C) -> format('║ Common Name:   ~w~32t║', [C]), nl ; true),
    (scientific_name(Animal, S) -> format('║ Scientific:    ~w~32t║', [S]), nl ; true),
    (family(Animal, F) -> format('║ Family:        ~w~32t║', [F]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (habitat_type(Animal, H) -> 
        format('║ Habitat:       ~w~32t║', [H]), nl ; true),
    (continent(Animal, C) -> 
        format('║ Continent:     ~w~32t║', [C]), nl ; true),
    (country(Animal, C) -> 
        format('║ Country:       ~w~32t║', [C]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (diet_type(Animal, D) -> 
        format('║ Diet:          ~w~32t║', [D]), nl ; true),
    (diet_details(Animal, D) -> 
        format('║ Food:          ~w~32t║', [D]), nl ; true),
    (daily_food_kg(Animal, D) -> 
        format('║ Daily Food:    ~w kg~30t║', [D]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (weight_kg(Animal, W) -> 
        format('║ Weight:        ~w kg~32t║', [W]), nl ; true),
    (height_m(Animal, H) -> 
        format('║ Height:        ~w m~34t║', [H]), nl ; true),
    (length_m(Animal, L) -> 
        format('║ Length:        ~w m~34t║', [L]), nl ; true),
    (wingspan_m(Animal, W) -> 
        format('║ Wingspan:      ~w m~32t║', [W]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (lifespan_years(Animal, L) -> 
        format('║ Lifespan:      ~w years~31t║', [L]), nl ; true),
    (gestation_days(Animal, G) -> 
        format('║ Gestation:     ~w days~32t║', [G]), nl ; true),
    (clutch_size(Animal, C) -> 
        format('║ Clutch Size:   ~w~32t║', [C]), nl ; true),
    (offspring_count(Animal, O) -> 
        format('║ Offspring:     ~w~32t║', [O]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (social_structure(Animal, S) -> 
        format('║ Social:        ~w~32t║', [S]), nl ; true),
    (group_size(Animal, G) -> 
        format('║ Group Size:    ~w~32t║', [G]), nl ; true),
    (activity_pattern(Animal, A) -> 
        format('║ Activity:      ~w~32t║', [A]), nl ; true),
    (sleep_hours(Animal, S) -> 
        format('║ Sleep:         ~w hrs/day~29t║', [S]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (conservation_status(Animal, C) -> 
        format('║ Status:        ~w~32t║', [C]), nl ; true),
    (threats(Animal, T) -> 
        format('║ Threats:       ~w~32t║', [T]), nl ; true),
    
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (speed_kmh(Animal, S) -> 
        format('║ Speed:         ~w km/h~31t║', [S]), nl ; true),
    (unique_trait(Animal, T1) -> 
        format('║ ★ ~w~34t║', [T1]), nl ; true),
    (unique_trait(Animal, T2), T2 \= T1 -> 
        format('║ ★ ~w~34t║', [T2]), nl ; true),
    (unique_trait(Animal, T3), T3 \= T2, T3 \= T1 -> 
        format('║ ★ ~w~34t║', [T3]), nl ; true),
    
    write('╚══════════════════════════════════════════════════════════════╝'), nl.

% ============================================
% COMPARISON (same as before)
% ============================================

compare(A1, A2) :-
    animal(A1), animal(A2), A1 \= A2,
    write('╔══════════════════════════════════════════════════════════════╗'), nl,
    write('║                    COMPARISON                               ║'), nl,
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    format('║              ~w     vs     ~w~24t║', [A1, A2]), nl,
    write('╠══════════════════════════════════════════════════════════════╣'), nl,
    
    (weight_kg(A1, W1), weight_kg(A2, W2) ->
        format('║ Weight:    ~w kg     ~w kg~27t║', [W1, W2]), nl,
        (W1 > W2 -> format('║ → ~w is heavier~32t║', [A1]), nl
         ; W1 < W2 -> format('║ → ~w is heavier~32t║', [A2]), nl
         ; write('║ → Equal weight~35t║'), nl) ; true),
    
    (lifespan_years(A1, L1), lifespan_years(A2, L2) ->
        format('║ Lifespan:  ~w yrs    ~w yrs~27t║', [L1, L2]), nl,
        (L1 > L2 -> format('║ → ~w lives longer~31t║', [A1]), nl
         ; L1 < L2 -> format('║ → ~w lives longer~31t║', [A2]), nl
         ; write('║ → Equal lifespan~35t║'), nl) ; true),
    
    (speed_kmh(A1, S1), speed_kmh(A2, S2) ->
        format('║ Speed:     ~w km/h   ~w km/h~26t║', [S1, S2]), nl,
        (S1 > S2 -> format('║ → ~w is faster~32t║', [A1]), nl
         ; S1 < S2 -> format('║ → ~w is faster~32t║', [A2]), nl
         ; write('║ → Equal speed~35t║'), nl) ; true),
    
    (sleep_hours(A1, Sh1), sleep_hours(A2, Sh2) ->
        format('║ Sleep:     ~w hrs    ~w hrs~27t║', [Sh1, Sh2]), nl,
        (Sh1 > Sh2 -> format('║ → ~w sleeps more~31t║', [A1]), nl
         ; Sh1 < Sh2 -> format('║ → ~w sleeps more~31t║', [A2]), nl
         ; write('║ → Equal sleep~35t║'), nl) ; true),
    
    (diet_type(A1, D1), diet_type(A2, D2) ->
        format('║ Diet:      ~w      ~w~28t║', [D1, D2]), nl ; true),
    
    (conservation_status(A1, C1), conservation_status(A2, C2) ->
        format('║ Status:    ~w      ~w~28t║', [C1, C2]), nl ; true),
    
    write('╚══════════════════════════════════════════════════════════════╝'), nl.

% ============================================
% QUERY HELPERS
% ============================================

% Find animals by trait
with_trait(Trait, Animal) :-
    animal(Animal),
    unique_trait(Animal, Trait).

% Find animals by habitat
in_habitat(Habitat, Animal) :-
    animal(Animal),
    habitat_type(Animal, Habitat).

% Find animals by diet
with_diet(Diet, Animal) :-
    animal(Animal),
    diet_type(Animal, Diet).

% Find animals by conservation status
status(Status, Animal) :-
    animal(Animal),
    conservation_status(Animal, Status).

% ============================================
% LIST ALL AVAILABLE SPECIES
% ============================================

list_species :-
    write('Available Animals:'), nl,
    findall(X, animal(X), List),
    sort(List, Sorted),
    print_list(Sorted).

print_list([]).
print_list([H|T]) :-
    write('  - '), write(H), nl,
    print_list(T).

% ============================================
% EXAMPLE QUERIES
% ============================================

/*
LOADING:
?- [animals].

QUERIES:
?- profile(lion).
?- profile(blue_whale).
?- profile(african_elephant).
?- profile(gorilla).
?- profile(kangaroo).
?- profile(emperor_penguin).
?- profile(nile_crocodile).

?- list_species.
?- list_category(mammal).
?- list_category(bird).
?- list_category(reptile).

?- with_trait('Largest living land animal', X).
?- with_trait('Fastest land animal', X).
?- in_habitat(savanna, X).
?- in_habitat(antarctic, X).
?- with_diet(carnivore, X).
?- status('EN', X).
?- status('VU', X).

?- compare(lion, tiger).
?- compare(blue_whale, african_elephant).
?- compare(gorilla, chimpanzee).

% Complex queries:
?- mammal(X), diet_type(X, carnivore), continent(X, 'Africa').
?- weight_range(100, 1000, X).
?- lifespan_range(50, 100, X).
?- unique_trait(X, 'Hibernates during winter').
*/
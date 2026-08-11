% main.pl
% Main control file for the Animal Knowledge Base System
% Scryer Prolog compatible version

% ============================================================
% LOAD THE KNOWLEDGE BASE
% ============================================================

% Relative path, resolved against the process's current working
% directory (not against this file's location, and not against
% load.pl's location either -- Scryer's use_module/1 is always
% CWD-relative). Run scryer-prolog from the zoology/ directory
% (the one containing animals.pl and the species folders) -- so
% animals.pl needs no directory prefix here.
:- use_module('zoology/animals.pl').

% ============================================================
% COMMAND-LINE INTERFACE
% ============================================================

% Entry point
main :-
    print_welcome,
    command_loop.

% Welcome message
print_welcome :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|       ANIMAL KNOWLEDGE BASE SYSTEM v2.0 (Scryer)                    |'), nl,
    write('|       Lexicon Grammaticae - Zoological Knowledge Base                |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    write('|  Commands:                                                           |'), nl,
    write('|    info(Animal)          - Show full animal profile                  |'), nl,
    write('|    brief(Animal)         - Show brief animal info                    |'), nl,
    write('|    list                  - List all species                          |'), nl,
    write('|    list(Category)        - List animals in category                  |'), nl,
    write('|    status(Status)        - List animals by conservation status       |'), nl,
    write('|    compare(A1,A2)        - Compare two animals                       |'), nl,
    write('|    help                  - Show this help                            |'), nl,
    write('|    quit                  - Exit system                               |'), nl,
    write('+----------------------------------------------------------------------+'), nl, nl.

% Command loop
command_loop :-
    write('> '),
    read(Command),
    handle_command(Command).

% --- Command handlers ---

handle_command(quit) :-
    write('Goodbye!'), nl, !.

handle_command(help) :-
    print_welcome, !,
    command_loop.

handle_command(list) :-
    list_species, !,
    command_loop.

% info(Animal) - Full profile
handle_command(info(Animal)) :-
    (animal(Animal) -> display_profile(Animal) ; write('Unknown animal: '), write(Animal), nl), !,
    command_loop.

% brief(Animal) - Quick info
handle_command(brief(Animal)) :-
    (animal(Animal) -> display_brief(Animal) ; write('Unknown animal: '), write(Animal), nl), !,
    command_loop.

% compare(A1, A2)
handle_command(compare(A1, A2)) :-
    (animal(A1), animal(A2) -> compare_animals(A1, A2) 
     ; write('Unknown animal(s)'), nl), !,
    command_loop.

% list(Category)
handle_command(list(Category)) :-
    list_category(Category), !,
    command_loop.

% status(Status)
handle_command(status(Status)) :-
    list_status(Status), !,
    command_loop.

% Unrecognized command
handle_command(Command) :-
    write('Unknown command: '), write(Command), nl,
    write('Type "help" for available commands.'), nl, !,
    command_loop.

% ============================================================
% DISPLAY FUNCTIONS
% ============================================================

% --- Full Profile ---

display_profile(Animal) :-
    animal(Animal),
    write('+----------------------------------------------------------------------+'), nl,
    write('|                    ANIMAL PROFILE                                     |'), nl,
    write('+----------------------------------------------------------------------+'), nl,

    % Basic info
    write('|  Species:       '), write(Animal), nl,
    (common_name(Animal, CommonName) -> 
        write('|  Common Name:   '), write(CommonName), nl ; true),
    (scientific_name(Animal, SciName) -> 
        write('|  Scientific:    '), write(SciName), nl ; true),

    % Taxonomy
    (family_name(Animal, Family) -> 
        write('|  Family:        '), write(Family), nl ; true),
    (subfamily_name(Animal, Subfamily) -> 
        write('|  Subfamily:     '), write(Subfamily), nl ; true),
    (genus_name(Animal, Genus) -> 
        write('|  Genus:         '), write(Genus), nl ; true),
    (species_name(Animal, Species) -> 
        write('|  Species:       '), write(Species), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Classification
    (class_name(Animal, Class) -> 
        write('|  Class:         '), write(Class), nl ; true),
    (order_name(Animal, Order) -> 
        write('|  Order:         '), write(Order), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Distribution
    write('|  Distribution:~54t|'), nl,
    (continent(Animal, Continent) -> 
        write('|    Continent:   '), write(Continent), nl ; true),
    (country(Animal, Country) -> 
        write('|    Country:     '), write(Country), nl ; true),
    (ocean(Animal, Ocean) -> 
        write('|    Ocean:       '), write(Ocean), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Habitat
    write('|  Habitat:~62t|'), nl,
    (habitat_type(Animal, Habitat) -> 
        write('|    '), write(Habitat), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Diet
    (diet_type(Animal, DietType) -> 
        write('|  Diet:          '), write(DietType), nl ; true),
    (diet_item(Animal, DietItem) -> 
        write('|    - '), write(DietItem), nl ; true),
    (daily_food_kg(Animal, DailyFood) -> 
        write('|  Daily Food:    '), write(DailyFood), write(' kg'), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Physical Characteristics
    write('|  Physical Characteristics:~47t|'), nl,
    (weight_kg(Animal, Weight) -> 
        write('|    Weight:      '), write(Weight), write(' kg'), nl ; true),
    (weight_range_kg(Animal, WMin, WMax) -> 
        write('|    Weight:      '), write(WMin), write(' - '), write(WMax), write(' kg'), nl ; true),
    (height_m(Animal, Height) -> 
        write('|    Height:      '), write(Height), write(' m'), nl ; true),
    (length_m(Animal, Length) -> 
        write('|    Length:      '), write(Length), write(' m'), nl ; true),
    (wingspan_m(Animal, Wingspan) -> 
        write('|    Wingspan:    '), write(Wingspan), write(' m'), nl ; true),
    (tail_length_m(Animal, TailLen) -> 
        write('|    Tail:        '), write(TailLen), write(' m'), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Life History
    write('|  Life History:~55t|'), nl,
    (lifespan_years(Animal, Lifespan) -> 
        write('|    Lifespan:    '), write(Lifespan), write(' years'), nl ; true),
    (gestation_days(Animal, Gestation) -> 
        write('|    Gestation:   '), write(Gestation), write(' days'), nl ; true),
    (offspring_count_range(Animal, OMin, OMax) -> 
        write('|    Offspring:   '), write(OMin), write(' - '), write(OMax), nl ; true),
    (offspring_unit(Animal, OUnit) -> 
        write('|    Unit:        '), write(OUnit), nl ; true),
    (birth_weight_kg(Animal, BirthWeight) -> 
        write('|    Birth Wgt:   '), write(BirthWeight), write(' kg'), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Behavior
    write('|  Behavior:~58t|'), nl,
    (social_structure(Animal, Social) -> 
        write('|    Social:      '), write(Social), nl ; true),
    (activity_pattern(Animal, Activity) -> 
        write('|    Activity:    '), write(Activity), nl ; true),
    (sleep_hours(Animal, Sleep) -> 
        write('|    Sleep:       '), write(Sleep), write(' hrs/day'), nl ; true),
    (communication(Animal, Comm) -> 
        write('|    Comm:        '), write(Comm), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Conservation
    (conservation_status(Animal, Status) -> 
        write('|  Status:        '), write(Status), nl ; true),
    (conservation_authority(Animal, Authority) -> 
        write('|  Authority:     '), write(Authority), nl ; true),
    (threats(Animal, Threat) -> 
        write('|    Threat:      '), write(Threat), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Locomotion
    (speed_kmh(Animal, Speed) -> 
        write('|  Speed:         '), write(Speed), write(' km/h'), nl ; true),

    write('+----------------------------------------------------------------------+'), nl,

    % Traits -- collect all unique_trait/2 facts
    write('|  Unique Traits:~53t|'), nl,
    findall(Trait, unique_trait(Animal, Trait), Traits),
    print_traits(Traits),

    write('+----------------------------------------------------------------------+'), nl.

print_traits([]).
print_traits([T|Rest]) :-
    write('|    * '), write(T), nl,
    print_traits(Rest).

% --- Brief Profile ---

display_brief(Animal) :-
    animal(Animal),
    write('+----------------------------------------------+'), nl,
    write('|  '), write(Animal), nl,
    write('+----------------------------------------------+'), nl,
    (common_name(Animal, CommonName) -> 
        write('|  Name: '), write(CommonName), nl ; true),
    (family_name(Animal, Family) -> 
        write('|  Family: '), write(Family), nl ; true),
    (conservation_status(Animal, Status) -> 
        write('|  Status: '), write(Status), nl ; true),
    (weight_kg(Animal, Weight) -> 
        write('|  Weight: '), write(Weight), write(' kg'), nl ; true),
    (lifespan_years(Animal, Lifespan) -> 
        write('|  Lifespan: '), write(Lifespan), write(' years'), nl ; true),
    write('+----------------------------------------------+'), nl,
    (unique_trait(Animal, Trait) -> 
        write('|  '), write(Trait), nl ; true).

% --- Compare ---

compare_animals(A1, A2) :-
    animal(A1), animal(A2), A1 \= A2,
    write('+----------------------------------------------------------------------+'), nl,
    write('|                    COMPARISON                                         |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    write('|              '), write(A1), write('     vs     '), write(A2), nl,
    write('+----------------------------------------------------------------------+'), nl,

    (weight_kg(A1, W1), weight_kg(A2, W2) ->
        write('|  Weight:    '), write(W1), write(' kg     '), write(W2), write(' kg'), nl,
        (W1 > W2 -> 
            write('|  -> '), write(A1), write(' is heavier'), nl
         ; W1 < W2 -> 
            write('|  -> '), write(A2), write(' is heavier'), nl
         ; write('|  -> Equal weight'), nl) ; true),

    (length_m(A1, L1), length_m(A2, L2) ->
        write('|  Length:    '), write(L1), write(' m      '), write(L2), write(' m'), nl,
        (L1 > L2 -> 
            write('|  -> '), write(A1), write(' is longer'), nl
         ; L1 < L2 -> 
            write('|  -> '), write(A2), write(' is longer'), nl
         ; write('|  -> Equal length'), nl) ; true),

    (lifespan_years(A1, LY1), lifespan_years(A2, LY2) ->
        write('|  Lifespan:  '), write(LY1), write(' yrs    '), write(LY2), write(' yrs'), nl,
        (LY1 > LY2 -> 
            write('|  -> '), write(A1), write(' lives longer'), nl
         ; LY1 < LY2 -> 
            write('|  -> '), write(A2), write(' lives longer'), nl
         ; write('|  -> Equal lifespan'), nl) ; true),

    (speed_kmh(A1, S1), speed_kmh(A2, S2) ->
        write('|  Speed:     '), write(S1), write(' km/h   '), write(S2), write(' km/h'), nl,
        (S1 > S2 -> 
            write('|  -> '), write(A1), write(' is faster'), nl
         ; S1 < S2 -> 
            write('|  -> '), write(A2), write(' is faster'), nl
         ; write('|  -> Equal speed'), nl) ; true),

    (diet_type(A1, D1), diet_type(A2, D2) ->
        write('|  Diet:      '), write(D1), write('      '), write(D2), nl ; true),

    (conservation_status(A1, C1), conservation_status(A2, C2) ->
        write('|  Status:    '), write(C1), write('      '), write(C2), nl ; true),

    write('+----------------------------------------------------------------------+'), nl.

% ============================================================
% LISTING HELPERS
% ============================================================

list_species :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|                    AVAILABLE SPECIES                                  |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    findall(X, animal(X), List),
    sort(List, Sorted),
    print_list(Sorted).

print_list([]).
print_list([H|T]) :-
    write('|  '), write(H), nl,
    print_list(T).

list_category(Category) :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|                    '), write(Category), write(' LIST'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    findall(X, call(Category, X), List),
    sort(List, Sorted),
    print_list(Sorted).

list_status(Status) :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|               STATUS: '), write(Status), nl,
    write('+----------------------------------------------------------------------+'), nl,
    findall(X, conservation_status(X, Status), List),
    sort(List, Sorted),
    print_list(Sorted).

% ============================================================
% QUICK LOOKUP
% ============================================================

what_is(Name) :-
    animal(Animal),
    common_name(Animal, Name),
    write(Name), write(' is a '), write(Animal), nl.

% ============================================================
% END OF FILE
% ============================================================
% anatomy/main.pl
% Entry point for the Anatomy knowledge pack.
%
% NOT AN AUTHORITATIVE SOURCE. These are approximate reference values for
% a typical healthy adult human, gathered for a grammar/reasoning experiment.
% They are not clinical data and must not be used for medical purposes.
% Individual variation is large and many values below are rounded midpoints
% of a published range.
%
% This is the SECOND pack in the knowledge/ root, and it exists partly to
% test that a second domain needs no Rust change. Enkyklios discovers this
% file by its conventional name; nothing in Rust names anatomy, `organ/1`,
% or any other predicate here.

% Relative path, resolved against the process working directory -- Scryer's
% use_module/1 is CWD-relative, and Enkyklios consults each pack from inside
% its own directory, so this needs no prefix. Same convention as zoology.
:- use_module('anatomy.pl').

% ============================================================
% COMMAND-LINE INTERFACE
% ============================================================
%
% Deliberately present. The zoology pack ships a REPL beside its facts, and
% `handle_command/1` scans identically to `carnivore/1` -- asking it as a
% fact takes the host process to 19 GB. `interface_predicates` is supposed
% to withhold that by reading Prolog's own I/O builtins, with no domain word
% in Rust. A second pack with its OWN front end is the test of that claim:
% if the filter is really domain-free, these predicates are withheld here
% too, without anyone teaching it the word "anatomy".
%
% EVERY PREDICATE BELOW IS PACK-PREFIXED, and that is not style. A pack's
% predicate names are GLOBAL -- Enkyklios consults each pack under its own
% Prolog module, but the packs share one flat predicate space (measured in
% `examples/probe_pack_isolation.rs`). This pack's first draft used the
% obvious names, and every one of them collided with zoology's identically
% named front end: Scryer printed "overwriting print_welcome/0" and
% discarded whichever pack loaded first. `probe_two_packs.rs` reports that
% class of collision, and it is why nothing here is called `main` or
% `command_loop`.
%
% The KNOWLEDGE predicates are deliberately NOT prefixed. `common_name/2`
% is shared with zoology on purpose and both packs declare it multifile, so
% the clauses accumulate and one predicate answers for both domains. The
% rule is: share a name when the packs mean the same thing by it, and
% namespace it otherwise.

anatomy_main :-
    anatomy_welcome,
    anatomy_command_loop.

anatomy_welcome :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|       HUMAN ANATOMY KNOWLEDGE BASE (Scryer)                          |'), nl,
    write('|       Lexicon Grammaticae - Enkyklios InfoPack                       |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    write('|  NOT a medical reference. Approximate adult values only.             |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    write('|  Commands:                                                           |'), nl,
    write('|    info(Structure)       - Show a full structure profile             |'), nl,
    write('|    list                  - List all structures                       |'), nl,
    write('|    list(System)          - List structures in a body system          |'), nl,
    write('|    systems               - List the body systems                     |'), nl,
    write('|    quit                  - Exit                                      |'), nl,
    write('+----------------------------------------------------------------------+'), nl, nl.

anatomy_command_loop :-
    write('> '),
    read(Command),
    anatomy_handle_command(Command).

anatomy_handle_command(quit) :-
    write('Goodbye!'), nl, !.

anatomy_handle_command(help) :-
    anatomy_welcome, !,
    anatomy_command_loop.

anatomy_handle_command(list) :-
    anatomy_list_structures, !,
    anatomy_command_loop.

anatomy_handle_command(systems) :-
    anatomy_list_systems, !,
    anatomy_command_loop.

anatomy_handle_command(info(Structure)) :-
    (   structure(Structure)
    ->  anatomy_display_profile(Structure)
    ;   write('Unknown structure: '), write(Structure), nl
    ), !,
    anatomy_command_loop.

anatomy_handle_command(list(System)) :-
    anatomy_list_system(System), !,
    anatomy_command_loop.

% The catch-all. This is the clause that loops forever under an unbound
% query, exactly as zoology's does.
anatomy_handle_command(Command) :-
    write('Unknown command: '), write(Command), nl,
    write('Type "help" for available commands.'), nl, !,
    anatomy_command_loop.

% ============================================================
% DISPLAY
% ============================================================

anatomy_display_profile(S) :-
    structure(S),
    write('+----------------------------------------------------------------------+'), nl,
    write('|  Structure:     '), write(S), nl,
    (common_name(S, Name) ->
        write('|  Common name:   '), write(Name), nl ; true),
    (latin_name(S, Latin) ->
        write('|  Latin:         '), write(Latin), nl ; true),
    write('+----------------------------------------------------------------------+'), nl,
    (part_of(S, System) ->
        write('|  System:        '), write(System), nl ; true),
    (body_region(S, Region) ->
        write('|  Region:        '), write(Region), nl ; true),
    (body_cavity(S, Cavity) ->
        write('|  Cavity:        '), write(Cavity), nl ; true),
    (tissue_type(S, Tissue) ->
        write('|  Tissue:        '), write(Tissue), nl ; true),
    write('+----------------------------------------------------------------------+'), nl,
    (primary_function(S, Function) ->
        write('|  Function:      '), write(Function), nl ; true),
    (mass_g(S, Mass) ->
        write('|  Mass:          '), write(Mass), write(' g'), nl ; true),
    (length_cm(S, Length) ->
        write('|  Length:        '), write(Length), write(' cm'), nl ; true),
    (blood_supply(S, Artery) ->
        write('|  Blood supply:  '), write(Artery), nl ; true),
    (innervation(S, Nerve) ->
        write('|  Innervation:   '), write(Nerve), nl ; true),
    write('+----------------------------------------------------------------------+'), nl.

anatomy_list_structures :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|                    STRUCTURES                                         |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    findall(S, structure(S), List),
    sort(List, Sorted),
    anatomy_print_list(Sorted).

anatomy_list_systems :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|                    BODY SYSTEMS                                       |'), nl,
    write('+----------------------------------------------------------------------+'), nl,
    findall(Sys, body_system(Sys), List),
    sort(List, Sorted),
    anatomy_print_list(Sorted).

anatomy_list_system(System) :-
    write('+----------------------------------------------------------------------+'), nl,
    write('|  SYSTEM: '), write(System), nl,
    write('+----------------------------------------------------------------------+'), nl,
    findall(S, part_of(S, System), List),
    sort(List, Sorted),
    anatomy_print_list(Sorted).

anatomy_print_list([]).
anatomy_print_list([H|T]) :-
    write('|  '), write(H), nl,
    anatomy_print_list(T).

% ============================================================
% END OF FILE
% ============================================================

:- multifile(common_name/2).
:- multifile(noun_kind/2).
:- multifile(everyday_use/2).

common_name(library_card, 'Library card').
common_name(ballot, 'Ballot').
common_name(petition, 'Petition').
common_name(passport, 'Passport').
common_name(census, 'Census').
common_name(bus_pass, 'Bus pass').

noun_kind(library_card, civic_resource).
noun_kind(ballot, civic_resource).
noun_kind(petition, civic_resource).
noun_kind(passport, civic_resource).
noun_kind(census, civic_resource).
noun_kind(bus_pass, civic_resource).

everyday_use(library_card, borrowing_books).
everyday_use(ballot, recording_a_vote).
everyday_use(petition, requesting_a_change).
everyday_use(passport, proving_identity_when_traveling).
everyday_use(census, counting_people).
everyday_use(bus_pass, paying_for_bus_rides).

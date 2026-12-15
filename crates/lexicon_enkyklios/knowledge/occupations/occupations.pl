% Typical examples, not universal rules.
:- multifile(noun_kind/2).
:- multifile(common_name/2).

common_name(teacher, 'Teacher').
common_name(nurse, 'Nurse').
common_name(doctor, 'Doctor').
common_name(librarian, 'Librarian').
common_name(carpenter, 'Carpenter').
common_name(baker, 'Baker').
common_name(chef, 'Chef').
common_name(pilot, 'Pilot').
common_name(dentist, 'Dentist').

noun_kind(teacher, occupation).
noun_kind(nurse, occupation).
noun_kind(doctor, occupation).
noun_kind(librarian, occupation).
noun_kind(carpenter, occupation).
noun_kind(baker, occupation).
noun_kind(chef, occupation).
noun_kind(pilot, occupation).
noun_kind(dentist, occupation).

workplace(teacher, school).
workplace(nurse, hospital).
workplace(doctor, clinic).
workplace(librarian, library).
workplace(carpenter, workshop).
workplace(baker, bakery).
workplace(chef, kitchen).
workplace(pilot, cockpit).
workplace(dentist, clinic).

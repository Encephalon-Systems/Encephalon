% Representative examples.
:- multifile(common_name/2).
:- multifile(noun_kind/2).

common_name(hospital, 'Hospital').
common_name(museum, 'Museum').
common_name(theater, 'Theater').
common_name(hotel, 'Hotel').
common_name(courthouse, 'Courthouse').
common_name(house, 'House').
common_name(factory, 'Factory').
common_name(university, 'University').

noun_kind(hospital, building).
noun_kind(museum, building).
noun_kind(theater, building).
noun_kind(hotel, building).
noun_kind(courthouse, building).
noun_kind(house, building).
noun_kind(factory, building).
noun_kind(university, building).

building_room(hospital, operating_room).
building_room(museum, gallery).
building_room(theater, auditorium).
building_room(hotel, lobby).
building_room(courthouse, courtroom).
building_room(house, bedroom).
building_room(factory, workshop).
building_room(university, lecture_hall).

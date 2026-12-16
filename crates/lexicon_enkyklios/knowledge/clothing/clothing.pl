% Representative examples.
:- multifile(common_name/2).
:- multifile(noun_kind/2).
:- multifile(made_of/2).

common_name(scarf, 'Scarf').
common_name(glove, 'Glove').
common_name(hat, 'Hat').
common_name(sock, 'Sock').
common_name(shirt, 'Shirt').
common_name(skirt, 'Skirt').
common_name(sweater, 'Sweater').
common_name(mitten, 'Mitten').

noun_kind(scarf, garment).
noun_kind(glove, garment).
noun_kind(hat, garment).
noun_kind(sock, garment).
noun_kind(shirt, garment).
noun_kind(skirt, garment).
noun_kind(sweater, garment).
noun_kind(mitten, garment).

made_of(scarf, wool).
made_of(glove, leather).
made_of(hat, felt).
made_of(sock, cotton).
made_of(shirt, linen).
made_of(skirt, cotton).
made_of(sweater, wool).
made_of(mitten, wool).

covers_region(scarf, neck).
covers_region(glove, hand).
covers_region(hat, head).
covers_region(sock, foot).
covers_region(shirt, torso).
covers_region(skirt, lower_body).
covers_region(sweater, upper_body).
covers_region(mitten, hand).

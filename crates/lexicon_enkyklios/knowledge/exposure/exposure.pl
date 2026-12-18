% Typical vulnerabilities and possible protection, never observed outcomes.
:- multifile(vulnerable_to/2).
:- multifile(protection_from/2).
:- multifile(noun_kind/2).

vulnerable_to(ice_cream, heat).
vulnerable_to(ice_cube, heat).
vulnerable_to(popsicle, heat).
vulnerable_to(chocolate, heat).
vulnerable_to(butter, heat).
vulnerable_to(notebook, rain).
vulnerable_to(book, rain).
vulnerable_to(newspaper, rain).
vulnerable_to(cardboard_box, rain).
vulnerable_to(paper_bag, rain).

protection_from(cooler, heat).
protection_from(insulated_bag, heat).
protection_from(waterproof_bag, rain).
protection_from(dry_bag, rain).

noun_kind(cooler, container).
noun_kind(insulated_bag, container).
noun_kind(waterproof_bag, container).
noun_kind(dry_bag, container).

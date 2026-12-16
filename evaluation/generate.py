"""Generate reproducible prompts and reference answers without importing Lexi."""
from pathlib import Path
from collections import Counter

names = "Anna Ben Cara David Ella Finn Grace Henry Iris James Kate Leo Mia Noah Oscar Paul Quinn Rita Sam Tom Uma Vera Will Zoe Amy Bob Chloe Dan Eve Fred Gina Hugo Jack Jane Kim Luke Max Nina Owen Rose Sara Theo Ava Ethan Emma Alex Maya Ryan Alice John".split()
things = "book pen scarf coin hat bag map key ball ring cup toy pencil sock shirt jacket kite rope plate bike lamp camera blanket spoon fork cup cake box notebook watch letter brush glove coat shoe shoe bottle apple basket dress clock knife flute mirror chair desk drum vase mat guitar".split()
places = "drawer box closet garage kitchen garden basket bedroom cupboard attic".split()
verbs = "walk sing dance swim climb read draw write sleep jump".split()
groups = "teachers nurses pilots drivers farmers bakers doctors students painters singers".split()
items = "marbles apples pencils shells stickers coins cards oranges stamps books".split()
rows = []
def case(group, family, target, *turns, held=False):
    rows.append(["eval" if held else "dev", group, family, target, *turns])

for i, a in enumerate(names):
    b,c = names[(i+7)%50],names[(i+23)%50]
    x,y = things[i],things[(i+11)%50]
    p,r = places[i%10],places[(i+3)%10]
    v=verbs[i%10]
    group=groups[i%10]
    prefix="an" if x[0] in "aeiou" else "a"
    obj=f"{prefix} {x}"
    g="grammar"
    case(g,"modal","valid",f"{a} can {v}.")
    case(g,"modal_past","error",f"{a} can was happy.")
    case(g,"agreement","valid",f"{a} is happy.")
    case(g,"bad_agreement","error",f"{a} are happy.")
    case(g,"negative","valid",f"{a} does not {v}.")
    case(g,"plural","valid",f"{a} and {b} are friends.")
    case(g,"bad_aux","error",f"{a} does not is tired.")
    case(g,"question","valid",f"Can {a} {v}?")
    case(g,"infinitive","valid",f"{a} wants to {v}.",held=True)
    case(g,"bad_infinitive","error",f"{a} wants to was happy.",held=True)
    g="reading"
    case(g,"placement",p,f"{a} put {obj} in the {p}.","Where is it?")
    case(g,"passive",b,f"The {x} was given to {b} by {a}.",f"Who has the {x}?")
    case(g,"indirect",p,f"{a} placed {obj} in the {p}.",f"Can you tell me where the {x} is?")
    case(g,"handoff",c,f"{a} gave {b} {obj}.",f"{b} gave it to {c}.","Who has it?")
    case(g,"earlier",p,f"{a} put {obj} in the {p}.",f"{a} placed it in the {r}.","Where was it before that?")
    case(g,"passive_place",p,f"The {x} was placed in the {p} by {a}.",f"Where is the {x} now?",held=True)
    g="reasoning"
    case(g,"universal","^yes",f"All {group} wear hats.",f"{a} is a {group[:-1]}.",f"Does {a} wear a hat?")
    case(g,"negative_rule","^no",f"No {group} wear hats.",f"{a} is a {group[:-1]}.",f"Does {a} wear a hat?")
    case(g,"conditional","^yes",f"If {a} is ready, then {b} is happy.",f"{a} is ready.",f"Is {b} happy?")
    case(g,"converse","?unknown",f"If {a} is ready, then {b} is happy.",f"{b} is happy.",f"Is {a} ready?")
    case(g,"chain","^yes",f"If {a} is ready, then {b} is happy.",f"If {b} is happy, then {c} is calm.",f"{a} is ready.",f"Is {c} calm?")
    case(g,"conflict","conflict",f"If {a} is awake, then {b} is tired.",f"{a} is awake.",f"{b} is not tired.",f"Is {b} tired?",held=True)
    g="conversation"
    case(g,"hello",a,f"Hello! My name is {a}.","What's my name?")
    case(g,"aside",p,f"{a} placed {obj} in the {p}.","By the way, what is 6 times 7?","Where is it?")
    other = "hat" if x == "toy" else "toy"
    case(g, "return", p, f"{a} put {obj} in the {p}.",
         f"{b} put a {other} in the {r}.", f"Back to the {x}.", "Where is it?")
    case(g,"polite",b,f"{a} gave {b} {obj}.","Could you tell me who has it?")
    case(g,"explanation",a,f"{a} placed {obj} in the {p}.","Where is it?","How do you know?")
    case(g,"interrupt",p,f"{a} placed {obj} in the {p}.","Quick question, what is 9 plus 3?","Where is it now?",held=True)
    g="memory"
    case(g,"renamed",b,f"I'm {a}.",f"Actually, my name is {b}.","What is my name?")
    case(g,"story",p,f"{a} put {obj} in the {p}.",f"Imagine {a} put {obj} in the {r}.","End story.","Where is it?")
    case(g,"forget","?unknown",f"I'm {a}.","Clear this conversation.","What's my name?")
    case(g,"replace",r,f"{a} placed {obj} in the {p}.",f"{a} moved it to the {r}.",f"Where is the {x}?")
    g="temporal"
    n=i+3
    case(g,"schedule",f"in {n} days",f"My lesson is in {n} days.","How long until my lesson?")
    case(g,"earlier",f"in {n-1} days",f"My trip is in {n} days.","Move my trip one day earlier.","When is my trip?")
    case(g,"later",f"in {n+7} days",f"My exam is in {n} days.","Move my exam one week later.","When is my exam?")
    case(g,"cancel","don't have anything noted",f"Remind me to call {a} tomorrow.",f"Cancel my reminder to call {a}.","What do I have tomorrow?",held=True)
    g="arithmetic"
    case(g,"product",str(n*4),f"I have {n} bags with 4 {items[i%10]} in each bag. How many {items[i%10]} do I have?")
    case(g,"difference",str(n-2),f"{a} had {n} marbles. {a} lost 2 marbles. How many marbles does {a} have?",held=True)
    g="ambiguity"
    case(g,"referent",a+"&"+b+"&?",f"{a} gave {b} {obj}.","They placed it in the box.")
    case(g,"clarified",p,f"{a} gave {b} {obj}.",f"They placed it in the {p}.",f"{b}.","Where is it?",held=True)
assert len(rows)==len({tuple(row[4:]) for row in rows})==2000
assert Counter(row[0] for row in rows)=={"dev":1600,"eval":400}
Path(__file__).with_name("cases.tsv").write_text("".join("\t".join(row)+"\n" for row in rows))

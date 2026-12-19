# Lexi development roadmap

The numbered order reflects the proposed development cycle. The first two work together.

1. **Lexicon Disciplina** — Learn unfamiliar nouns, definitions and relationships through dialogue. Ask about gaps, flag conflicts, reason from lessons and propose Prolog entries for review.
2. **Lexicon Memoria** — Preserve provenance and correction history, consolidate memories into summaries, resume unfinished discussions, consider confidence, support selective forgetting and separate personal, fictional and general knowledge.
3. **Lexicon Cosmos** — Distinguish identical objects automatically, track quantities and physical changes, navigate connected locations, model relationships and beliefs, and reason about hypothetical actions.
4. **Lexicon Enkyklios** — Add noun and relationship packs for materials, buildings, geography, ecology, occupations, household items, education, music, weather, anatomy, clothing and infrastructure. Keep question patterns in Rust.
5. **Independent evaluation** — Assess bAbI, SQuAD, CoQA, CommonsenseQA, GSM8K and OpenBookQA where licenses permit. Separate first-run results from regression scores.
6. **Lingua** — Improve question rewriting, natural explanations, interpretation ranking and intent recognition. Check responses against symbolic conclusions while keeping the model small.
7. **Efficiency** — Measure startup, memory, CPU use, response latency, model size and energy per conversation before optimizing.

**Grammaticae** supports all stages. Continue improving contextual word senses, nested clauses, informal English, spelling, idioms, active and passive transformations, and implied subjects.

## Progress on steps 3 and 4

- Cosmos counts named objects through nested containers and can explain a single hypothetical move without saving it. See Phase 2 for progress on object identity, physical changes, navigation and beliefs.
- Enkyklios now includes buildings, ecology, clothing and infrastructure alongside expansions to the other eight domains. Try “What room might you find in a museum?”, “What lives in a coral reef?”, “What does a scarf cover?” and “What is the purpose of an aqueduct?” The Rust dialogue tests in `crates/lexi/tests/world_packs.rs` exercise all twelve domains.

## Progress on steps 5 and 6

- The [external QA pilot](evaluation/README.md#external-qa-pilot) covers six datasets. Preserve its baseline separately from retests. Investigate long-passage timeouts before increasing sample sizes.
- Lingua ranks two possible verbs for a follow-up in one inference pass. The symbolic engine binds names and activities, resolves indirect questions across several activity facts, and supplies evidence. Broader intent ranking and explanations remain open.

## Progress on step 7

- Added a [Linux conversation benchmark](evaluation/README.md#conversation-efficiency) and measured on-demand Prolog relation loading. Completed plain and full-screen release measurements. The terminal waits for input while idle and wraps only enough recent entries to cover the viewport and scroll offset. Hardware energy readings remain open because this host lacks a readable package counter.

## Phase 2

The first three steps have initial implementations. [Example conversations](README.md#conversation-and-reasoning) and [regression tests](crates/lexi/tests/phase_two.rs) cover their current scope.

1. **Grammaticae** — Parse shared subjects in simple conditions, alternate clause order, indirect yes/no questions and three idioms (“under the weather”, “on cloud nine”, “in high spirits”). Broader clause nesting and ambiguity resolution remain open.
2. **Logos** — Trace missing evidence and disputed inputs through a chain. Accept explicit “because” explanations for a relevant result during conditional reasoning. Future work includes comparing independent explanations when one chain is disputed.
3. **Cosmos** — Distinguish up to four otherwise identical objects introduced with “another” within the event history. Find shortest routes across up to 64 two-way connections, track door changes and remember explicit observations. Extend physical changes and beliefs beyond doors.
4. **Dialogos** — Sustain longer conversations, clarify ambiguous references and resume earlier topics.
5. **Enkyklios** — Expand science, society and everyday noun packs. Keep question patterns in Rust.
6. **Disciplina** — Learn concepts and apply corrections across examples.
7. **Memoria** — Consolidate long-term memories and recall relevant details selectively.
8. **Chronos** — Reason about relative dates and recurring events.
9. **Lingua** — Improve phrasing and rank interpretations while keeping the model small.
10. **Independent evaluation** — Expand unseen tests and report retests separately.

### First pass on steps 4–6

- **Dialogos** keeps up to eight distinct topics in the session. Ask “What topics have we discussed?” and use “Back to topic 2.” to resume the second most recent one. The numbers change as you revisit topics.
- **Enkyklios** adds laboratory instruments, civic resources and kitchen utensils. Try “What can I use a pipette for?”, “What is a ballot used for?” and “What can I use a ladle for?”
- **Disciplina** compares two taught nouns with “Compare a glim and a zorb.” It reads current descriptions, diets, habitats and purposes from your lessons. An uncertain claim stays uncertain. Missing details appear as unknown when the other lesson has a value.

### First pass on steps 7–9

- **Memoria** searches current lessons by exact diet, habitat or purpose. Try “Which ones eat berries?”, “Which ones live in forests?” or “Which ones are used for cutting paper?” Results mark tentative claims and exclude superseded or forgotten values. Broader memory consolidation remains open.
- **Chronos** answers “When are the next three Thursdays after 2024-02-22?” and “What are the next 2 Mondays?” The first occurrence falls strictly after the reference date, which defaults to today. Use digits for up to 12 occurrences. This calculation leaves the agenda unchanged. Saving recurring appointments remains open.
- **Lingua** ranks two approved follow-ups for a disliked activity in one inference pass using the existing weights. The symbolic engine decides when to ask. Broader intent ranking remains open.

### Step 10 evaluation

The [independent evaluation](evaluation/phase2.md) separates the pilot retest from 144 new questions and records eight conversation checks. Reserve a new sample for future first-run measurements.

## Generalization follow-up

The first [dialogue retest](evaluation/phase2.md#post-evaluation-dialogue-retest) covers the four earlier misses. Residence answers use a capitalized place name within the current session. “Forget where I live” clears that detail. “Push it back” moves a recently scheduled plan later and “bring it forward” moves it earlier. Name the plan after changing topics. Further evaluation should use new conversations and investigate multiple-choice reasoning and arithmetic.

### Reading and arithmetic follow-up

- Multiple-choice questions can use evidence from the passage in the same turn, match instruments to measurements and match tools to their uses. Ambiguous or unsupported options still require clarification or more evidence.
- Short passages can link a named work or institution to an agent and a year. Try “The Atlas was written by Rae Bell in 1942. The Compass was written by Lou Ling in 1961.” Ask “Who wrote the Compass?” and “In what year was it written?”
- Grouped word problems support a single owner, additions, subtractions and a final equal division into whole shares. Try “Lena has 4 boxes of 6 pencils each. She used 3 pencils. She shared the rest equally among 3 friends. How many pencils did each friend get?” Ask “Why?” for the calculation.

The [targeted checks](crates/lexi/tests/options.rs) cover mismatched units, conflicting claims, invalid division and unrelated actors. The Phase 2 external scores remain historical measurements.

### Dialogos conversation milestone

Try this sequence in a single CLI session.

```text
What does a barometer measure?
And a thermometer?
No, I meant a rain gauge.
Where does a beaver shelter?
Back to the barometer, what does it measure?
Hold that thought.
What is a petal part of?
What is the role of it?
End detour.
And a stopwatch?
```

Dialogos keeps the last successful Enkyklios relation for each of eight recent topics and looks up fresh evidence for related questions. “Remind me about the barometer” retrieves that relation. A new topic clears the list.

“Hold that thought” opens one temporary side conversation. “End detour” restores the main discussion, including pending object choices and unfinished lessons. The side conversation uses the session reader without access to saved memory. It supports ordinary single questions and follow-ups. Finish the detour before teaching persistent lessons. “What were my options?” repeats an object, event or word-sense choice and “Never mind” cancels it.

The [conversation tests](crates/lexi/tests/dialogos.rs) exercise explicit returns, corrections, detours and clarification. These are scripted checks. Open-ended topic shifts and implicit references still need independent evaluation.

## Phase 3 — Lexicon Semantica

The [first shared representation](README.md#lexicon-semantica) covers quantified transfers. Event recall and the passage quantity reader consume the same roles. Next, extend the representation to locations, time expressions and evidence provenance, then connect those roles to Cosmos, Chronos and Logos. Keep uncertainty explicit when an actor or recipient is ambiguous.

### Steps 1–3 — ordered actions, elimination and possession

1. **Grammaticae** orders two movement clauses introduced by “before” or “after”. The reader accepts the result only when it can interpret both actions. Supported passive placements and handoffs use the same event reader as active sentences.
2. **Logos** uses elimination when an alternative is explicitly ruled out. “Either A or B” allows both. Adding “but not both” makes the alternatives exclusive. Consequences can feed later conditional rules.
3. **Cosmos** replays Semantica placement and custody changes. A person holding a container also holds its nested contents. This inference stops when the object is removed, and it does not establish ownership.

Try these [conversation checks](crates/lexi/tests/phase_three.rs) in order.

```text
After Maya put the coin in the bag, she gave the bag to Eli.
Who has the coin?
Why?
New topic.
Either Mia is ready or Ben is ready.
If Ben is ready, then Jo is happy.
Mia is not ready.
Is Jo happy?
Why?
```

The ordered scene is temporary. Separate event statements still use the profile's event history. Further work includes richer temporal clauses, reasoning with default rules and exceptions, and tracking individual witnesses to handoffs.

### Steps 4–6 — noun packs, selective recall and learning from examples

4. **Enkyklios** adds 36 noun entries across planetary science, landmarks, historical milestones and workshop tools. Try “What kind of planet is Neptune?”, “Which country is Machu Picchu in?”, “When was the first human spaceflight?” and “What is a wrench used for?” The packs contain Prolog facts. Rust handles questions and follow-ups.
5. **Memoria** groups current claims by value on demand and ranks related lessons by shared confirmed details. Ask “Which lessons are similar to a flen?” Exact definition matching keeps a fictional bird separate from a bird described without the fictional qualifier. This first pass covers the lesson notebook.
6. **Disciplina** uses these groups to suggest a diet, habitat or purpose. At least two other named lessons must have the same definition and agree on the field. Tentative claims cannot supply a vote. Any contrary value blocks a guess. Explicit information about the target takes priority.

Try the [learning checks](crates/lexi/tests/phase_three_learning.rs) in a fresh profile.

```text
A glim is a fictional bird.
It eats seeds.
A zorb is a fictional bird.
It eats seeds.
A flen is a fictional bird.
What might it eat?
Why?
What does it eat?
Actually, a zorb eats moss.
What might a flen eat?
```

Lexi suggests seeds, identifies its examples and still acknowledges that the flen's actual diet is unknown. Correcting the zorb's diet produces disagreement. Derived suggestions stay out of saved claims and proposed Prolog entries.

### Steps 7–9 — place, time and evidence for transfers

7. **Place** — Quantified transfers and amount questions share a suffix parser for simple locations such as “at the park” or “near the school”. The preposition matters. The event location says where the exchange happened, without asserting where the object is now.
8. **Time** — A trailing time such as “yesterday” or “on Monday” can narrow an amount question. Saved events use the existing Chronos calendar anchor. Passage questions match the wording within the story. When both details occur, put the place first.
9. **Evidence** — For a single matching passage transfer, “Why?” uses the supporting sentence. Calculated balances still use the full calculation history.

Try “Maya gave Eli four pears at the park yesterday. Six pears were given to Eli by Maya at the library today. How many pears did Eli receive at the park yesterday?” Then ask “Why?”

### Step 10 — evaluation

The [Phase 3 evaluation](evaluation/phase3.md) checks transfer amounts, supporting evidence, ambiguity and missing information in conversation and passage reading. Keep these cases in the regression suite and use fresh examples for future first-run measurements.

## Phase 4 — contextual understanding

### Steps 1 and 3 — equivalent transfers and clause order

1. **Semantica** treats “Tom borrowed three books from Sarah” as a loan from Sarah to Tom. “Sarah gifted Tom five books” is a separate gift. Ask “How many books did Tom borrow?” to isolate the loan. A receipt question can match both events and require clarification. These rules cover named participants and explicit counts.
3. **Grammaticae** recognizes introductory reasons on supported transfers, as in “Because he needed them, Tom borrowed three books from Sarah.” Try “Any idea how many books Tom borrowed from Sarah?” For two supported movement clauses, “Maya put the coin in the bag before she gave Eli the bag” uses the same timeline as “Maya gave Eli the bag after Maya put the coin in the bag.”

See the [conversation tests](crates/lexi/tests/semantica.rs).

### Steps 2, 4 and 5 — interrupted conversations and hypothetical reasoning

2. **Dialogos** keeps up to four temporary named threads alongside the main conversation. Say “Switch to thread packing” to create or reopen one. “List threads” shows the names. “Switch to thread main” parks the current thread. “Close thread” discards the active side thread and returns to main. Named threads use the temporary conversation handler and expire on clearing the conversation or exiting.
4. **Logos** can evaluate one or two explicit assumptions against an existing rule exercise. After “If Alice is ready and Beth is calm, then Carl is happy”, ask “If Alice is ready and Beth is calm, would Carl be happy?” Then ask “Is Carl happy?” The first answer explains the hypothetical proof. The second still requires actual evidence.
5. **Cosmos** answers “Would the coin move if I moved the bag?” using current placements. A coin inside a case inside the bag travels with it. “Why?” traces both placements. Without a containment chain the answer is uncertain.

The [combined dialogue test](crates/lexi/tests/dialogos.rs) switches between these examples and resumes a question in main.

### Steps 6–10 — time, lesson boundaries, exceptions and follow-ups

6. **Chronos** answers “How long from 08:45 to 10:20?” and “How much do 08:45 to 10:20 and 09:50 to 11:30 overlap?” Use same-day 24-hour times. Touching endpoints share zero minutes.
7. **Memoria** separates explicitly fictional lessons from other personal lessons by current description. “List fictional lessons” and “List other lessons” omit tentative definitions. “Where did you learn about a nellik?” quotes the teaching turn. Personal lessons stay separate from general knowledge, and hypothetical branches remain temporary.
8. **Disciplina** summarizes diet, habitat and purpose patterns for matching descriptions. Ask “What is the diet pattern for a nellik?” A pattern needs at least two confirmed examples and a strict majority. Lexi names exceptions and recomputes after corrections. The existing stricter rule for predicting a missing trait still requires agreement.
9. **Lingua** ranks “enjoy” and “like” for shared activity questions. Rust supplies the participant and activity, including “Eli and I tried swimming.” The shipped weights are unchanged.
10. **Evaluation** records the [first run and regression results](evaluation/phase4.md). These checks cover specific forms of English.

## Phase 5 — generalization and cognitive integration

### Steps 1–3 — tracking a collection through multiple actions

1. **Semantica** represents a stated count or a fraction of the original collection. “Half”, “a third” and “one quarter” have numeric meanings independent of the item.
2. **Grammaticae** links “to Tom, who ate two” and “to Tom. Tom ate two” to the same recipient. A follow-up such as “How many are left?” can omit the unit in this single-collection exercise.
3. **Logos** checks availability and exact division, then accounts for the amount retained, the amount consumed and the two equal shares. This reader answers about the original collection only. It does not assume anything about unrelated possessions.

Try “Sarah had twelve apples. She gave half to Tom, who ate two and shared the remainder equally with Alice. How many apples does everyone have?” Follow with “Why?” or “How many apples has Sarah got?”

This first pass covers whole items and a two-person final split. Broader analogies and causal reasoning remain open.

### Steps 4–6 — practical follow-ups and object permanence

4. **Dialogos** asks about protection after a supported exposure statement. “Why do you ask?” and “Ask me again” keep the question open. “Actually, yes” can revise a reply. Changing topics drops the scenario. These estimates stay out of saved events.
5. **Enkyklios** links ten everyday objects to heat or rain and four containers to the exposure they can reduce. Try “What is ice cream vulnerable to?” and “What does a dry bag protect against?” The exposure pack stores noun relationships. Rust handles the conversation.
6. **Cosmos** distinguishes possible effects, increased risk after prolonged exposure, and possible protection. This is a qualitative estimate. It does not measure temperature or establish an actual change. For tracked objects, “Is the coin still in the bag?” follows nested placements through a move and checks for subsequent removal.

Try the [dialogue tests](crates/lexi/tests/phase_five.rs) with “I left my ice cream outside in the sun for an hour.” Then ask “Why do you ask?”, answer “No”, and correct it with “Actually, yes.”

### Steps 7–9 — recalling episodes, comparing plans and continuing lessons

7. **Memoria** searches saved event summaries with “Find events about Sarah” or “Recall the event about Tom and apples”. All keywords must occur in one event. The shortest span containing them ranks first. Ties prompt for a choice. “List unfinished lessons” orders open lessons by latest saved claim, then name. “Resume lesson about a flen” restores the subject and reconstructs the next question from current claims after a restart. Named side conversations remain temporary.
8. **Chronos** compares scheduled dates with “How many days between my exam and my rehearsal?” and counts weekdays with “How many Mondays before my exam?” The latter excludes today and the planned date. Both queries read the current agenda and reflect changes immediately.
9. **Disciplina** answers “What else do you need to know?” during a lesson. It asks for the next missing property and can suggest a possible answer when two or more confirmed examples with the same definition agree. Ask “Why?” for the evidence. An explicit answer can differ from the suggestion without requiring a correction.

The [restart test](crates/lexi/tests/phase_five.rs) checks all three using a saved profile. No transcript or additional profile fields are required.

### Steps 10–12 — phrasing, integration and evaluation

10. **Lingua** ranks two complete endings to a shared-activity question using summed log probabilities. Rust preserves the name and activity, and supplies a fallback. Try “Lina and I went out rowing.” No weights changed.
11. **Integration** combines a remembered deadline, weekday recurrence and clock arithmetic. After “My exam is in 15 days”, ask “How many minutes will I spend rowing from 08:40 to 09:15 every Tuesday before my exam?” Ask “Why?” for the calculation. A second path connects clock intervals to the exposure dialogue. For “I left my chocolate in the sun from 09:45 to 11:00”, the reader treats at least 60 minutes as prolonged exposure for its qualitative estimate. This heuristic cannot determine the actual condition.
12. **Evaluation** covers a scripted 25-turn dialogue, 144 external questions and nine authored reading questions. See [results and limitations](evaluation/phase5.md). General reading comprehension remains open.

## Phase 6 — reading comprehension

### Steps 1–4 — passage evidence and perspectives

1. **Semantica** stores ordered placements, descriptive properties and shared resources with sentence references in a passage-local graph. The reader accepts up to 64 sentences within the existing passage size limit.
2. **Grammaticae** separates the main movement from an introductory “While” clause, normalizes movement verbs and resolves simple subject pronouns. The graph reader declines ambiguous same-gender actors and unsupported movements.
3. **Logos** checks that a property identifies one entity. Lexi combines that evidence with the entity's containment path. Try “The token was blue. Mia slid the token into a pouch. She placed the pouch in the suitcase. Leo carried the suitcase to the station. Where is the blue token?” Then ask “Why?”
4. **Cosmos** replays the same placements for the narrator and for a participant, excluding moves missed during explicit absence or in a supported hypothetical question. A character returning does not automatically learn the new position. The reader assumes other moves were observed. It does not infer inattention from a simultaneous activity.

The [integration tests](crates/lexi/tests/phase_six.rs) check nested movement, evidence, pronouns, shared resources and missed observations. On the [Phase 5 reading set](evaluation/phase5_reading.tsv), the development retest reached 5/9, up from 1/9. The experiment's purpose and all three sales questions remain unresolved. These passages informed development, so the result cannot estimate performance on unfamiliar text.

### Steps 5–12 — connected knowledge, calculations and saved discussions

5. **Enkyklios** adds environmental factors, growth resources and group references. Rust interprets the question. The Prolog packs hold the noun relationships.
6. **Arithmetica** checks whole-number sales, expenses, exact percentages and fractions. Try “What is 15% of 80?” or “What is 3/4 of 36?” The first sales reader expects two named weekdays, one unit price and an expense followed by a donation. It supports whole dollars. General equations, decimal money and arbitrary word problems remain open.
7. **Dialogos** accepts “Continue passage: Sam carried the bag to the theater.” after a supported passage. The reader reinterprets the combined text. In a sales passage, “How much?” asks for clarification and “Before expenses?” selects gross sales.
8. **Memoria** can keep four explicitly saved named threads. “Switch to thread fair” starts or restores one. “Save thread” copies its current passage text, topic, events, conversational checkpoint and agenda into the profile. Save the profile normally to persist changes on disk. Repeat “Save thread” to refresh a snapshot. “List saved threads” lists the stored names. Closing a thread or clearing the active conversation leaves snapshots intact. “Forget saved thread fair” removes that snapshot, leaving any open session intact. Profiles with snapshots use version 6 and require a supporting reader. Earlier profiles remain readable.
9. **Disciplina** accepts an explicit short teaching passage. Try “Learn this: A foppet is a fictional bird. It eats fruit. It lives in caves.” A definition and one to three supported details are validated together. Unsupported or conflicting clauses prevent the entire update.
10. **Lingua** ranks wording for a two-part sales summary and clarification through the existing phrase selector. Try “Summarize the sale.” Rust supplies the amounts and preserves both readings when the question is ambiguous.
11. **Integration** joins shared conditions in a passage with contrasting Prolog environment levels to suggest a possible experimental factor. The sales reader connects noun references, checked arithmetic and follow-up explanations.
12. **Evaluation** records [fresh results and retests](evaluation/phase6.md). The 9/9 development retest did not generalize to new passages.

## Phase 7 — Generalizing passage questions

1. **Movement and reference**. Grammaticae recognizes more ways to put an object inside another or carry it somewhere. The reader follows nested locations after a named person goes home. It checks transport evidence before answering “Who took …?” Unsupported events still disable location replay.
2. **Daily sales**. Two weekdays and a unit price suffice for counts and gross revenue. Lexi compares the days in either order, corrects reversed assumptions and explains the difference. Donation answers require an explicit expense and donation. Money remains limited to whole dollars.

The [Phase 6 diagnostic](evaluation/phase6_reading.tsv) improved from 3/9 to 6/9. The three weather questions remain open. The [new authored cases](evaluation/phase7_reading.tsv) scored 4/6 before adding “end up” and “difference in revenue” phrasing. The retest scored 6/6. These cases now serve as regression tests. Future evaluations should use unseen stories.

Next, connect time expressions to observed events, track contrasting descriptions of similar objects and distinguish observations from possible causes.

### Steps 3–6 — Timed observations and transfer tests

3. **Time**. Lexi distinguishes when people placed two containers from when they observed a difference. “By dusk” gives a deadline, so Lexi retains “by” in its answer.
4. **Object descriptions**. In supported four-sentence passages, Lexi links “one” and “the other” to distinct conditions. It can answer the inverse comparison when exactly two containers are described.
5. **Possible causes**. For less water in a sunny container than a shaded one, Enkyklios supplies the water–evaporation relationship. Rust checks the comparison and qualifies the inference. Initial water levels and other possible causes may be unknown.
6. **Evaluation**. The Phase 6 retest reached 9/9. The [observation questions](evaluation/phase7_observations.tsv) scored 6/8 initially and 8/8 after adding two question forms. A separate [transfer check](evaluation/phase7_transfer.tsv) scored 5/10 on its first run. Lexi answered both movement questions, both sales questions and the planting date. It missed the three cup questions, the taller plant and the pot count. These are small authored checks, insufficient to establish a reading grade.

To repeat the transfer check, build the release example and run each story with a clean conversation. Compare replies in order with the fourth column.

```sh
cargo build --release --locked -p lexi --example external_qa
cut -f2,3 evaluation/phase7_transfer.tsv | target/release/examples/external_qa | grep '^QA'
```

### Phase 7 follow-up — Paired descriptions

The transfer check moved from 5/10 to 10/10 after supporting indefinite articles and matching plants to two distinct container locations. These questions now run as regression tests. The reader can reverse a stated comparison and recover a planting date or container count from the setup.

The [follow-up check](evaluation/phase7_followup.tsv) scored 4/9 on first use and 7/9 after using the explicit singular in “one glass” to disambiguate “glasses”. The tree story still needs direct counting and comparison without containers. These scores were recorded before integrating the conversation fixes.

### Phase 7 — Direct counts and seasonal observations

The reader now distinguishes “planted two trees” from “planted beans in two pots”. It can recover a weekday before or after the planting event, resolve “one” and “the other” to distinct locations and reverse a comparison by a stated season. The follow-up retest improved from 7/9 to 9/9.

The [fresh planting check](evaluation/phase7_planting.tsv) scored 6/9 on first use with independent conversations. The oak and flower stories passed. All three shrub questions failed on a story combining “Last Tuesday”, “a pair of shrubs” and two location clauses in one sentence. Those constructions remain open.

### Phase 7 — Coordinated descriptions

The planting retest reached 9/9. The reader recognizes “a pair of” in supported planting and container stories and retains “last Tuesday” without inventing a calendar date. It accepts descriptions joined by “and the other” and keeps the original wording for evidence.

The [paired descriptions check](evaluation/phase7_pairs.tsv) scored 6/9 on first use. The fern story omitted the repeated verb in “one grew by the porch and the other near the pond”. Allowing a shared verb within that sentence brought the development retest to 9/9. Both sets are now regression tests. Generalization beyond these story structures remains unmeasured.

### Phase 7 — Connected clauses, references and inference

1. Grammaticae splits supported coordinated actions and relative clauses into events. The reader keeps the reason and time with the event they modify. It accepts active transfers and a passive form such as “The painting that Julia finished last week was given to Leo by Anna.”
2. Semantica tracks candidate people within a passage. The reader follows one object through several handoffs, qualifies a likely subject in a reason clause and asks who a pronoun refers to when several possible senders remain. It does not yet incorporate a free-form clarification into the chain.
3. Logos verifies that each subsequent sender received the item and returns the supporting steps. A missing link is reported alongside the last explicit recipient. The existing causal graph also accepts joined clauses when each states a causal relationship.

Try “Yesterday, Sarah gave Tom the book that her brother had bought because he knew Tom enjoyed reading.” Ask “Who bought the book?”, “Who received it?”, “Why was it purchased?”, “When was it given away?” and “Who does he refer to?” The reading of “he” is a likely interpretation.

The [fresh authored check](evaluation/phase7_clauses.tsv) scored 8/10 initially and 10/10 after adding the passive form. All ten questions are now regression cases. These checks cover a small set of English constructions. The handoff reader expects a single item, simple names and events in narrative order. Arbitrary embedded clauses and multiple competing items remain open.

### Phase 7 — Story time, clarification and everyday nouns

4. **Chronos** follows weekday anchors across handoffs. “On Saturday” followed by “Two days later” and “The next day” yields Monday and Tuesday. A weekday alone does not establish an absolute date. Ask “When did Rosa receive the key?” or “Who received it before Leo?” The latter follows a continuous transfer chain in narrative order.
5. **Dialogue** resumes a pending handoff question after a name or “I meant Mia.” A matching name must already appear in the passage. The resolved name replaces the pronoun in the active story. This handles a single ambiguous sender at a time. General free-form corrections remain open.
6. **Enkyklios** adds eight school supplies and eight outdoor items. Prolog stores noun categories and conventional uses. The existing Rust questions include “What is a stapler used for?” and “What can I use a highlighter for?”

The [seven conversation probes](evaluation/phase7_timeline.tsv) contain tab-separated turns only. Run the release example with `target/release/examples/external_qa < evaluation/phase7_timeline.tsv`. Expected replies in order mention Thursday, Alice, Ben, Friday, marking important text, hands-free lighting and Wednesday. The first run answered 6/7. “After two days” was the missing construction and is now a regression test. The retest scored 7/7.

### Phase 7 — Lessons, wording, saved questions and evaluation

7. **Disciplina** accepts a compact explicit lesson such as “Learn this: A divlet is a fictional bird that eats berries and lives in forests.” The definition and details are checked together. Repeated fields, conflicts and unsupported clauses can prevent the entire update. Use “Resume lesson” after loading the profile to revisit the most recent lesson.
8. **Lingua** ranks whether to join two statements in a lesson summary. The notebook supplies the facts and uncertainty. Try “Tell me about a divlet”, “Say that another way” and “Where does it live?” No model retraining is required.
9. **Memoria** preserves an unanswered handoff clarification in an explicitly saved named thread. Switch to a thread, read a story, ask a question and say “Save thread” when Lexi asks who a pronoun refers to. Save the profile as usual. Restoring the thread repeats the prompt. Answer with a name and save the thread again to retain the resolution. Profiles with pending questions use version 7. Existing versions remain readable. Thread snapshots without pending questions still use version 6.
10. **Independent evaluation** found a substantial comprehension gap. Lexi declined all 15 single-answer questions on two released Grade 5 passages. See [methods, results and reproduction](evaluation/phase7.md). The 85% goal remains open.

The next reading work should connect answer choices to evidence across paragraphs and distinguish direct statements from inferences. Use new passages for an independent retest.

## Phase 8 — Generalized language understanding

1. **Grammaticae** recognizes first-person plans with contrast clauses and reasons in either order. “Ride my bike” and “go cycling” can refer to the same activity. Extra qualifiers such as destinations stay attached.
2. **Dialogos** tracks two plans and up to four recently named people in the session. For a question such as “What does she like?” Lexi asks for a name when multiple candidates match. An answer can resume that question.
3. **Logos** checks for plausible obstacles involving weather, travel and power loss. “I was going to ride my bike, but it started pouring” invites confirmation. Without confirmation Lexi labels the cause as possible. A different plan, such as baking bread, gets no rain inference.
4. **Semantica** recognizes an unfamiliar noun with a proposed category or purpose. “I found a glimlet, a kind of bird” offers a definition to confirm. “I used a trelpin to mend a sail” asks for its category. Only confirmed categories enter the knowledge graph through the normal learning path.

Run `cargo test --release --locked -p lexi --test phase_eight`. These scripted dialogues cover specific forms and ambiguity controls. They do not establish independent reading proficiency.

5. **Disciplina** quotes up to two related sentences from a passage of 2–256 sentences. Start with “Read passage: A drought hit the valley. Farmers built a reservoir in the valley.” Add “Continue passage: The reservoir supplied water to the farms.” Ask “Summarize the passage” and “Why?” for the source sentence numbers. “Show evidence for the reservoir” returns up to three matching sentences. Matching words alone do not prove a claim.
6. **Lingua** ranks Disciplina, Logos, Dialogos and general dialogue with a trained selector. Try `:lingua route Resume my plan`. See [training and limits](experiments/lingua/README.md#selecting-engines).
7. **Dialogos** keeps one pending plan and one pending definition within a session. After a digression, “Resume the question” repeats a prompt. If both are waiting, choose “Resume my plan” or “Resume the definition”. “Cancel the definition” drops an unsaved proposal. A stray “yes” after a digression cannot approve it.
8. **Logos** distinguishes possible and confirmed explanations. When two plans compete, “What got in the way?” asks which one you mean. Answer “the earlier one”, “the latter” or name the action. Unrelated sentences and failed evidence searches prompt a narrower request.

9. **Memoria** can review saved facts and resolve directly opposed statements. “Review memory” presents the first conflicting pair. Reply “keep the first”, “keep the second” or “keep both”. “Consolidate memory” merges exact duplicates, preferring higher confidence and then newer records. User choices update the concept graph and survive profile saves.
10. **Independent evaluation** found 30 abstentions on fresh Grade 4 and Grade 6 English items and another 15 on the Grade 5 retest. See [methods and results](evaluation/phase8.md). The reading target remains open.

## Phase 9 — Reading comprehension and generalization

[Lexicon Hermeneia](crates/lexicon_hermeneia/src/lib.rs) coordinates the first four steps. It runs when the existing solver cannot match an option and the question has a passage. No model weights or Prolog packs changed.

1. **Semantica** links repeated terms to earlier sentences and records the source of resolved subject pronouns. A relative clause can connect two propositions, as in “Elena carried the box. The box contained the tools.”
2. **Grammaticae** normalizes inflections, supported passives and simple negation. A direct thesaurus substitution requires matching context and a shared part of speech. Subject order matters.
3. **Hermeneia** compares each option with the text. Ask “Why?” for sentence references. A sentence sharing content words with the question and a choice can be shown as inconclusive.
4. **Logos** separates supported, contradicted, conflicting and unknown choices. One unopposed witness is required. A false-statement question requires explicit counterevidence. Eliminating a distractor cannot prove the remaining choice.

See the [retest and limits](evaluation/phase9.md). Steps 5–8 extend this work.

5. **Dialogos** connects a stated goal with the same person's next action. For “Read passage: Elena wanted to protect the flowers. She built a fence.” ask “Why did Elena build a fence?” A possible motive is qualified and “Why?” shows both sentences.
6. **Disciplina** selects a topic sentence with at least two supporting details, declining ties. Theme patterns cover persistence after a setback and working together on the same task.
7. **Semantica** checks adjacent restatements for a word introduced at the end of a sentence. “Read passage: Mila carried a zindle. It was a small wooden flute.” supports “What does zindle mean?” This interpretation stays local to the passage.
8. **Lingua** has a [trained evidence ranker](experiments/lingua/README.md#ranking-passage-evidence). It orders candidate quotations without changing symbolic verdicts.

Use the explicit “Read passage:” prefix for these open questions. Multiple-choice interpretation also accepts an existing passage.

9. **Logos** explains the evidence behind a passage choice when asked “How sure are you?” It reports smoothed practice results for direct, linked and contextual answers. Abstentions get an explanation without a percentage.
10. **Independent reading assessment** recorded 47 abstentions on 47 previously unused released questions. See [methods and results](evaluation/phase9.md). General reading comprehension remains open.

## Phase 10 — Comprehension and inference

Steps 1–5 are implemented for selected multiple-choice reading questions.
See [examples, limits and retest](evaluation/phase10.md).

1. **Logos** compares evidence points and requires a minimum lead.
2. **Semantica** aligns ordered paraphrases with up to two substitutions.
3. **Hermeneia** eliminates contradicted choices and explains the ranking.
4. **Logos** follows explicit class memberships and universal rules to unstated conclusions.
5. **Disciplina** gathers distinct observations from numbered paragraphs for summaries of change over time.

6. **Dialogos** recognizes additional goal statements and combines distinct emotional cues for the same character.
7. **Hermeneia** interprets explicit similes and accepts paraphrases of supported story lessons.
8. **Lingua** supplies a learned pairwise preference score over symbolic evidence. See [examples and limits](evaluation/phase10.md).

9. **Logos** reports smoothed practice rates for five additional evidence classes. Interactive replies qualify inferences and keep abstentions unscored.
10. **Assessment** recorded one correct choice and 20 declines on a separate Grade 10 release. See [methods and limitations](evaluation/phase10.md).

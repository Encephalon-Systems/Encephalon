// src/lexicon/thesaurus/concrete.rs - Real definitions for concrete, factual
// everyday nouns (animals, body parts, food, family, clothing, colors, shapes,
// weather). These words are in the engine's semantic-field map but previously
// fell back to a generic gloss ("an animal"); a real one-line definition is the
// genuine dictionary value-add. Synonyms/antonyms are given only where real.

use super::noun;
use super::WordSense;

pub(super) fn entries() -> Vec<(&'static str, WordSense)> {
    let mut v = Vec::new();
    v.extend(animals());
    v.extend(body_parts());
    v.extend(food());
    v.extend(family());
    v.extend(clothing());
    v.extend(colors());
    v.extend(shapes());
    v.extend(weather());
    v.extend(celestial());
    v.extend(landscape());
    v.extend(natural_events());
    v.extend(materials());
    v.extend(abstractions());
    v.extend(objects());
    v.extend(vehicles());
    v.extend(expression());
    v
}

fn animals() -> Vec<(&'static str, WordSense)> {
    vec![
        ("lion", noun("a large wild cat of Africa and Asia, the male having a mane", &["big cat"], &[])),
        ("tiger", noun("a large striped wild cat native to Asia", &["big cat"], &[])),
        ("leopard", noun("a large spotted wild cat of Africa and Asia", &["big cat"], &[])),
        ("cheetah", noun("a large spotted cat known as the fastest land animal", &[], &[])),
        ("elephant", noun("a very large mammal with a trunk and tusks", &[], &[])),
        ("bear", noun("a large heavy mammal with thick fur and a short tail", &[], &[])),
        ("wolf", noun("a wild carnivorous mammal of the dog family", &[], &[])),
        ("fox", noun("a wild animal of the dog family with a pointed muzzle and bushy tail", &[], &[])),
        ("deer", noun("a hoofed grazing mammal, the male usually bearing antlers", &[], &[])),
        ("rabbit", noun("a small burrowing mammal with long ears", &["bunny"], &[])),
        ("mouse", noun("a small rodent with a pointed snout and long tail", &[], &[])),
        ("rat", noun("a rodent resembling a large mouse", &[], &[])),
        ("squirrel", noun("a small tree-dwelling rodent with a bushy tail", &[], &[])),
        ("hedgehog", noun("a small spiny insect-eating mammal", &[], &[])),
        ("monkey", noun("a small to medium-sized primate, typically with a tail", &[], &[])),
        ("gorilla", noun("a powerfully built great ape of central Africa", &[], &[])),
        ("ape", noun("a large tailless primate such as a gorilla or chimpanzee", &[], &[])),
        ("kangaroo", noun("a large Australian marsupial that hops on its hind legs", &[], &[])),
        ("koala", noun("a tree-dwelling Australian marsupial that eats eucalyptus leaves", &[], &[])),
        ("camel", noun("a large desert mammal with one or two humps", &[], &[])),
        ("donkey", noun("a domesticated hoofed mammal of the horse family", &["ass"], &[])),
        ("goat", noun("a hardy domesticated mammal with horns", &[], &[])),
        ("sheep", noun("a domesticated mammal raised for wool and meat", &[], &[])),
        ("pig", noun("a domesticated mammal with a flat snout, kept for meat", &["hog", "swine"], &[])),
        ("cow", noun("a fully grown female of cattle, kept for milk or meat", &[], &[])),
        ("otter", noun("a fish-eating mammal with webbed feet and dense fur", &[], &[])),
        ("seal", noun("a sea mammal with flippers that lives partly on land", &[], &[])),
        ("whale", noun("a marine mammal that breathes through a blowhole, often very large", &[], &[])),
        ("dolphin", noun("a small intelligent whale with a long beak", &[], &[])),
        ("panda", noun("a large black-and-white bear native to China", &[], &[])),
        ("zebra", noun("an African wild horse with black-and-white stripes", &[], &[])),
        ("giraffe", noun("a tall African mammal with a very long neck", &[], &[])),
        ("hippo", noun("a large thick-skinned African river mammal", &["hippopotamus"], &[])),
        ("rhino", noun("a large thick-skinned mammal with one or two horns on its snout", &["rhinoceros"], &[])),

        // Birds
        ("duck", noun("a waterbird with a broad blunt bill and webbed feet", &[], &[])),
        ("goose", noun("a large waterbird with a long neck", &[], &[])),
        ("hen", noun("a female chicken", &[], &[])),
        ("rooster", noun("an adult male chicken", &["cock"], &[])),
        ("chick", noun("a young bird, especially a young chicken", &[], &[])),
        ("owl", noun("a nocturnal bird of prey with large eyes", &[], &[])),
        ("eagle", noun("a large bird of prey with keen sight and powerful flight", &[], &[])),
        ("hawk", noun("a bird of prey with broad rounded wings", &[], &[])),
        ("sparrow", noun("a small brown-and-grey songbird", &[], &[])),
        ("robin", noun("a small songbird with a red breast", &[], &[])),
        ("parrot", noun("a tropical bird with a curved bill, often able to mimic speech", &[], &[])),
        ("penguin", noun("a flightless seabird of the southern hemisphere", &[], &[])),
        ("swan", noun("a large white waterbird with a long graceful neck", &[], &[])),

        // Insects & invertebrates
        ("bee", noun("a flying insect that collects nectar and makes honey", &[], &[])),
        ("ant", noun("a small social insect that lives in colonies", &[], &[])),
        ("spider", noun("an eight-legged arthropod that spins webs", &[], &[])),
        ("moth", noun("a night-flying insect related to the butterfly", &[], &[])),
        ("butterfly", noun("an insect with large, often colorful wings", &[], &[])),
        ("beetle", noun("an insect with hard wing cases covering its wings", &[], &[])),
        ("worm", noun("a long, soft-bodied creature without limbs", &[], &[])),
        ("snail", noun("a slow-moving mollusc with a spiral shell", &[], &[])),
        ("crab", noun("a marine crustacean with a broad shell and pincers", &[], &[])),
        ("lobster", noun("a large edible marine crustacean with large claws", &[], &[])),
        ("octopus", noun("a sea creature with a soft body and eight tentacles", &[], &[])),

        // Reptiles & amphibians & fish
        ("snake", noun("a long limbless reptile", &["serpent"], &[])),
        ("lizard", noun("a four-legged reptile with a long body and tail", &[], &[])),
        ("crocodile", noun("a large predatory reptile of tropical waters", &[], &[])),
        ("alligator", noun("a large reptile similar to a crocodile, with a broader snout", &[], &[])),
        ("turtle", noun("a reptile with a bony shell, living in water or on land", &[], &[])),
        ("frog", noun("a tailless amphibian with long hind legs for jumping", &[], &[])),
        ("shark", noun("a large predatory fish with sharp teeth", &[], &[])),
    ]
}

fn body_parts() -> Vec<(&'static str, WordSense)> {
    vec![
        ("head", noun("the upper part of the body containing the brain, eyes, and mouth", &[], &[])),
        ("face", noun("the front part of the head from forehead to chin", &[], &[])),
        ("forehead", noun("the part of the face above the eyebrows", &["brow"], &[])),
        ("cheek", noun("either side of the face below the eye", &[], &[])),
        ("chin", noun("the part of the face below the mouth", &[], &[])),
        ("jaw", noun("either of the bony structures that hold the teeth", &[], &[])),
        ("eye", noun("the organ of sight", &[], &[])),
        ("ear", noun("the organ of hearing", &[], &[])),
        ("nose", noun("the organ of smell, projecting above the mouth", &[], &[])),
        ("mouth", noun("the opening in the face used for eating and speaking", &[], &[])),
        ("lip", noun("either of the two soft edges of the mouth", &[], &[])),
        ("tongue", noun("the muscular organ in the mouth used for tasting and speaking", &[], &[])),
        ("tooth", noun("one of the hard white structures in the mouth used for biting", &[], &[])),
        ("throat", noun("the passage at the back of the mouth leading to the stomach and lungs", &[], &[])),
        ("neck", noun("the part of the body connecting the head to the shoulders", &[], &[])),
        ("hair", noun("the fine threadlike strands growing from the skin", &[], &[])),
        ("skin", noun("the thin outer layer of tissue covering the body", &[], &[])),
        ("shoulder", noun("the joint connecting the arm to the body", &[], &[])),
        ("arm", noun("the upper limb from shoulder to hand", &[], &[])),
        ("elbow", noun("the joint between the upper and lower arm", &[], &[])),
        ("wrist", noun("the joint connecting the hand to the arm", &[], &[])),
        ("hand", noun("the end of the arm beyond the wrist, with fingers and thumb", &[], &[])),
        ("thumb", noun("the short thick first digit of the hand", &[], &[])),
        ("finger", noun("any of the four slender digits of the hand", &[], &[])),
        ("nail", noun("the hard covering at the tip of a finger or toe", &[], &[])),
        ("chest", noun("the front of the body between the neck and the stomach", &["breast"], &[])),
        ("back", noun("the rear surface of the body from shoulders to hips", &[], &[])),
        ("rib", noun("any of the curved bones forming the chest wall", &[], &[])),
        ("spine", noun("the column of bones down the centre of the back", &["backbone"], &[])),
        ("hip", noun("the joint between the trunk and the leg", &[], &[])),
        ("leg", noun("the lower limb used for standing and walking", &[], &[])),
        ("thigh", noun("the part of the leg between the hip and the knee", &[], &[])),
        ("knee", noun("the joint between the thigh and the lower leg", &[], &[])),
        ("calf", noun("the fleshy back part of the lower leg", &[], &[])),
        ("ankle", noun("the joint connecting the foot to the leg", &[], &[])),
        ("foot", noun("the lower end of the leg, on which one stands", &[], &[])),
        ("toe", noun("any of the five digits at the end of the foot", &[], &[])),
        ("bone", noun("any of the hard pieces forming the skeleton", &[], &[])),
        ("muscle", noun("body tissue that contracts to produce movement", &[], &[])),
        ("heart", noun("the organ that pumps blood through the body", &[], &[])),
        ("brain", noun("the organ inside the head that controls thought and the body", &[], &[])),
        ("lung", noun("either of the two organs used for breathing", &[], &[])),
        ("liver", noun("a large organ that processes nutrients and filters the blood", &[], &[])),
        ("kidney", noun("either of two organs that filter waste from the blood", &[], &[])),
        ("stomach", noun("the internal organ where food is digested", &["belly"], &[])),
        ("nerve", noun("a fibre that carries signals between the brain and the body", &[], &[])),
        ("vein", noun("a vessel that carries blood toward the heart", &[], &[])),
    ]
}

fn food() -> Vec<(&'static str, WordSense)> {
    vec![
        ("apple", noun("a round firm fruit with red, green, or yellow skin", &[], &[])),
        ("banana", noun("a long curved tropical fruit with yellow skin", &[], &[])),
        ("grape", noun("a small round fruit growing in clusters, eaten or made into wine", &[], &[])),
        ("lemon", noun("a yellow citrus fruit with a sour taste", &[], &[])),
        ("cherry", noun("a small round red or black stone fruit", &[], &[])),
        ("peach", noun("a soft round fruit with juicy yellow flesh and a stone", &[], &[])),
        ("pear", noun("a sweet fruit that is narrow at the top and rounded at the base", &[], &[])),
        ("plum", noun("a soft round purple or red stone fruit", &[], &[])),
        ("melon", noun("a large round fruit with sweet flesh and many seeds", &[], &[])),
        ("berry", noun("a small juicy fruit without a stone", &[], &[])),
        ("potato", noun("a starchy edible tuber eaten as a vegetable", &["spud"], &[])),
        ("tomato", noun("a soft red edible fruit used as a vegetable", &[], &[])),
        ("carrot", noun("a long orange root eaten as a vegetable", &[], &[])),
        ("onion", noun("a round vegetable with a strong taste and smell, used in cooking", &[], &[])),
        ("bean", noun("an edible seed growing in pods on certain plants", &[], &[])),
        ("pea", noun("a small round green seed eaten as a vegetable", &[], &[])),
        ("corn", noun("a tall cereal plant bearing yellow seeds on a cob", &["maize"], &[])),
        ("lettuce", noun("a leafy green plant eaten raw in salads", &[], &[])),
        ("cabbage", noun("a vegetable with thick green or purple leaves in a round head", &[], &[])),
        ("mushroom", noun("a fungus with a stalk and cap, some kinds eaten as food", &[], &[])),
        ("rice", noun("the edible white or brown grain of a cereal grass", &[], &[])),
        ("pasta", noun("a dough of flour and water shaped and dried, such as spaghetti", &[], &[])),
        ("cheese", noun("a solid food made from pressed milk curds", &[], &[])),
        ("butter", noun("a soft yellow fat made by churning cream", &[], &[])),
        ("milk", noun("a white liquid produced by mammals to feed their young", &[], &[])),
        ("sugar", noun("a sweet crystalline substance used to flavour food", &[], &[])),
        ("salt", noun("a white mineral used to season and preserve food", &[], &[])),
        ("pepper", noun("a pungent spice used to season food", &[], &[])),
        ("honey", noun("a sweet sticky substance made by bees", &[], &[])),
        ("chocolate", noun("a sweet brown food made from cacao seeds", &[], &[])),
        ("candy", noun("a sweet made with sugar", &["sweet"], &[])),
        ("cookie", noun("a small flat sweet baked cake", &["biscuit"], &[])),
        ("cake", noun("a sweet baked food made from flour, sugar, and eggs", &[], &[])),
        ("pie", noun("a baked dish of filling enclosed in pastry", &[], &[])),
        ("soup", noun("a savoury liquid food made by boiling ingredients", &[], &[])),
        ("salad", noun("a cold dish of raw vegetables", &[], &[])),
        ("sandwich", noun("two slices of bread with a filling between them", &[], &[])),
        ("burger", noun("a flat round patty of minced meat served in a bun", &["hamburger"], &[])),
        ("steak", noun("a thick slice of meat, especially beef", &[], &[])),
        ("bacon", noun("salted or smoked meat from the back or sides of a pig", &[], &[])),
        ("sausage", noun("minced seasoned meat in a tubular skin", &[], &[])),
        ("meat", noun("the flesh of an animal eaten as food", &[], &[])),
        ("nut", noun("a hard-shelled fruit or seed with an edible kernel", &[], &[])),
        ("coffee", noun("a hot drink made from roasted ground coffee beans", &[], &[])),
        ("tea", noun("a hot drink made by infusing dried leaves in boiling water", &[], &[])),
        ("juice", noun("the liquid extracted from fruit or vegetables", &[], &[])),
        ("wine", noun("an alcoholic drink made from fermented grapes", &[], &[])),
        ("beer", noun("an alcoholic drink made from fermented grain", &[], &[])),
    ]
}

fn family() -> Vec<(&'static str, WordSense)> {
    vec![
        ("family", noun("a group of people related by blood or marriage", &[], &[])),
        ("parent", noun("a father or mother", &[], &["child"])),
        ("father", noun("a male parent", &["dad", "papa"], &["mother"])),
        ("mother", noun("a female parent", &["mom", "mum"], &["father"])),
        ("son", noun("a male child in relation to his parents", &[], &["daughter"])),
        ("daughter", noun("a female child in relation to her parents", &[], &["son"])),
        ("brother", noun("a male sibling", &[], &["sister"])),
        ("sister", noun("a female sibling", &[], &["brother"])),
        ("sibling", noun("a brother or sister", &[], &[])),
        ("grandfather", noun("the father of one's father or mother", &["grandpa"], &[])),
        ("grandmother", noun("the mother of one's father or mother", &["grandma"], &[])),
        ("aunt", noun("the sister of one's parent, or an uncle's wife", &[], &["uncle"])),
        ("uncle", noun("the brother of one's parent, or an aunt's husband", &[], &["aunt"])),
        ("cousin", noun("a child of one's aunt or uncle", &[], &[])),
        ("nephew", noun("a son of one's brother or sister", &[], &["niece"])),
        ("niece", noun("a daughter of one's brother or sister", &[], &["nephew"])),
        ("husband", noun("a married man in relation to his spouse", &[], &["wife"])),
        ("wife", noun("a married woman in relation to her spouse", &[], &["husband"])),
        ("spouse", noun("a husband or wife", &["partner"], &[])),
        ("relative", noun("a person connected by blood or marriage", &["kin"], &[])),
    ]
}

fn clothing() -> Vec<(&'static str, WordSense)> {
    vec![
        ("shirt", noun("a garment for the upper body, typically with a collar and sleeves", &[], &[])),
        ("trousers", noun("an outer garment covering the legs separately", &["pants"], &[])),
        ("pants", noun("an outer garment covering each leg, worn from the waist", &["trousers"], &[])),
        ("jeans", noun("casual trousers made of denim", &[], &[])),
        ("dress", noun("a one-piece garment worn by women, covering the body and legs", &[], &[])),
        ("skirt", noun("a garment hanging from the waist, worn by women", &[], &[])),
        ("coat", noun("an outer garment with sleeves, worn for warmth", &[], &[])),
        ("jacket", noun("a short coat", &[], &[])),
        ("sweater", noun("a knitted garment worn on the upper body", &["jumper", "pullover"], &[])),
        ("suit", noun("a matching jacket and trousers or skirt", &[], &[])),
        ("uniform", noun("the distinctive clothing worn by members of a group", &[], &[])),
        ("hat", noun("a covering for the head", &[], &[])),
        ("cap", noun("a soft flat hat, often with a peak", &[], &[])),
        ("scarf", noun("a length of fabric worn around the neck or head", &[], &[])),
        ("tie", noun("a strip of fabric worn around the neck under a collar", &[], &[])),
        ("belt", noun("a strip of leather or fabric worn around the waist", &[], &[])),
        ("shoe", noun("a covering for the foot with a firm sole", &[], &[])),
        ("boot", noun("a sturdy shoe covering the foot and ankle", &[], &[])),
        ("sock", noun("a soft covering for the foot worn inside a shoe", &[], &[])),
    ]
}

fn colors() -> Vec<(&'static str, WordSense)> {
    vec![
        ("red", noun("the color of blood or a ripe tomato", &["crimson", "scarlet"], &[])),
        ("orange", noun("the color between red and yellow, like the fruit", &[], &[])),
        ("yellow", noun("the color of lemons or gold", &[], &[])),
        ("green", noun("the color of grass and leaves", &[], &[])),
        ("blue", noun("the color of a clear sky or the deep sea", &[], &[])),
        ("purple", noun("the color between red and blue", &["violet"], &[])),
        ("pink", noun("a pale red color", &[], &[])),
        ("brown", noun("the color of earth or wood", &[], &[])),
        ("black", noun("the darkest color, the absence of light", &[], &["white"])),
        ("white", noun("the lightest color, like snow or milk", &[], &["black"])),
        ("gray", noun("a color between black and white", &["grey"], &[])),
        ("grey", noun("a color between black and white", &["gray"], &[])),
        ("violet", noun("a bluish-purple color", &["purple"], &[])),
        ("indigo", noun("a deep blue-violet color", &[], &[])),
        ("crimson", noun("a deep rich red color", &["scarlet"], &[])),
        ("scarlet", noun("a bright red color", &["crimson"], &[])),
        ("turquoise", noun("a greenish-blue color", &[], &[])),
        ("magenta", noun("a bright purplish-red color", &[], &[])),
        ("beige", noun("a pale sandy fawn color", &[], &[])),
        ("maroon", noun("a brownish-red color", &[], &[])),
    ]
}

fn shapes() -> Vec<(&'static str, WordSense)> {
    vec![
        ("circle", noun("a round plane figure whose edge is everywhere equidistant from the centre", &[], &[])),
        ("square", noun("a plane figure with four equal straight sides and right angles", &[], &[])),
        ("triangle", noun("a plane figure with three straight sides and three angles", &[], &[])),
        ("rectangle", noun("a plane figure with four right angles and opposite sides equal", &[], &[])),
        ("oval", noun("a rounded shape like an elongated circle", &["ellipse"], &[])),
        ("ellipse", noun("a regular oval shape", &["oval"], &[])),
        ("sphere", noun("a perfectly round three-dimensional object like a ball", &[], &[])),
        ("cube", noun("a solid figure with six equal square faces", &[], &[])),
        ("cylinder", noun("a solid figure with straight parallel sides and circular ends", &[], &[])),
        ("cone", noun("a solid figure that tapers from a circular base to a point", &[], &[])),
        ("pyramid", noun("a solid figure with a polygon base and triangular sides meeting at a point", &[], &[])),
        ("diamond", noun("a four-sided shape with equal sides set at an angle", &["rhombus"], &[])),
        ("hexagon", noun("a plane figure with six straight sides", &[], &[])),
        ("octagon", noun("a plane figure with eight straight sides", &[], &[])),
        ("arc", noun("a curved line forming part of a circle", &[], &[])),
        ("curve", noun("a smoothly bending line", &[], &["straight line"])),
    ]
}

fn weather() -> Vec<(&'static str, WordSense)> {
    vec![
        ("rain", noun("water falling from clouds in drops", &[], &[])),
        ("snow", noun("frozen water vapour falling as soft white flakes", &[], &[])),
        ("wind", noun("the natural movement of air across the land", &["breeze", "gale"], &[])),
        ("storm", noun("a violent disturbance of the atmosphere with strong winds", &["tempest"], &[])),
        ("thunder", noun("the loud sound that follows a flash of lightning", &[], &[])),
        ("lightning", noun("a flash of light caused by an electrical discharge in the sky", &[], &[])),
        ("cloud", noun("a visible mass of water droplets floating in the sky", &[], &[])),
        ("fog", noun("a thick cloud of tiny water droplets near the ground", &["mist"], &[])),
        ("frost", noun("a thin layer of ice formed on surfaces when it is cold", &[], &[])),
        ("hail", noun("frozen rain falling as small balls of ice", &[], &[])),
        ("drizzle", noun("light rain in fine drops", &[], &[])),
        ("breeze", noun("a gentle wind", &[], &[])),
        ("hurricane", noun("a violent storm with very strong circular winds", &["cyclone", "typhoon"], &[])),
        ("tornado", noun("a violently rotating column of air touching the ground", &["twister"], &[])),
        ("blizzard", noun("a severe snowstorm with strong winds", &[], &[])),
        ("sunshine", noun("the light and warmth of the sun", &[], &[])),
    ]
}

fn celestial() -> Vec<(&'static str, WordSense)> {
    vec![
        ("moon", noun("the natural satellite of the earth, visible by reflected sunlight", &[], &[])),
        ("sun", noun("the star at the center of the solar system, around which the earth orbits", &[], &[])),
        ("star", noun("a luminous ball of gas held together by its own gravity, like the sun", &[], &[])),
        ("planet", noun("a large round body in space that orbits a star", &[], &[])),
        ("sky", noun("the region of atmosphere and outer space seen from the earth", &["heavens"], &[])),
        ("galaxy", noun("a vast system of stars, gas, and dust held together by gravity", &[], &[])),
        ("comet", noun("an icy body that releases a glowing tail of gas when near the sun", &[], &[])),
        ("meteor", noun("a small body of matter that burns brightly as it enters the atmosphere", &["shooting star"], &[])),
        ("universe", noun("all of space and everything in it, considered as a whole", &["cosmos"], &[])),
        ("asteroid", noun("a small rocky body orbiting the sun", &[], &[])),
        ("satellite", noun("a body or machine that orbits a planet or star", &[], &[])),
        ("eclipse", noun("the obscuring of one celestial body by another passing in front of it", &[], &[])),
        ("constellation", noun("a group of stars forming a recognizable pattern", &[], &[])),
    ]
}

fn landscape() -> Vec<(&'static str, WordSense)> {
    vec![
        ("sea", noun("a large body of salt water", &["ocean"], &[])),
        ("lake", noun("a large body of water surrounded by land", &[], &[])),
        ("forest", noun("a large area covered chiefly with trees", &["woods", "woodland"], &[])),
        ("tree", noun("a tall plant with a wooden trunk and branches", &[], &[])),
        ("flower", noun("the seed-bearing part of a plant, often brightly colored", &["blossom", "bloom"], &[])),
        ("grass", noun("a common green plant with narrow leaves, growing in lawns and fields", &[], &[])),
        ("leaf", noun("a flat green part of a plant growing from a stem or branch", &[], &[])),
        ("hill", noun("a naturally raised area of land, lower than a mountain", &[], &["valley"])),
        ("valley", noun("a low area of land between hills or mountains", &[], &["hill", "mountain"])),
        ("island", noun("a piece of land surrounded by water", &["isle"], &[])),
        ("desert", noun("a barren area of land where little rain falls", &[], &[])),
        ("beach", noun("a pebbly or sandy shore by the sea", &["shore", "coast"], &[])),
        ("cave", noun("a natural underground hollow large enough to enter", &["cavern"], &[])),
        ("waterfall", noun("a stream of water falling from a height", &[], &[])),
        ("field", noun("an open area of land, especially one used for crops or pasture", &[], &[])),
        ("jungle", noun("an area of dense tropical forest", &["rainforest"], &[])),
        ("swamp", noun("an area of low, waterlogged ground", &["marsh", "bog"], &[])),
        ("cliff", noun("a steep rock face, especially at the edge of the sea", &[], &[])),
        ("volcano", noun("a mountain with a vent through which lava and gases erupt", &[], &[])),
        ("stream", noun("a small, narrow river", &["brook", "creek"], &[])),
        ("pond", noun("a small body of still water", &[], &[])),
        ("meadow", noun("a field of grass and wildflowers", &[], &[])),
    ]
}

fn natural_events() -> Vec<(&'static str, WordSense)> {
    vec![
        ("sunset", noun("the daily disappearance of the sun below the horizon", &["dusk", "sundown"], &["sunrise", "dawn"])),
        ("sunrise", noun("the daily appearance of the sun above the horizon", &["dawn", "daybreak"], &["sunset", "dusk"])),
        ("rainbow", noun("an arch of colors formed in the sky by light shining through rain", &[], &[])),
        ("tide", noun("the regular rise and fall of the sea caused by the moon's gravity", &[], &[])),
        ("flood", noun("an overflow of water onto normally dry land", &[], &[])),
        ("earthquake", noun("a sudden shaking of the ground caused by movements in the earth's crust", &["tremor", "quake"], &[])),
    ]
}

fn materials() -> Vec<(&'static str, WordSense)> {
    vec![
        ("water", noun("a clear liquid that forms the seas, lakes, rivers, and rain", &[], &[])),
        ("ice", noun("frozen water, a brittle transparent solid", &[], &[])),
        ("sand", noun("a loose granular material of finely worn rock, found on beaches and deserts", &[], &[])),
        ("rock", noun("the hard mineral material of the earth's crust; a large stone", &["stone", "boulder"], &[])),
        ("mud", noun("soft, wet earth", &["mire"], &[])),
        ("dust", noun("fine, dry powder of tiny particles of earth or matter", &[], &[])),
        ("smoke", noun("the visible gray or black gas given off by burning material", &[], &[])),
        ("metal", noun("a hard, shiny material that conducts heat and electricity, such as iron or gold", &[], &[])),
        ("wood", noun("the hard fibrous material that forms the trunk and branches of a tree", &["timber"], &[])),
        ("glass", noun("a hard, brittle, transparent material made from melted sand", &[], &[])),
        ("paper", noun("a thin material made from wood pulp, used for writing and printing", &[], &[])),
        ("plastic", noun("a light synthetic material that can be molded into shape", &[], &[])),
        ("gold", noun("a precious yellow metal used in jewelry and coinage", &[], &[])),
        ("silver", noun("a shiny gray-white precious metal", &[], &[])),
        ("iron", noun("a strong, common gray metal used to make steel", &[], &[])),
        ("steel", noun("a hard, strong alloy of iron and carbon", &[], &[])),
        ("oil", noun("a thick, slippery liquid that does not mix with water, used as fuel or lubricant", &[], &[])),
        ("coal", noun("a hard black rock burned as fuel", &[], &[])),
        // Materials the lexicon knew only as adjectives ("a leather coat"),
        // so "with thick fur" read "fur" as an adjective and failed.
        ("fur", noun("the thick soft hair that covers many mammals", &[], &[])),
        ("leather", noun("the skin of an animal, tanned and made ready for use", &[], &[])),
        ("silk", noun("a fine smooth fiber spun by silkworms, or the cloth woven from it", &[], &[])),
        ("cotton", noun("the soft white fiber of a plant, or the cloth made from it", &[], &[])),
        ("linen", noun("cloth woven from flax", &[], &[])),
        ("velvet", noun("a soft cloth with a thick short pile on one side", &[], &[])),
        ("satin", noun("a smooth cloth that is glossy on one side", &[], &[])),
        ("denim", noun("a hard-wearing cotton cloth, usually blue, used for jeans", &[], &[])),
        ("suede", noun("leather with a soft napped surface", &[], &[])),
        ("cashmere", noun("fine soft wool from a breed of goat", &[], &[])),
        ("fleece", noun("the woolly coat of a sheep; a soft warm fabric", &[], &[])),
        ("nylon", noun("a strong light synthetic fiber", &[], &[])),
        ("polyester", noun("a synthetic fiber used to make cloth", &[], &[])),
        ("rayon", noun("a fiber made from cellulose, used to make cloth", &[], &[])),
        ("spandex", noun("a stretchy synthetic fiber", &[], &[])),
        ("brass", noun("a yellow alloy of copper and zinc", &[], &[])),
        ("bronze", noun("a brown alloy of copper and tin", &[], &[])),
        ("ebony", noun("a hard dark wood from a tropical tree", &[], &[])),
        ("ceramic", noun("a material made by firing clay at a high temperature", &[], &[])),
        ("porcelain", noun("a fine white ceramic", &[], &[])),
        ("ivory", noun("the hard white material of an elephant's tusks", &[], &[])),
        ("jewel", noun("a precious stone, cut and polished", &["gem"], &[])),
        ("pearl", noun("a hard round gem formed inside the shell of an oyster", &[], &[])),
        ("amber", noun("a hard yellow-brown fossil resin", &[], &[])),
        ("jade", noun("a hard green stone carved into ornaments", &[], &[])),
        ("ruby", noun("a precious red gem", &[], &[])),
        ("emerald", noun("a precious green gem", &[], &[])),
        ("sapphire", noun("a precious blue gem", &[], &[])),
    ]
}

fn abstractions() -> Vec<(&'static str, WordSense)> {
    vec![
        ("time", noun("the ongoing progression of past, present, and future", &[], &[])),
        ("space", noun("the boundless expanse in which all things exist; the region beyond the earth's atmosphere", &[], &[])),
        ("gravity", noun("the force that attracts objects toward one another, giving them weight", &[], &[])),
        ("sound", noun("vibrations that travel through the air and can be heard", &["noise"], &["silence"])),
    ]
}

fn objects() -> Vec<(&'static str, WordSense)> {
    vec![
        ("sword", noun("a weapon with a long metal blade and a hilt", &["blade"], &[])),
        ("shield", noun("a broad piece of armor carried to block blows", &[], &[])),
        ("arrow", noun("a thin pointed shaft shot from a bow", &[], &[])),
        ("castle", noun("a large fortified building of the medieval period", &["fortress", "citadel"], &[])),
        ("bridge", noun("a structure built to span and cross a river, road, or valley", &[], &[])),
        ("tower", noun("a tall, narrow building or structure", &[], &[])),
        ("wall", noun("an upright structure that encloses or divides an area", &[], &[])),
        ("door", noun("a hinged barrier used to close the entrance to a room or building", &[], &[])),
        ("window", noun("an opening in a wall fitted with glass to admit light", &[], &[])),
        ("roof", noun("the structure covering the top of a building", &[], &[])),
        ("floor", noun("the lower surface of a room, on which one walks", &[], &["ceiling"])),
        ("wheel", noun("a circular object that revolves on an axle, used to move vehicles", &[], &[])),
        ("engine", noun("a machine that converts energy into motion", &["motor"], &[])),
        ("mirror", noun("a surface, usually of glass, that reflects an image", &["looking glass"], &[])),
        ("candle", noun("a stick of wax with a wick, burned to give light", &[], &[])),
        ("lock", noun("a mechanism for fastening a door or container, opened by a key", &[], &[])),
        ("rope", noun("a strong thick cord made of twisted strands", &["cord", "line"], &[])),
        ("desk", noun("a table used for writing or working", &[], &[])),
    ]
}

fn vehicles() -> Vec<(&'static str, WordSense)> {
    vec![
        ("ship", noun("a large vessel that travels on the sea", &["vessel"], &[])),
        ("boat", noun("a small vessel for traveling on water", &["vessel", "craft"], &[])),
        ("train", noun("a connected series of railroad cars pulled by an engine", &[], &[])),
        ("plane", noun("a powered flying vehicle with wings", &["airplane", "aircraft"], &[])),
        ("rocket", noun("a vehicle propelled by burning fuel, used for space travel", &[], &[])),
        ("bicycle", noun("a two-wheeled vehicle propelled by pedals", &["bike"], &[])),
        ("truck", noun("a large road vehicle for carrying goods", &["lorry"], &[])),
        ("bus", noun("a large road vehicle that carries many passengers", &[], &[])),
    ]
}

fn expression() -> Vec<(&'static str, WordSense)> {
    vec![
        ("noise", noun("a loud or unpleasant sound", &["din", "racket"], &["silence"])),
        ("song", noun("a short piece of music with words for singing", &["tune", "melody"], &[])),
        ("dance", noun("a series of rhythmic movements to music", &[], &[])),
        ("poem", noun("a piece of writing in verse", &["verse"], &[])),
        ("letter", noun("a written message sent to someone; a symbol of an alphabet", &[], &[])),
    ]
}

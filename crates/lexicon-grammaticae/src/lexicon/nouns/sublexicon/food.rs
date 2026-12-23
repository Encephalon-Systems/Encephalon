// lexicon/nouns/sublexicon/food.rs - Food with Food semantics

use super::super::super::{Lexicon, WordType};

fn add_food(lexicon: &mut Lexicon, word: &str) {
    lexicon.add_word(word, WordType::NounSg);
    super::super::animacy::tag(word, super::super::animacy::Animacy::Inanimate);
}

fn add_many(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        add_food(lexicon, w);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    load_meals(lexicon);
    load_grains(lexicon);
    load_dishes(lexicon);
    load_baked_goods(lexicon);
    load_dairy(lexicon);
    load_beverages(lexicon);
    load_condiments(lexicon);
    load_vegetables(lexicon);
    load_fruits(lexicon);
    load_nuts(lexicon);
    load_meat(lexicon);
    load_seafood(lexicon);
    load_herbs_spices(lexicon);
    load_sweets(lexicon);
}

fn load_meals(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "food", "meal", "dish", "course", "cuisine", "recipe",
        "breakfast", "lunch", "dinner", "supper", "brunch", "snack",
        "appetizer", "starter", "entree", "main course", "dessert", "side",
        "buffet", "feast", "banquet", "picnic", "barbecue", "cookout",
        "diet", "nutrition", "sustenance", "nourishment", "fare", "provisions",
    ]);
}

fn load_grains(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "bread", "loaf", "roll", "bun", "bagel", "croissant",
        "rice", "grain", "wheat", "corn", "oat", "barley",
        "pasta", "noodle", "spaghetti", "macaroni", "lasagna", "ravioli",
        "cereal", "granola", "muesli", "porridge", "oatmeal", "grits",
        "flour", "dough", "batter", "crust", "pastry", "dumpling",
        "yeast", "bran", "semolina", "couscous", "quinoa", "millet",
    ]);
}

fn load_dishes(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "soup", "broth", "stew", "chowder", "bisque", "gumbo",
        "salad", "slaw", "tossed salad", "green salad", "fruit salad", "pasta salad",
        "sandwich", "wrap", "sub", "hoagie", "burger", "hot dog",
        "pizza", "pie", "quiche", "tart", "galette", "turnover",
        "taco", "burrito", "enchilada", "quesadilla", "tostada", "chalupa",
        "sushi", "roll", "maki", "nigiri", "sashimi", "tempura",
        "curry", "stew", "casserole", "roast", "stir fry", "fricassee",
        "casserole", "hotdish", "lasagna", "moussaka", "gratin", "au gratin",
    ]);
}

fn load_baked_goods(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "cake", "cupcake", "muffin", "pastry", "danish", "croissant",
        "cookie", "biscuit", "cracker", "wafer", "brownie", "blondie",
        "pie", "tart", "turnover", "strudel", "eclair", "creampuff",
        "donut", "doughnut", "fritter", "beignet", "churro", "zeppole",
        "waffle", "pancake", "crepe", "blintz", "french toast", "fritter",
        "scone", "shortbread", "biscotti", "gingersnap", "macaron", "meringue",
        "pretzel", "flatbread", "cornbread", "focaccia", "ciabatta", "baguette",
    ]);
}

fn load_dairy(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "egg", "white", "yolk", "shell", "omelet", "frittata",
        "cheese", "cheddar", "swiss", "mozzarella", "parmesan", "brie",
        "butter", "margarine", "spread", "ghee", "clarified butter",
        "milk", "cream", "half and half", "whipped cream", "sour cream", "yogurt",
        "ice cream", "gelato", "sorbet", "frozen yogurt", "milkshake", "smoothie",
    ]);
}

fn load_beverages(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "juice", "cider", "smoothie", "shake", "soda", "pop",
        "coffee", "espresso", "latte", "cappuccino", "mocha", "americano",
        "tea", "herbal tea", "green tea", "black tea", "oolong", "chai",
        "water", "sparkling water", "mineral water", "tonic", "seltzer", "club soda",
        "wine", "red wine", "white wine", "rose", "sparkling wine", "champagne",
        "beer", "ale", "lager", "stout", "porter", "pilsner",
        "cocktail", "mixed drink", "mocktail", "smoothie", "frappe", "slushie",
        "punch", "lemonade", "nectar", "broth", "syrup",
    ]);
}

fn load_condiments(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "sugar", "sweetener", "honey", "syrup", "molasses", "maple syrup",
        "salt", "sodium", "pepper", "spice", "seasoning", "herb",
        "oil", "olive oil", "vegetable oil", "coconut oil", "sesame oil", "truffle oil",
        "vinegar", "balsamic", "apple cider vinegar", "red wine vinegar", "rice vinegar",
        "sauce", "gravy", "dressing", "mayonnaise", "ketchup", "mustard",
        "jam", "jelly", "preserve", "marmalade", "chutney", "relish",
        "marinade", "salsa", "pesto", "guacamole", "horseradish", "wasabi",
        "butter", "margarine", "cheese spread", "pate", "hummus", "tahini",
    ]);
}

fn load_vegetables(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "vegetable", "veggie", "produce", "greens", "leafy green",
        "potato", "sweet potato", "yam", "taro", "cassava", "parsnip",
        "tomato", "cherry tomato", "plum tomato", "heirloom tomato",
        "onion", "shallot", "scallion", "leek", "chive", "garlic",
        "carrot", "parsnip", "radish", "turnip", "beet", "beetroot", "rutabaga",
        "broccoli", "cauliflower", "cabbage", "brussels sprout", "kale", "collard",
        "celery", "fennel", "asparagus", "artichoke", "okra", "rhubarb",
        "cucumber", "zucchini", "squash", "pumpkin", "acorn squash", "butternut squash",
        "lettuce", "spinach", "arugula", "endive", "radicchio", "watercress",
        "mushroom", "portobello", "shiitake", "cremini", "oyster mushroom", "enoki",
        "pea", "bean", "green bean", "snap pea", "snow pea", "lima bean",
        "corn", "maize", "sweet corn", "popcorn", "hominy", "polenta",
        "pepper", "bell pepper", "chili pepper", "jalapeno", "habanero", "serrano",
        "avocado", "olive", "eggplant", "cucumber", "pickle", "gherkin",
    ]);
}

fn load_fruits(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "fruit", "produce", "berry", "citrus", "tropical fruit",
        "apple", "pear", "quince", "medlar", "crabapple",
        "orange", "lemon", "lime", "grapefruit", "tangerine", "clementine",
        "banana", "plantain", "mango", "papaya", "guava", "lychee",
        "grape", "raisin", "currant", "sultana", "cranberry", "blueberry",
        "strawberry", "raspberry", "blackberry", "boysenberry", "loganberry", "huckleberry",
        "peach", "plum", "apricot", "nectarine", "cherry", "date",
        "watermelon", "cantaloupe", "honeydew", "muskmelon", "galia", "canary melon",
        "pineapple", "kiwi", "dragonfruit", "starfruit", "passionfruit", "pomegranate",
        "coconut", "fig", "persimmon", "loquat", "jujube", "kumquat",
    ]);
}

fn load_nuts(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "nut", "walnut", "almond", "pecan", "hazelnut", "filbert",
        "peanut", "cashew", "pistachio", "macadamia", "brazil nut", "chestnut",
        "acorn", "beechnut", "hickory", "butternut", "coconut", "kola nut",
    ]);
}

fn load_meat(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "meat", "beef", "pork", "lamb", "veal", "venison",
        "chicken", "turkey", "duck", "goose", "quail", "pheasant",
        "bacon", "ham", "sausage", "bratwurst", "kielbasa", "chorizo",
        "steak", "roast", "chop", "cutlet", "fillet", "rib",
        "ground beef", "mince", "patty", "meatball", "meatloaf", "burger",
        "organ meat", "liver", "kidney", "heart", "tongue", "tripe",
    ]);
}

fn load_seafood(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "fish", "salmon", "tuna", "cod", "halibut", "trout", "bass",
        "shrimp", "prawn", "crab", "lobster", "crayfish", "langoustine",
        "clam", "oyster", "mussel", "scallop", "snail", "escargot",
        "squid", "calamari", "octopus", "cuttlefish", "nautilus",
        "eel", "unagi", "conger", "moray", "lamprey",
        "caviar", "roe", "fish egg", "smelt", "anchovy", "sardine",
        "haddock", "mackerel", "herring", "pollock", "tilapia", "catfish",
    ]);
}

fn load_herbs_spices(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "herb", "spice", "seasoning", "flavoring", "aromatic",
        "basil", "oregano", "thyme", "rosemary", "sage", "marjoram",
        "parsley", "cilantro", "dill", "fennel", "tarragon", "chervil",
        "mint", "peppermint", "spearmint", "lemon balm", "catnip",
        "cinnamon", "nutmeg", "clove", "allspice", "cardamom", "star anise",
        "ginger", "turmeric", "coriander", "cumin", "paprika", "saffron",
        "vanilla", "anise", "fennel seed", "caraway", "poppy seed", "sesame seed",
    ]);
}

fn load_sweets(lexicon: &mut Lexicon) {
    add_many(lexicon, &[
        "candy", "sweet", "chocolate", "caramel", "toffee", "fudge",
        "lollipop", "gumdrop", "jelly bean", "gummy bear", "licorice", "taffy",
        "marshmallow", "nougat", "praline", "truffle", "ganache", "fondant",
        "candy bar", "chocolate bar", "candy cane", "peppermint", "wintergreen",
        "gum", "chewing gum", "bubble gum", "nicotine gum", "spearmint",
        "custard", "pudding", "trifle", "parfait", "mousse", "sherbet",
    ]);
}
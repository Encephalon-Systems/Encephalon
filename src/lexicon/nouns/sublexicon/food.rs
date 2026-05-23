// lexicon/nouns/sublexicon/food.rs

use super::super::super::{Lexicon, WordType};

fn add(lexicon: &mut Lexicon, words: &[&str]) {
    for w in words {
        lexicon.add_word(w, WordType::NounSg);
    }
}

pub fn load(lexicon: &mut Lexicon) {
    add(lexicon, &[
        // Meal types
        "food", "meal", "breakfast", "lunch", "dinner", "snack", "diet",

        // Staples & grains
        "bread", "rice", "pasta", "flour",

        // Prepared dishes
        "soup", "salad", "sandwich", "pizza", "burger",
        "taco", "burrito", "sushi", "noodle", "dumpling",

        // Baked goods & sweets
        "cake", "cookie", "biscuit", "cracker", "muffin",
        "pancake", "waffle", "chocolate", "candy",

        // Dairy & eggs
        "egg", "cheese", "butter", "milk", "cream", "yogurt",

        // Beverages
        "juice", "coffee", "tea", "wine", "beer", "water",

        // Condiments & pantry
        "sugar", "salt", "pepper", "oil", "sauce",
        "honey", "jam", "syrup", "vinegar",

        // Vegetables
        "vegetable", "potato", "tomato", "onion", "carrot",
        "broccoli", "celery", "cucumber", "lettuce",
        "mushroom", "spinach", "avocado",

        // Fruit
        "fruit", "banana", "orange", "grape", "strawberry",
        "lemon", "pear", "peach", "melon", "mango", "cherry",
        "apple", "pineapple",

        // Nuts
        "walnut", "almond", "peanut",

        // Meat & seafood
        "meat", "steak", "bacon", "sausage", "ham",
        "turkey", "chicken", "salmon", "tuna",
        "shrimp", "lobster", "clam",
    ]);
}
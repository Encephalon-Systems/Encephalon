// src/lexicon/semantics/word_meaning.rs - Word meanings and definitions

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct WordMeaning {
    pub word: String,
    pub definition: String,
    pub part_of_speech: String,
    pub examples: Vec<String>,
}

pub struct WordMeaningDB {
    meanings: HashMap<String, WordMeaning>,
}

impl WordMeaningDB {
    pub fn new() -> Self {
        let mut db = Self {
            meanings: HashMap::new(),
        };
        db.load_basic_meanings();
        db
    }
    
    fn load_basic_meanings(&mut self) {
        // Common words with definitions - convert examples to String
        let meanings: Vec<(&str, &str, &str, Vec<&str>)> = vec![
            ("run", "move at a speed faster than a walk", "verb", vec!["She runs every morning."]),
            ("walk", "move at a regular pace", "verb", vec!["He walks to work."]),
            ("happy", "feeling or showing pleasure", "adjective", vec!["She looks happy today."]),
            ("sad", "feeling or showing sorrow", "adjective", vec!["He felt sad after the news."]),
            ("big", "of considerable size", "adjective", vec!["That's a big house."]),
            ("small", "of a size that is less than normal", "adjective", vec!["She has a small dog."]),
            ("good", "to be desired or approved of", "adjective", vec!["This is a good movie."]),
            ("bad", "of poor quality or low standard", "adjective", vec!["That was a bad idea."]),
            ("love", "strong feeling of affection", "noun", vec!["She has love for her family."]),
            ("work", "activity involving mental or physical effort", "noun", vec!["He goes to work every day."]),

            // Common verbs
            ("eat", "put food into the mouth and swallow it", "verb", vec!["They eat dinner at six."]),
            ("drink", "take liquid into the mouth and swallow", "verb", vec!["She drinks water."]),
            ("sleep", "rest with the eyes closed and consciousness suspended", "verb", vec!["Cats sleep a lot."]),
            ("think", "use the mind to consider or reason", "verb", vec!["I think it will rain."]),
            ("speak", "say words; talk", "verb", vec!["He speaks softly."]),
            ("see", "perceive with the eyes", "verb", vec!["I can see the moon."]),
            ("know", "be aware of through observation or information", "verb", vec!["They know the answer."]),
            ("make", "form something by putting parts together", "verb", vec!["She makes bread."]),
            ("go", "move from one place to another", "verb", vec!["We go home now."]),
            ("come", "move toward the speaker or a place", "verb", vec!["Please come here."]),
            ("give", "freely transfer the possession of something", "verb", vec!["Give me the book."]),
            ("take", "lay hold of something with the hands", "verb", vec!["Take an umbrella."]),
            ("find", "discover by searching or chance", "verb", vec!["I found my keys."]),
            ("help", "make it easier for someone to do something", "verb", vec!["Can you help me?"]),

            // Common nouns
            ("water", "a clear liquid that forms the seas, lakes, and rain", "noun", vec!["She drinks water."]),
            ("time", "the indefinite progress of existence and events", "noun", vec!["Time passes quickly."]),
            ("day", "a period of twenty-four hours", "noun", vec!["It was a long day."]),
            ("house", "a building for people to live in", "noun", vec!["They built a house."]),
            ("friend", "a person one knows well and likes", "noun", vec!["He is my best friend."]),
            ("child", "a young human being", "noun", vec!["The child laughed."]),
            ("book", "a set of printed pages bound together", "noun", vec!["I read a good book."]),
            ("food", "any substance eaten to provide nourishment", "noun", vec!["The food was delicious."]),
            ("city", "a large town", "noun", vec!["She lives in the city."]),
            ("tree", "a tall plant with a trunk and branches", "noun", vec!["A bird sat in the tree."]),
            ("idea", "a thought or suggestion about a possible course of action", "noun", vec!["That is a great idea."]),
            ("word", "a single unit of language with meaning", "noun", vec!["Choose your words carefully."]),

            // Common adjectives
            ("hot", "having a high temperature", "adjective", vec!["The soup is hot."]),
            ("cold", "of or at a low temperature", "adjective", vec!["It is cold outside."]),
            ("fast", "moving or able to move quickly", "adjective", vec!["He is a fast runner."]),
            ("slow", "moving at a low speed", "adjective", vec!["The traffic was slow."]),
            ("strong", "having great physical power", "adjective", vec!["She is very strong."]),
            ("old", "having lived for a long time", "adjective", vec!["An old man sat down."]),
            ("new", "made or introduced recently", "adjective", vec!["I bought a new phone."]),
            ("beautiful", "pleasing to the senses or mind", "adjective", vec!["What a beautiful view."]),
            ("easy", "achieved without great effort", "adjective", vec!["The test was easy."]),
            ("hard", "difficult to do or accomplish", "adjective", vec!["It was a hard climb."]),

            // More common verbs
            ("read", "look at and comprehend written words", "verb", vec!["She reads every night."]),
            ("write", "mark letters or words on a surface", "verb", vec!["He writes in a journal."]),
            ("play", "engage in activity for enjoyment", "verb", vec!["The children play outside."]),
            ("build", "construct by putting parts together", "verb", vec!["They build houses."]),
            ("buy", "obtain in exchange for payment", "verb", vec!["I want to buy a car."]),
            ("sell", "give something in exchange for money", "verb", vec!["They sell fruit."]),
            ("open", "move so as to leave a space free", "verb", vec!["Please open the door."]),
            ("close", "move so as to cover an opening", "verb", vec!["Close the window."]),
            ("learn", "gain knowledge or skill", "verb", vec!["Children learn quickly."]),
            ("teach", "impart knowledge to someone", "verb", vec!["She teaches math."]),
            ("grow", "increase in size over time", "verb", vec!["Plants grow in spring."]),
            ("break", "separate into pieces by force", "verb", vec!["Don't break the glass."]),
            ("carry", "support and move something", "verb", vec!["He carries the box."]),
            ("listen", "give attention to a sound", "verb", vec!["Listen to the music."]),
            ("ask", "request information from someone", "verb", vec!["May I ask a question?"]),
            ("answer", "respond to a question", "verb", vec!["She answered politely."]),

            // More common nouns
            ("money", "a medium of exchange in coins and notes", "noun", vec!["He saved his money."]),
            ("school", "an institution for educating children", "noun", vec!["The school opens at eight."]),
            ("family", "a group of related people", "noun", vec!["My family is large."]),
            ("car", "a road vehicle powered by an engine", "noun", vec!["She drives a red car."]),
            ("dog", "a domesticated carnivorous mammal", "noun", vec!["The dog barked loudly."]),
            ("road", "a wide way for vehicles to travel on", "noun", vec!["The road was busy."]),
            ("river", "a large natural stream of water", "noun", vec!["Fish swim in the river."]),
            ("mountain", "a large natural elevation of land", "noun", vec!["They climbed the mountain."]),
            ("music", "vocal or instrumental sounds combined for beauty", "noun", vec!["She loves music."]),
            ("light", "the natural agent that makes things visible", "noun", vec!["Turn on the light."]),
            ("problem", "a matter that is difficult to deal with", "noun", vec!["We solved the problem."]),
            ("question", "a sentence worded to elicit information", "noun", vec!["Ask your question."]),
            ("answer", "a response to a question", "noun", vec!["I know the answer."]),
            ("story", "an account of events, real or imagined", "noun", vec!["Tell me a story."]),

            // More common adjectives
            ("happy", "feeling or showing pleasure", "adjective", vec!["She is happy."]),
            ("dark", "with little or no light", "adjective", vec!["The room was dark."]),
            ("bright", "giving out much light", "adjective", vec!["A bright star shone."]),
            ("clean", "free from dirt or marks", "adjective", vec!["Keep your hands clean."]),
            ("dirty", "covered with dirt", "adjective", vec!["His boots were dirty."]),
            ("heavy", "of great weight", "adjective", vec!["The bag is heavy."]),
            ("empty", "containing nothing", "adjective", vec!["The cup is empty."]),
            ("full", "containing as much as possible", "adjective", vec!["The glass is full."]),
            ("young", "having lived for only a short time", "adjective", vec!["A young child played."]),
            ("quiet", "making little or no noise", "adjective", vec!["Please be quiet."]),
            ("loud", "producing much noise", "adjective", vec!["The music was loud."]),
            ("kind", "considerate and generous", "adjective", vec!["She is kind to animals."]),
            ("brave", "ready to face danger", "adjective", vec!["The brave soldier advanced."]),
            ("angry", "feeling or showing strong displeasure", "adjective", vec!["He was angry."]),
        ];
        
        for (word, def, pos, examples) in meanings {
            let string_examples: Vec<String> = examples.into_iter().map(|s| s.to_string()).collect();
            
            self.meanings.insert(word.to_string(), WordMeaning {
                word: word.to_string(),
                definition: def.to_string(),
                part_of_speech: pos.to_string(),
                examples: string_examples,
            });
        }
    }
    
    pub fn get(&self, word: &str) -> Option<String> {
        self.meanings.get(word).map(|m| m.definition.clone())
    }
    
    pub fn get_full(&self, word: &str) -> Option<&WordMeaning> {
        self.meanings.get(word)
    }
}
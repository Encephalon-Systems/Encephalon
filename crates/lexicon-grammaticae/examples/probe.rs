use std::io::Read;
use std::time::Instant;
use lexicon_grammaticae::lexicon::Lexicon;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::{Validator, ValidationResult};
fn main() {
    let lx: &'static Lexicon = Box::leak(Box::new({let mut l=Lexicon::new(); l.load_all(); init_patterns(&mut l); l}));
    let v = Validator::new(lx);
    let mut s=String::new(); std::io::stdin().read_to_string(&mut s).unwrap();
    for line in s.lines() { let line=line.trim(); if line.is_empty(){continue;}
        let t=Instant::now(); let r=v.validate(line).result; let ms=t.elapsed().as_millis();
        let m=match r {ValidationResult::Valid=>"VALID",ValidationResult::Warning=>"WARN",ValidationResult::Error=>"INVALID"};
        println!("{m:7} {ms:>6}ms  {line}"); }
}

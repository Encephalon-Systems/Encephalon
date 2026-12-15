//! Loading moves the process's working directory into each pack (Scryer's
//! `use_module/1` is CWD-relative), and the working directory is shared by
//! every thread. Two loads at once used to move it under each other, so one
//! pack resolved its imports against the other's directory — seen as
//! lexi_test unit tests failing one at a time and at random. Loads now take
//! turns; this runs several at once and requires every one to load whole.
use lexicon_enkyklios::KnowledgeBase;

#[test]
fn simultaneous_loads_do_not_move_the_directory_under_each_other() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("knowledge");
    let expected = KnowledgeBase::from_directory(&root).expect("loads alone").all_predicates().len();
    let before = std::env::current_dir().unwrap();
    for _round in 0..3 {
        let loads: Vec<_> = (0..6)
            .map(|_| {
                let root = root.clone();
                std::thread::spawn(move || {
                    KnowledgeBase::from_directory(&root).map(|kb| kb.all_predicates().len()).map_err(|e| e.to_string())
                })
            })
            .collect();
        for load in loads {
            assert_eq!(load.join().unwrap(), Ok(expected));
        }
    }
    assert_eq!(std::env::current_dir().unwrap(), before, "the directory is put back");
}

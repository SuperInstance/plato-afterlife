//! Two notes: one is looked up every third period, one never.
use plato_afterlife::{Afterlife, Tombstone};

fn main() {
    let mut afterlife = Afterlife::new();
    let agent = Tombstone::new(1, "scout", "navigator");
    let ids = afterlife.harvest(
        &agent,
        &[
            "the north channel is shallow".to_string(),
            "the old pier has no lights".to_string(),
        ],
    );
    println!("period  channel  pier");
    for period in 1..=12 {
        afterlife.tick();
        if period % 3 == 0 {
            afterlife.query("channel", 0.5);
        }
        let show = |id: &u64| {
            afterlife.get(*id).map_or("gone".to_string(), |note| {
                if note.forgotten {
                    "forgotten".to_string()
                } else {
                    format!("{:.3}", note.weight)
                }
            })
        };
        println!("{period:>6}  {:>7}  {}", show(&ids[0]), show(&ids[1]));
    }
}

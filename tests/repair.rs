use plato_afterlife::{Afterlife, Tombstone};

#[test]
fn the_configured_forget_threshold_is_used() {
    // Slow model: weight * (1 - rate) each period, forgotten once below the threshold.
    for threshold in [0.01f32, 0.2, 0.5] {
        let mut a = Afterlife::with_config(0.4, 0.3, threshold);
        let id = a.add_ghost("x", 1, "v");
        let mut w = 0.4f32;
        for _ in 0..6 {
            if w >= threshold || w == 0.4 {
                w *= 0.7;
            }
            a.tick();
            assert_eq!(
                a.get(id).unwrap().forgotten,
                w < threshold,
                "{threshold} {w}"
            );
        }
    }
}

#[test]
fn an_unrelated_query_matches_and_boosts_nothing() {
    let mut a = Afterlife::new();
    let id = a.add_ghost("a banana is yellow", 1, "v");
    for q in ["zzz", "", "an", "ban"] {
        assert!(a.query(q, 0.0).is_empty(), "{q:?}");
    }
    assert_eq!(a.get(id).unwrap().access_count, 0);
    assert_eq!(a.query("Banana?", 0.5).len(), 1);
}

#[test]
fn tags_match_whatever_their_case() {
    let mut a = Afterlife::new();
    a.harvest(&Tombstone::new(1, "Alice", "Scout"), &["lesson".into()]);
    assert_eq!(a.query("alice", 0.1).len(), 1);
    assert_eq!(a.query("role:scout", 0.1).len(), 1);
}

#[test]
fn equal_relevance_is_ordered_by_id() {
    let mut a = Afterlife::new();
    let ids: Vec<u64> = (0..20).map(|_| a.add_ghost("same words", 1, "v")).collect();
    let got: Vec<u64> = a.query("same", 0.1).iter().map(|m| m.tile.id).collect();
    assert_eq!(got, ids);
}

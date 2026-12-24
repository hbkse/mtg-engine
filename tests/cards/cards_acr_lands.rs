//! Assassin's Creed (ACR) lands.

use crate::common::*;
use mtg_engine::ability::Keyword;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Abstergo Entertainment: with a target or without, all graveyards go.
#[test]
fn abstergo_entertainment_empties_the_graveyards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ABSTERGO_ENTERTAINMENT])
        .graveyard(P0, &[SOL_RING, BEAR_CUB])
        .graveyard(P1, &[AIR_ELEMENTAL, SOL_RING])
        .build();
    let ring = Target::Object(s.find_in_graveyard(P0, &SOL_RING).unwrap());
    let bear = Target::Object(s.find_in_graveyard(P0, &BEAR_CUB).unwrap());
    let theirs = Target::Object(s.find_in_graveyard(P1, &SOL_RING).unwrap());
    let use_it = |targets| use_ability(&s, P0, &ABSTERGO_ENTERTAINMENT, "historic", targets);
    assert!(use_it(vec![bear]).is_err(), "not historic");
    assert!(use_it(vec![theirs]).is_err(), "your graveyard");
    let none = resolve_top(&use_it(vec![]).unwrap());
    let one = resolve_top(&use_it(vec![ring]).unwrap());
    for s in [&none, &one] {
        assert!(s.player(P0).graveyard.is_empty());
        assert!(s.player(P1).graveyard.is_empty());
    }
    assert!(none.player(P0).hand.is_empty());
    assert!(one.find_in_hand(P0, &SOL_RING).is_some());
    exiled(&one, &ABSTERGO_ENTERTAINMENT);
}

/// Brotherhood Headquarters' coloured mana: Assassin spells, spells with
/// freerunning (whatever cost is paid), and abilities of Assassin sources.
#[test]
fn brotherhood_headquarters_mana_is_restricted() {
    let mana = |spells: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[BROTHERHOOD_HEADQUARTERS])
            .hand(P0, spells)
            .build();
        let land = bf(&s, P0, &BROTHERHOOD_HEADQUARTERS);
        make_blue(&s, land)
    };
    let casts = |card: OracleId, more: u32| {
        let mut s = mana(std::slice::from_ref(&card));
        s.players[0].mana_pool.add(ManaType::Colorless, more);
        try_cast(&s, P0, &card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(casts(HOOKBLADE_VETERAN, 0), "an Assassin spell");
    assert!(casts(EAGLE_VISION, 4), "a spell that has freerunning");
    assert!(!casts(OPT, 0));
    let killer = CardDefinition::creature(
        OracleId::new("test-killer"),
        "Killer",
        "{1}",
        &["Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{U}").unwrap())],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{U}: fly"),
    );
    let mut bear = killer.clone();
    bear.name = "Bear".into();
    bear.subtypes = vec!["Bear".into()];
    let s = Scenario::new()
        .battlefield(P0, &[BROTHERHOOD_HEADQUARTERS])
        .permanent(P0, killer)
        .permanent(P0, bear)
        .build();
    let land = bf(&s, P0, &BROTHERHOOD_HEADQUARTERS);
    let s = make_blue(&s, land);
    let flies = |name| {
        let id = s.find_on_battlefield_named(P0, name).unwrap();
        activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_ok()
    };
    assert!(flies("Killer"));
    assert!(!flies("Bear"));
}

fn make_blue(s: &GameState, land: ObjectId) -> GameState {
    activate_for_mana(s, P0, land, 1, Payment::default(), ManaType::Blue).unwrap()
}

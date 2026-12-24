//! The Lord of the Rings Commander (LTC) multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's tokens of that name (rule 111.4: "Food Token").
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// A free instant: you gain N life.
fn gain(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain"), "Gain", "{0}")
        .spell(vec![], Effect::gain_life(n))
}

fn gain_life(s: &GameState, player: PlayerId) -> GameState {
    settle(&cast(
        s,
        player,
        &OracleId::new("test-gain"),
        vec![],
        Payment::default(),
    ))
}

/// A free creature spell with these types.
fn free_creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        types,
        power,
        toughness,
    )
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// Saruman, the White Hand: amass Orcs X for a noncreature spell's mana
/// value (0 still makes an Army, a 0/0 that dies); not for a creature spell.
#[test]
fn saruman_the_white_hand_amasses_for_noncreature_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SARUMAN_THE_WHITE_HAND])
        .hand(P0, &[MURDER, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .card_in_hand(P0, gain(1))
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(tokens(&s, P0, "Orc Army").is_empty());
    let zero = gain_life(&s, P0);
    assert!(tokens(&zero, P0, "Orc Army").is_empty());
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    let army = tokens(&s, P0, "Orc Army")[0];
    assert_eq!(pt(&s, army), (3, 3));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, army), (4, 4));
    assert_eq!(tokens(&s, P0, "Orc Army").len(), 1);
}

/// Saruman, the White Hand: your Goblins and Orcs have ward {2}, one
/// instance even for a Goblin Orc (ruling); your others don't.
#[test]
fn saruman_the_white_hand_wards_goblins_and_orcs() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[SARUMAN_THE_WHITE_HAND, BEAR_CUB])
        .permanent(P0, free_creature("Both", &["Goblin", "Orc"], 1, 1))
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .build();
    let both = bf(&s, P0, &OracleId::new("test-Both"));
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(bf(&s, P0, &BEAR_CUB))],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(both)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "one ward trigger");
    let s = resolve_top(&s);
    let countered = settle(&pay(&s, P1, None));
    assert!(
        countered
            .object(both)
            .is_some_and(|o| o.is_on_battlefield())
    );
    let paid = settle(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(
        paid.find_in_graveyard(P0, &OracleId::new("test-Both"))
            .is_some()
    );
}

/// The Balrog of Moria dying: exiled if you choose, and then up to one
/// target creature an opponent controls is.
#[test]
fn the_balrog_of_moria_takes_one_with_it() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_BALROG_OF_MORIA, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .build();
    let balrog = bf(&s, P0, &THE_BALROG_OF_MORIA);
    assert!(s.has_keyword(balrog, Keyword::Trample) && s.has_keyword(balrog, Keyword::Haste));
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![obj(balrog)],
        Payment::from_pool(),
    ));
    let no = settle(&option(&s, P0, 0));
    assert!(no.pending.is_none());
    assert!(no.find_in_graveyard(P0, &THE_BALROG_OF_MORIA).is_some());
    let s = option(&s, P0, 1);
    exiled(&s, &THE_BALROG_OF_MORIA);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    for bad in [
        vec![obj(bf(&s, P0, &BEAR_CUB))],
        vec![obj(giant), obj(bears)],
    ] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: bad,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.creatures_controlled_by(P1).len(), 2);
    let s = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    exiled(&s, &HILL_GIANT);
    assert_eq!(s.creatures_controlled_by(P1), vec![bears]);
}

/// The Balrog of Moria cycled: two Treasures, then a card.
#[test]
fn the_balrog_of_moria_cycles_for_treasures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_BALROG_OF_MORIA])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&cycle(&s, P0, &THE_BALROG_OF_MORIA));
    assert_eq!(tokens(&s, P0, "Treasure").len(), 2);
    assert!(s.player(P0).hand.is_empty(), "the trigger resolves first");
    assert_eq!(settle(&s).player(P0).hand.len(), 1);
}

/// Banquet Guests: {1} less for each Food you control (any Food artifact),
/// twice X counters, and a Food makes it indestructible.
#[test]
fn banquet_guests_cost_less_for_food_and_enter_with_twice_x() {
    let start = |colorless: u32| {
        Scenario::new()
            .hand(P0, &[BANQUET_GUESTS])
            .battlefield(P0, &[TOUGH_COOKIE])
            .permanent(P0, food())
            .permanent(P1, food())
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    let cast_for = |s: &GameState, x: u32| {
        let card = s.find_in_hand(P0, &BANQUET_GUESTS).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_for(&start(0), 3).is_err(), "two Foods of yours");
    let s = settle(&cast_for(&start(1), 3).unwrap());
    let guests = bf(&s, P0, &BANQUET_GUESTS);
    assert_eq!((pt(&s, guests), plus_ones(&s, guests)), ((6, 6), 6));
    assert!(s.has_keyword(guests, Keyword::Trample));
    assert!(!s.has_keyword(guests, Keyword::Indestructible));

    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 2);
    let i = ability_index(&s, guests, "indestructible");
    let go = |f: ObjectId| activate(&s, P0, guests, i, vec![], sacrificing(f));
    assert!(go(tokens(&s, P1, "Food")[0]).is_err());
    let s = settle(&go(tokens(&s, P0, "Food")[0]).unwrap());
    assert!(s.has_keyword(guests, Keyword::Indestructible));
    assert!(tokens(&s, P0, "Food").is_empty());
}

/// Bilbo, Birthday Celebrant: each life gain is one more; an opponent's
/// isn't.
#[test]
fn bilbo_birthday_celebrant_gains_one_more() {
    let s = Scenario::new()
        .battlefield(P0, &[BILBO_BIRTHDAY_CELEBRANT])
        .card_in_hand(P0, gain(3))
        .card_in_hand(P0, gain(3))
        .card_in_hand(P1, gain(3))
        .build();
    let s = gain_life(&s, P0);
    assert_eq!(s.player(P0).life, 24);
    let s = gain_life(&s, P0);
    assert_eq!(s.player(P0).life, 28);
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(gain_life(&s, P1).player(P1).life, 23);
}

/// Bilbo, Birthday Celebrant at 111 life: exiled to put any number of
/// creature cards from your library onto the battlefield; not at 110.
#[test]
fn bilbo_birthday_celebrant_throws_the_party_at_111() {
    let start = |life: i32| {
        plenty(Scenario::new(), P0)
            .life(P0, life)
            .battlefield(P0, &[BILBO_BIRTHDAY_CELEBRANT])
            .library(P0, &[BEAR_CUB, SHOCK, SERRA_ANGEL, HILL_GIANT])
            .build()
    };
    let go = |s: &GameState| {
        use_ability(
            s,
            P0,
            &BILBO_BIRTHDAY_CELEBRANT,
            "any number of creature cards",
            vec![],
        )
    };
    assert!(go(&start(110)).is_err());
    let s = settle(&go(&start(111)).unwrap());
    exiled(&s, &BILBO_BIRTHDAY_CELEBRANT);
    let find = |card: OracleId| find_in_library(&s, P0, &card).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find(SHOCK)],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
    let two = settle(&choose(&s, P0, vec![find(BEAR_CUB), find(SERRA_ANGEL)]));
    assert!(two.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(two.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(two.player(P0).library.len(), 2);
    let none = settle(&choose(&s, P0, vec![]));
    assert_eq!(none.player(P0).library.len(), 4);
}

/// Boromir, Gondor's Hope: entering or attacking, a Human or artifact card
/// from the top six, the rest on the bottom.
#[test]
fn boromir_gondors_hope_finds_a_human_or_an_artifact() {
    let top = [
        SHOCK,
        ELITE_VANGUARD,
        SOL_RING,
        BEAR_CUB,
        FOREST,
        FOREST,
        MOUNTAIN,
    ];
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BOROMIR_GONDORS_HOPE])
        .library(P0, &top)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BOROMIR_GONDORS_HOPE,
        vec![],
        Payment::from_pool(),
    ));
    let find = |s: &GameState, card: OracleId| find_in_library(s, P0, &card).unwrap();
    for bad in [
        vec![find(&s, BEAR_CUB)],
        vec![find(&s, ELITE_VANGUARD), find(&s, SOL_RING)],
    ] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: bad,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    assert!(settle(&choose(&s, P0, vec![])).player(P0).hand.is_empty());
    let human = settle(&choose(&s, P0, vec![find(&s, ELITE_VANGUARD)]));
    assert!(human.find_in_hand(P0, &ELITE_VANGUARD).is_some());
    let library = &human.player(P0).library;
    assert_eq!(library.len(), 6);
    assert_eq!(human.object(library[0]).unwrap().card.name, "Mountain");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BOROMIR_GONDORS_HOPE])
        .library(P0, &top)
        .build();
    let boromir = bf(&s, P0, &BOROMIR_GONDORS_HOPE);
    let s = settle(&attack(&s, P0, &[boromir], P1));
    let s = settle(&choose(&s, P0, vec![find(&s, SOL_RING)]));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// Farmer Cotton: X Halflings and X Foods, X as he was cast; none for X = 0.
#[test]
fn farmer_cotton_brings_halflings_and_food() {
    let game = |x: u32| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[FARMER_COTTON])
            .build();
        let s = settle(&cast_x(
            &s,
            P0,
            &FARMER_COTTON,
            vec![],
            x,
            Payment::from_pool(),
        ));
        assert_eq!(pt(&s, bf(&s, P0, &FARMER_COTTON)), (1, 1));
        (
            tokens(&s, P0, "Halfling").len(),
            tokens(&s, P0, "Food").len(),
        )
    };
    assert_eq!(game(3), (3, 3));
    assert_eq!(game(0), (0, 0));
}

fn grima_hits(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIMA_SARUMANS_FOOTMAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, library)
        .build();
    let grima = bf(&s, P0, &GRIMA_SARUMANS_FOOTMAN);
    assert!(s.cant_be_blocked(grima));
    let s = hit_unblocked(&s, grima);
    assert_eq!(s.player(P1).life, 19);
    settle(&s)
}

/// Gríma, Saruman's Footman: their first instant or sorcery card, cast free
/// as the ability resolves; the others go to the bottom.
#[test]
fn grima_sarumans_footman_casts_their_spell() {
    let s = grima_hits(&[BEAR_CUB, FOREST, LIGHTNING_BOLT, SERRA_ANGEL]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let cast = settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(cast.player(P1).life, 16);
    assert!(cast.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(exiled_owned_by(&cast, P1).is_empty());
    assert_eq!(cast.player(P1).library.len(), 3);
    let top = cast.player(P1).library[0];
    assert_eq!(cast.object(top).unwrap().card.name, "Serra Angel");
    // Declined, it goes to the bottom with the others.
    let no = settle(&option(&s, P0, 0));
    assert_eq!(no.player(P1).library.len(), 4);
    assert!(exiled_owned_by(&no, P1).is_empty());
}

/// Gríma's ruling: with no instant or sorcery card, their whole library is
/// exiled and becomes their library again.
#[test]
fn grima_sarumans_footman_finds_nothing() {
    let s = grima_hits(&[BEAR_CUB, FOREST, SERRA_ANGEL]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(exiled_owned_by(&s, P1).is_empty());
}

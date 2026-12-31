//! Behaviour tests for the red Legends (LEG) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Caverns of Despair: no more than two creatures attack, or block, each
/// combat, whoever controls them; a creature that must attack may stay home
/// when two others do (508.1d).
#[test]
fn caverns_of_despair_allows_two() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVERNS_OF_DESPAIR])
        .battlefield(P0, &[BATTLE_MAD_RONIN; 3])
        .battlefield(P1, &[GRIZZLY_BEARS; 3])
        .build();
    let s = to_declare_attackers(&s);
    let of = |s: &GameState, p, name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let ronin = of(&s, P0, "Battle-Mad Ronin");
    assert!(try_declare_attack(&s, P0, &ronin, P1).is_err());
    assert!(
        try_declare_attack(&s, P0, &ronin[..1], P1).is_err(),
        "two are able to"
    );
    let s = to_declare_blockers(&attack(&s, P0, &ronin[..2], P1));
    let bears = of(&s, P1, "Grizzly Bears");
    let blocks: Vec<_> = bears.iter().map(|b| (*b, ronin[0])).collect();
    assert!(try_declare_blocks(&s, P1, &blocks).is_err());
    assert!(try_declare_blocks(&s, P1, &blocks[..2]).is_ok());
}

/// Chain Lightning: the controller of a permanent it kills may pay; if the
/// target is illegal nothing happens and nobody may copy it (rulings).
#[test]
fn chain_lightning_is_copied_by_whoever_it_hit() {
    let s = Scenario::new()
        .hand(P0, &[CHAIN_LIGHTNING])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let bears = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let s = cast(&s, P0, &CHAIN_LIGHTNING, vec![bears], Payment::from_pool());
    let asked = resolve_top(&s);
    let red = |s: &GameState| pay(s, P1, Some(Payment::from_pool()));
    let copied = choose_targets(&option(&red(&asked), P1, 1), P1, vec![Target::Player(P0)]);
    let copied = resolve_top(&copied);
    assert_eq!(copied.player(P0).life, 17);
    assert!(copied.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &UNSUMMON, vec![bears], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

#[test]
fn backdraft_deals_half_of_what_the_sorcery_did() {
    let s = Scenario::new()
        .hand(P0, &[LAVA_AXE])
        .hand(P1, &[BACKDRAFT])
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Red, 2)
        .build();
    let none = act(&s, GameAction::pass(P0));
    let none = resolve_top(&cast(&none, P1, &BACKDRAFT, vec![], Payment::from_pool()));
    assert_eq!(none.player(P0).life, 20);
    let s = cast(
        &s,
        P0,
        &LAVA_AXE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = act(&resolve_top(&s), GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &BACKDRAFT, vec![], Payment::from_pool()));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 15));
}

#[test]
fn quarum_trench_gnomes_turn_a_plains_mana_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[QUARUM_TRENCH_GNOMES, PLAINS])
        .build();
    let plains = bf(&s, P0, &PLAINS);
    let s = use_ability(
        &s,
        P0,
        &QUARUM_TRENCH_GNOMES,
        "Plains",
        vec![Target::Object(plains)],
    )
    .unwrap();
    let s = act(
        &resolve_top(&s),
        GameAction::activate(P0, plains, 0).build(),
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 0);
}

#[test]
fn firestorm_phoenix_cant_be_replayed_before_its_owners_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[FIRESTORM_PHOENIX])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = s.mana(P0, ManaType::Red, 6).build();
    let phoenix = Target::Object(bf(&s, P0, &FIRESTORM_PHOENIX));
    let black = Payment {
        pool: Some(vec![0, 1, 2]),
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &MURDER, vec![phoenix], black));
    assert!(s.find_in_hand(P0, &FIRESTORM_PHOENIX).is_some());
    let again = try_cast(&s, P0, &FIRESTORM_PHOENIX, vec![], Payment::from_pool());
    assert!(again.is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let mut s = s;
    let lands = Scenario::new().battlefield(P0, &[MOUNTAIN; 6]).add_to(&s);
    s = lands;
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&MOUNTAIN))
        .map(|o| o.id)
        .collect();
    assert!(try_cast(&s, P0, &FIRESTORM_PHOENIX, vec![], Payment::tap(&mountains)).is_ok());
}

#[test]
fn blazing_effigy_adds_what_other_effigies_dealt() {
    let s = Scenario::new()
        .hand(P0, &[MURDER, MURDER])
        .battlefield(P0, &[BLAZING_EFFIGY, BLAZING_EFFIGY])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Black, 6)
        .build();
    let effigies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&BLAZING_EFFIGY))
        .map(|o| o.id)
        .collect();
    let target = |id| vec![Target::Object(id)];
    let s = cast(&s, P0, &MURDER, target(effigies[0]), Payment::from_pool());
    let s = choose_targets(&resolve_top(&s), P0, target(effigies[1]));
    let s = resolve_top(&s);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = choose_targets(&s, P0, target(wurm));
    let s = resolve_top(&s);
    // 3 plus the 3 the first one dealt: lethal for a 6/4.
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_none());
}

#[test]
fn glyph_of_destruction_burns_the_wall_out() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRAW_WURM])
        .hand(P1, &[GLYPH_OF_DESTRUCTION])
        .battlefield(P1, &[WALL_OF_AIR, MOUNTAIN])
        .build();
    let wurm = bf(&s, P0, &CRAW_WURM);
    let wall = bf(&s, P1, &WALL_OF_AIR);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = block(
        &to_declare_blockers(&attack(&s, P0, &[wurm], P1)),
        P1,
        wall,
        wurm,
    );
    let s = act(&s, GameAction::pass(P0));
    let target = vec![Target::Object(wall)];
    let s = resolve_top(&cast(
        &s,
        P1,
        &GLYPH_OF_DESTRUCTION,
        target,
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.power(wall), Some(11));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_none());
    assert_eq!(
        (s.power(wall), s.object(wall).unwrap().damage),
        (Some(1), 0)
    );
    assert!(
        through_end_step(&s)
            .find_on_battlefield(P1, &WALL_OF_AIR)
            .is_none()
    );
}

/// Land's Edge deals 2 damage if the card discarded for it was a land card,
/// and any player may use it.
#[test]
fn lands_edge_throws_lands() {
    for (discarded, life) in [(FOREST, 18), (GRIZZLY_BEARS, 20)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[LANDS_EDGE])
            .hand(P1, std::slice::from_ref(&discarded))
            .build();
        let edge = bf(&s, P0, &LANDS_EDGE);
        let pay = Payment {
            additional: vec![AdditionalCost::Discard(s.player(P1).hand[0])],
            ..Payment::default()
        };
        let s = activate(&s, P1, edge, 0, vec![Target::Player(P0)], pay).unwrap();
        assert_eq!(resolve_top(&s).player(P0).life, life);
    }
}

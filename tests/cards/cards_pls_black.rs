//! Behaviour tests for the black Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn c11b_pay(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// Bog Down: two discards, or three (not five) when two lands are
/// sacrificed.
#[test]
fn bog_down_discards_two_or_three() {
    let s = Scenario::new()
        .hand(P0, &[BOG_DOWN])
        .battlefield(P0, &[SWAMP, SWAMP])
        .unknown_hand(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let lands: Vec<ObjectId> = s.permanents_controlled_by(P0);
    let cast_with = |additional| {
        let s = resolve_top(&cast(
            &s,
            P0,
            &BOG_DOWN,
            vec![Target::Player(P1)],
            c11b_pay(additional),
        ));
        let n = if s.permanents_controlled_by(P0).is_empty() {
            3
        } else {
            2
        };
        let picked = s.player(P1).hand.iter().take(n).copied().collect();
        choose(&s, P1, picked)
    };
    assert_eq!(cast_with(vec![]).player(P1).hand.len(), 3);
    assert!(
        try_cast(
            &s,
            P0,
            &BOG_DOWN,
            vec![Target::Player(P1)],
            c11b_pay(vec![
                AdditionalCost::Kicker { times: 1 },
                AdditionalCost::Sacrifice(lands[0]),
            ])
        )
        .is_err()
    );
    let kicked = cast_with(vec![
        AdditionalCost::Kicker { times: 1 },
        AdditionalCost::Sacrifice(lands[0]),
        AdditionalCost::Sacrifice(lands[1]),
    ]);
    assert_eq!(kicked.player(P1).hand.len(), 2);
}

/// Dark Suspicions: at the opponent's upkeep they lose their hand size minus
/// yours; never gain.
#[test]
fn dark_suspicions_drains_the_hand_difference() {
    for (mine, theirs, life) in [(1, 4, 17), (3, 1, 20)] {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[DARK_SUSPICIONS])
            .unknown_hand(P0, mine)
            .unknown_hand(P1, theirs)
            .unknown_library(P1, 2)
            .build();
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        let s = resolve_stack(&s);
        assert_eq!(s.player(P1).life, life);
        assert_eq!(s.player(P0).life, 20);
    }
}

/// Death Bomb: a creature is sacrificed to cast it; the nonblack target dies
/// despite regeneration and its controller loses 2.
#[test]
fn death_bomb_destroys_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[DEATH_BOMB])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BLACK_KNIGHT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let knight = s.find_on_battlefield(P1, &BLACK_KNIGHT).unwrap();
    let pay = || c11b_pay(vec![AdditionalCost::Sacrifice(bears)]);
    assert!(
        try_cast(
            &s,
            P0,
            &DEATH_BOMB,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &DEATH_BOMB, vec![Target::Object(knight)], pay()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEATH_BOMB,
        vec![Target::Object(giant)],
        pay(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// Exotic Disease: drains by your domain.
#[test]
fn exotic_disease_drains_by_domain() {
    let s = Scenario::new()
        .hand(P0, &[EXOTIC_DISEASE])
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[PLAINS, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXOTIC_DISEASE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Morgue Toad: sacrificed for {U}{R}.
#[test]
fn morgue_toad_makes_blue_and_red() {
    let s = Scenario::new().battlefield(P0, &[MORGUE_TOAD]).build();
    let toad = s.find_on_battlefield(P0, &MORGUE_TOAD).unwrap();
    let s = act(&s, GameAction::activate(P0, toad, 0).build());
    assert!(s.find_in_graveyard(P0, &MORGUE_TOAD).is_some());
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 2);
}

fn c11b_battlemage(kicks: &[usize]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[NIGHTSCAPE_BATTLEMAGE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, BLACK_KNIGHT, FOREST])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let additional = kicks.iter().map(|k| AdditionalCost::KickerAt(*k)).collect();
    resolve_top(&cast(
        &s,
        P0,
        &NIGHTSCAPE_BATTLEMAGE,
        vec![],
        c11b_pay(additional),
    ))
}

/// Nightscape Battlemage: the blue kicker returns up to two nonblack
/// creatures, the red one destroys a land.
#[test]
fn nightscape_battlemage_triggers_by_kicker() {
    let none = c11b_battlemage(&[]);
    assert!(none.stack.is_empty() && none.pending.is_none());

    let blue = c11b_battlemage(&[0]);
    let id = |s: &GameState, c| s.find_on_battlefield(P1, &c).unwrap();
    let knight = id(&blue, BLACK_KNIGHT);
    assert!(
        apply(
            &blue,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(knight)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let targets = vec![
        Target::Object(id(&blue, HILL_GIANT)),
        Target::Object(id(&blue, GRIZZLY_BEARS)),
    ];
    let done = resolve_stack(&choose_targets(&blue, P0, targets));
    assert_eq!(done.player(P1).hand.len(), 2);

    let red = c11b_battlemage(&[1]);
    let forest = id(&red, FOREST);
    let red = if red.pending.is_some() {
        choose_targets(&red, P0, vec![Target::Object(forest)])
    } else {
        red
    };
    let red = resolve_stack(&red);
    assert!(red.find_in_graveyard(P1, &FOREST).is_some());
    assert!(red.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

// ----- Noxious Vapors -----

/// Each player keeps one card of each color and their lands; a card of two
/// colors may be chosen for both, and a colorless card for none.
#[test]
fn noxious_vapors_keeps_one_card_of_each_color() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{B}")
        .hand(P0, &[NOXIOUS_VAPORS, SOL_RING, FOREST])
        .hand(
            P1,
            &[WATCHWOLF, GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT, ISLAND],
        )
        .build();
    let hand = |c: &OracleId| s.find_in_hand(P1, c).unwrap();
    let (wolf, bears, angel) = (hand(&WATCHWOLF), hand(&GRIZZLY_BEARS), hand(&SERRA_ANGEL));
    let s = choices_cast(&s, &NOXIOUS_VAPORS, vec![]);
    // The only red card is chosen without asking; white and green are asked.
    let s = choose(&s, P1, vec![wolf]);
    let both = choose(&s, P1, vec![wolf]);
    assert!(both.pending.is_none());
    assert_eq!(both.player(P0).hand.len(), 1, "the Forest");
    assert!(both.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(both.find_in_hand(P1, &WATCHWOLF).is_some());
    assert!(both.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(both.find_in_hand(P1, &ISLAND).is_some());
    assert!(!both.player(P1).hand.contains(&bears) && !both.player(P1).hand.contains(&angel));
    let each = choose(&s, P1, vec![bears]);
    assert_eq!(each.player(P1).hand.len(), 4);
}

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Phyrexian Scuta: its kicker is 3 life, which can't be paid with less.
#[test]
fn costs_phyrexian_scuta_kicked_with_life() {
    let run = |kickers: &[usize], life: i32| {
        let s = Scenario::new()
            .life(P0, life)
            .hand(P0, &[PHYREXIAN_SCUTA])
            .mana(P0, ManaType::Black, 4)
            .build();
        try_cast(&s, P0, &PHYREXIAN_SCUTA, vec![], costs_kick(kickers)).map(|s| {
            let s = resolve_top(&s);
            let id = s.find_on_battlefield(P0, &PHYREXIAN_SCUTA).unwrap();
            (costs_pt(&s, id), s.player(P0).life)
        })
    };
    assert_eq!(run(&[], 20), Ok(((3, 3), 20)));
    assert_eq!(run(&[0], 20), Ok(((5, 5), 17)));
    assert!(run(&[0], 2).is_err());
}

fn cards_12_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_12_activate(s: &GameState, source: ObjectId, targets: Vec<Target>) -> GameState {
    let index = ability_index(s, source, "{");
    activate(s, P0, source, index, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn nightscape_familiar_costs() {
    let can_cast = |board: &[OracleId], card: &OracleId, mana: &str, targets: Vec<Target>| {
        let s = pool_for(Scenario::new().battlefield(P0, board), P0, mana)
            .hand(P0, std::slice::from_ref(card))
            .build();
        try_cast(&s, P0, card, targets, Payment::from_pool()).is_ok()
    };
    let one = [NIGHTSCAPE_FAMILIAR];
    let two = [NIGHTSCAPE_FAMILIAR, NIGHTSCAPE_FAMILIAR];
    // Red and blue spells cost {1} less.
    assert!(!can_cast(&[], &HILL_GIANT, "{2}{R}", vec![]));
    assert!(can_cast(&one, &HILL_GIANT, "{2}{R}", vec![]));
    assert!(can_cast(&one, &AIR_ELEMENTAL, "{2}{U}{U}", vec![]));
    // The effect is cumulative, but never touches coloured mana.
    assert!(can_cast(&two, &HILL_GIANT, "{1}{R}", vec![]));
    assert!(!can_cast(&two, &AIR_ELEMENTAL, "{3}{U}", vec![]));
    // A blue and red spell costs {1} less, not {2}.
    let face = || vec![Target::Player(P1), Target::Player(P1)];
    assert!(can_cast(&one, &ELECTROLYZE, "{U}{R}", face()));
    assert!(!can_cast(&[], &ELECTROLYZE, "{U}{R}", face()));
    // Not green spells.
    assert!(!can_cast(&one, &GRIZZLY_BEARS, "{G}", vec![]));
}

#[test]
fn nightscape_familiar_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTSCAPE_FAMILIAR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let familiar = cards_12_bf(&s, P0, &NIGHTSCAPE_FAMILIAR);
    // Untapped and undamaged: the ability may still be activated.
    let s = resolve_top(&cards_12_activate(&s, familiar, vec![]));
    assert!(!s.object(familiar).unwrap().tapped);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(familiar)],
        Payment::from_pool(),
    ));
    assert!(s.object(familiar).unwrap().tapped);
}

#[test]
fn phyrexian_bloodstock_destroys_a_white_creature_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_BLOODSTOCK])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .attached(P1, &REGENERATION, P1, &SAVANNAH_LIONS)
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let stock = cards_12_bf(&s, P0, &PHYREXIAN_BLOODSTOCK);
    let lions = cards_12_bf(&s, P1, &SAVANNAH_LIONS);
    let aura = cards_12_bf(&s, P1, &REGENERATION);
    // A regeneration shield doesn't help: it can't be regenerated.
    let s = act(&s, GameAction::pass(P0));
    let s = activate(
        &s,
        P1,
        aura,
        ability_index(&s, aura, "Regenerate"),
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(stock)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bears = cards_12_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_hand(P0, &PHYREXIAN_BLOODSTOCK).is_some());
    assert!(s.object(lions).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Activates Planeswalker's Scorn at Hill Giant's toughness, the opponent
/// holding `hand`.
fn cards_12_scorn(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[PLANESWALKERS_SCORN])
        .battlefield(P1, &[CRAW_WURM])
        .hand(P1, hand)
        .mana(P0, ManaType::Black, 4)
        .build();
    let scorn = cards_12_bf(&s, P0, &PLANESWALKERS_SCORN);
    let wurm = cards_12_bf(&s, P1, &CRAW_WURM);
    resolve_top(&cards_12_activate(
        &s,
        scorn,
        vec![Target::Player(P1), Target::Object(wurm)],
    ))
}

#[test]
fn planeswalkers_scorn_shrinks_by_the_revealed_mana_value() {
    let s = cards_12_scorn(&[GRIZZLY_BEARS]);
    let wurm = cards_12_bf(&s, P1, &CRAW_WURM);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(4), Some(2)));
}

#[test]
fn planeswalkers_scorn_with_an_empty_hand_does_nothing() {
    let s = cards_12_scorn(&[]);
    let wurm = cards_12_bf(&s, P1, &CRAW_WURM);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(6), Some(4)));
}

#[test]
fn planeswalkers_scorn_is_sorcery_speed_and_targets_an_opponent() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[PLANESWALKERS_SCORN])
            .battlefield(P1, &[CRAW_WURM])
            .mana(P0, ManaType::Black, 4)
    };
    let try_it = |s: &GameState, player: PlayerId| {
        let scorn = cards_12_bf(s, P0, &PLANESWALKERS_SCORN);
        let wurm = cards_12_bf(s, P1, &CRAW_WURM);
        activate(
            s,
            P0,
            scorn,
            ability_index(s, scorn, "reveals"),
            vec![Target::Player(player), Target::Object(wurm)],
            Payment::from_pool(),
        )
    };
    assert!(try_it(&base().build(), P1).is_ok());
    assert!(try_it(&base().build(), P0).is_err());
    let theirs = base().active_player(P1).build();
    assert!(try_it(&act(&theirs, GameAction::pass(P1)), P1).is_err());
}

#[test]
fn shriek_of_dread_gives_fear() {
    let blockable = |blocker: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, std::slice::from_ref(blocker))
            .hand(P0, &[SHRIEK_OF_DREAD])
            .mana(P0, ManaType::Black, 2)
            .build();
        let bears = cards_12_bf(&s, P0, &GRIZZLY_BEARS);
        let wall = cards_12_bf(&s, P1, blocker);
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHRIEK_OF_DREAD,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
        try_declare_blocks(&s, P1, &[(wall, bears)]).is_ok()
    };
    assert!(!blockable(&HILL_GIANT));
    assert!(blockable(&DRUDGE_SKELETONS));
    assert!(blockable(&ORNITHOPTER));
}

#[test]
fn sinister_strength_pumps_and_recolours() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SINISTER_STRENGTH])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = cards_12_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SINISTER_STRENGTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(3)));
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Black]);
}

#[test]
fn volcano_imp_gains_first_strike_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLCANO_IMP])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let imp = cards_12_bf(&s, P0, &VOLCANO_IMP);
    let first_strike = |s: &GameState| s.has_keyword(imp, Keyword::FirstStrike);
    assert!(!first_strike(&s));
    let s = resolve_top(&cards_12_activate(&s, imp, vec![]));
    assert!(first_strike(&s));
    let s = through_end_step(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!first_strike(&s));
}

/// Both players choose from their own hands, and what either chose stays
/// (101.4).
#[test]
fn noxious_vapors_asks_both_players() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{B}")
        .hand(P0, &[NOXIOUS_VAPORS, GRIZZLY_BEARS, ELVISH_VISIONARY])
        .hand(P1, &[HILL_GIANT, SHOCK])
        .build();
    let hand = |p, c: &OracleId| s.find_in_hand(p, c).unwrap();
    let (bears, shock) = (hand(P0, &GRIZZLY_BEARS), hand(P1, &SHOCK));
    let s = choices_cast(&s, &NOXIOUS_VAPORS, vec![]);
    let s = choose(&s, P0, vec![bears]);
    let s = choose(&s, P1, vec![shock]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.to_vec(), vec![bears]);
    assert_eq!(s.player(P1).hand.to_vec(), vec![shock]);
}

//! Behaviour tests for the white Zendikar (ZEN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Casts `card` from P0's hand, resolves it and its enters trigger up to the
/// first decision.
fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn kicked(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times }],
        ..Payment::from_pool()
    }
}

/// Armament Master: other Kor creatures you control get +2/+2 for each
/// Equipment attached to it (not itself, not non-Kor creatures).
#[test]
fn armament_master_pumps_other_kor() {
    let build = |scimitars: usize| {
        let mut sc = Scenario::new().battlefield(P0, &[KOR_SKYFISHER, GRIZZLY_BEARS]);
        sc = sc.battlefield(P0, &[ARMAMENT_MASTER]);
        for _ in 0..scimitars {
            sc = sc.attached(P0, &LEONIN_SCIMITAR, P0, &ARMAMENT_MASTER);
        }
        sc.build()
    };
    let s = build(0);
    let fisher = bf(&s, P0, &KOR_SKYFISHER);
    assert_eq!((s.power(fisher), s.toughness(fisher)), (Some(2), Some(3)));
    let s = build(1);
    let fisher = bf(&s, P0, &KOR_SKYFISHER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let master = bf(&s, P0, &ARMAMENT_MASTER);
    assert_eq!((s.power(fisher), s.toughness(fisher)), (Some(4), Some(5)));
    assert_eq!(s.power(bears), Some(2));
    // Itself: only the Scimitar's +1/+1.
    assert_eq!((s.power(master), s.toughness(master)), (Some(3), Some(3)));
}

/// Arrow Volley Trap: {1}{W} instead only with four or more attackers; 5
/// damage divided among attacking creatures.
#[test]
fn arrow_volley_trap_needs_four_attackers() {
    let setup = |n: usize| {
        let pool = [SAVANNAH_LIONS, SAVANNAH_LIONS, GRIZZLY_BEARS, GRIZZLY_BEARS];
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &pool[..n])
            .hand(P0, &[ARROW_VOLLEY_TRAP])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let ids: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P1)
            .map(|o| o.id)
            .collect();
        let s = attack(&s, P1, &ids, P0);
        (act(&s, GameAction::pass(P1)), ids)
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let (s, ids) = setup(3);
    assert!(
        try_cast(
            &s,
            P0,
            &ARROW_VOLLEY_TRAP,
            vec![Target::Object(ids[0]); 5],
            alt.clone()
        )
        .is_err()
    );
    let (s, ids) = setup(4);
    // 1 to each Lion, 3 to a Bears (the targets repeat to divide the damage).
    let lions: Vec<ObjectId> = ids
        .iter()
        .copied()
        .filter(|i| s.object(*i).unwrap().card.name == "Savannah Lions")
        .collect();
    let bears: Vec<ObjectId> = ids
        .iter()
        .copied()
        .filter(|i| s.object(*i).unwrap().card.name == "Grizzly Bears")
        .collect();
    let targets = vec![
        Target::Object(lions[0]),
        Target::Object(lions[1]),
        Target::Object(bears[0]),
        Target::Object(bears[0]),
        Target::Object(bears[0]),
    ];
    let t = resolve_stack(
        &try_cast(&s, P0, &ARROW_VOLLEY_TRAP, targets, alt).expect("alternative cost allowed"),
    );
    assert!(t.object(lions[0]).is_none() && t.object(lions[1]).is_none());
    assert!(t.object(bears[0]).is_none());
    assert!(t.object(bears[1]).is_some());
}

/// Bold Defense: +1/+1 for your creatures; kicked, +2/+2 and first strike
/// instead (creatures you control as it resolves only).
#[test]
fn bold_defense_kicked_and_not() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BOLD_DEFENSE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(&cast(&s, P0, &BOLD_DEFENSE, vec![], Payment::from_pool()));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    assert!(!t.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(t.power(giant), Some(3));
    let t = resolve_top(&cast(&s, P0, &BOLD_DEFENSE, vec![], kicked(1)));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(4), Some(4)));
    assert!(t.has_keyword(bears, Keyword::FirstStrike));
    assert!(!t.has_keyword(giant, Keyword::FirstStrike));
}

/// Caravan Hurda: a 1/5 with lifelink.
#[test]
fn caravan_hurda_gains_life() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CARAVAN_HURDA])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let h = bf(&s, P0, &CARAVAN_HURDA);
    assert_eq!((s.power(h), s.toughness(h)), (Some(1), Some(5)));
    let t = advance_until(&attack(&s, P0, &[h], P1), |s| {
        s.turn.step == Step::EndOfCombat
    });
    assert_eq!((t.player(P0).life, t.player(P1).life), (21, 19));
}

/// Celestial Mantle: +3/+3; combat damage to a player doubles its
/// controller's life total.
#[test]
fn celestial_mantle_doubles_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CELESTIAL_MANTLE])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 3)
        .life(P0, 14)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &CELESTIAL_MANTLE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(5)));
    let t = attack(&to_declare_attackers(&t), P0, &[bears], P1);
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = settle(&t);
    assert_eq!(t.player(P1).life, 15);
    assert_eq!(t.player(P0).life, 28);
}

/// Cliff Threader: mountainwalk (unblockable while the defender has a
/// Mountain).
#[test]
fn cliff_threader_has_mountainwalk() {
    let run = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CLIFF_THREADER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P1, theirs)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let a = bf(&s, P0, &CLIFF_THREADER);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let t = advance_until(&attack(&s, P0, &[a], P1), |s| {
            s.turn.step == Step::DeclareBlockers
        });
        try_declare_blocks(&t, P1, &[(bears, a)]).is_ok()
    };
    assert!(run(&[FOREST]));
    assert!(!run(&[MOUNTAIN]));
}

/// Conqueror's Pledge: six Kor Soldier tokens; kicked {6}, twelve.
#[test]
fn conquerors_pledge_makes_six_or_twelve() {
    let s = Scenario::new()
        .hand(P0, &[CONQUERORS_PLEDGE])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &CONQUERORS_PLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&t, P0, "Kor Soldier Token").len(), 6);
    let t = resolve_top(&cast(&s, P0, &CONQUERORS_PLEDGE, vec![], kicked(1)));
    let soldiers = named(&t, P0, "Kor Soldier Token");
    assert_eq!(soldiers.len(), 12);
    assert_eq!(
        (t.power(soldiers[0]), t.toughness(soldiers[0])),
        (Some(1), Some(1))
    );
}

/// Devout Lightcaster: protection from black; when it enters it exiles
/// target black permanent (mandatory, so none to target means no trigger).
#[test]
fn devout_lightcaster_exiles_a_black_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[ROTTING_RATS, GRIZZLY_BEARS])
        .hand(P0, &[DEVOUT_LIGHTCASTER])
        .mana(P0, ManaType::White, 3)
        .build();
    let rats = bf(&s, P1, &ROTTING_RATS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &DEVOUT_LIGHTCASTER,
        vec![],
        Payment::from_pool(),
    ));
    // The Bears aren't black.
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(rats)]));
    assert!(t.find_on_battlefield(P1, &ROTTING_RATS).is_none());
    assert!(!exiled_owned_by(&t, P1).is_empty());
    let l = bf(&t, P0, &DEVOUT_LIGHTCASTER);
    assert_eq!((t.power(l), t.toughness(l)), (Some(2), Some(2)));
    // No black permanent: no trigger.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEVOUT_LIGHTCASTER])
        .mana(P0, ManaType::White, 3)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &DEVOUT_LIGHTCASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none() && t.stack.is_empty());
}

/// Emeria Angel: flying; landfall: you may make a 1/1 flying Bird.
#[test]
fn emeria_angel_makes_birds_on_landfall() {
    for accept in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[EMERIA_ANGEL])
            .hand(P0, &[PLAINS])
            .build();
        let angel = bf(&s, P0, &EMERIA_ANGEL);
        assert!(s.has_keyword(angel, Keyword::Flying));
        let t = play_land(&s, P0, &PLAINS);
        let t = resolve_top(&t);
        let t = settle(&option(&t, P0, usize::from(accept)));
        let birds = named(&t, P0, "Bird Token");
        assert_eq!(birds.len(), usize::from(accept));
        if accept {
            assert!(t.has_keyword(birds[0], Keyword::Flying));
        }
    }
}

/// Iona, Shield of Emeria: opponents can't cast spells of the color chosen
/// as it enters.
#[test]
fn iona_blocks_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[IONA_SHIELD_OF_EMERIA])
        .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 6)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &IONA_SHIELD_OF_EMERIA,
        vec![],
        Payment::from_pool(),
    ));
    // Red is the fourth color in WUBRG order.
    let t = option(&t, P0, 3);
    assert!(bf(&t, P0, &IONA_SHIELD_OF_EMERIA) != bears);
    let t = act(&t, GameAction::pass(P0));
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &t,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Journey to Nowhere: exile a creature until it leaves; if it leaves before
/// the enters trigger resolves, the creature stays exiled forever.
#[test]
fn journey_to_nowhere_exiles_until_it_leaves() {
    let setup = || {
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[JOURNEY_TO_NOWHERE, NARROW_ESCAPE])
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(&cast(
        &s,
        P0,
        &JOURNEY_TO_NOWHERE,
        vec![],
        Payment::from_pool(),
    ));
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // Bounce the Journey: the Giant returns.
    let journey = bf(&t, P0, &JOURNEY_TO_NOWHERE);
    let u = settle(&cast(
        &t,
        P0,
        &NARROW_ESCAPE,
        vec![Target::Object(journey)],
        Payment::from_pool(),
    ));
    assert!(u.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // Bounced in response to its own enters trigger: exiled for good.
    let s = setup();
    let t = resolve_top(&cast(
        &s,
        P0,
        &JOURNEY_TO_NOWHERE,
        vec![],
        Payment::from_pool(),
    ));
    let t = choose_targets(&t, P0, vec![Target::Object(giant)]);
    let journey = bf(&t, P0, &JOURNEY_TO_NOWHERE);
    let u = settle(&cast(
        &t,
        P0,
        &NARROW_ESCAPE,
        vec![Target::Object(journey)],
        Payment::from_pool(),
    ));
    assert!(u.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(u.find_on_battlefield(P0, &JOURNEY_TO_NOWHERE).is_none());
}

/// Kabira Evangel: whenever it or another Ally enters you may choose a
/// color; your Allies gain protection from it until end of turn.
#[test]
fn kabira_evangel_grants_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[KABIRA_EVANGEL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = cast_and_settle(&s, &KABIRA_EVANGEL, vec![]);
    let t = option(&t, P0, 1);
    let t = settle(&option(&t, P0, 3));
    let k = bf(&t, P0, &KABIRA_EVANGEL);
    let t = act(&t, GameAction::pass(P0));
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(k)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A non-Ally has no protection.
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Declining chooses nothing.
    let t = cast_and_settle(&s, &KABIRA_EVANGEL, vec![]);
    let t = settle(&option(&t, P0, 0));
    let k = bf(&t, P0, &KABIRA_EVANGEL);
    let t = act(&t, GameAction::pass(P0));
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(k)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Kazandu Blademaster (and Makindi Shieldmate, Ondu Cleric): Ally triggers
/// when it or another Ally enters; a non-Ally doesn't trigger it.
#[test]
fn kazandu_blademaster_grows_with_allies() {
    let s = Scenario::new()
        .battlefield(P0, &[KAZANDU_BLADEMASTER])
        .hand(P0, &[ONDU_CLERIC, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let k = bf(&s, P0, &KAZANDU_BLADEMASTER);
    assert!(s.has_keyword(k, Keyword::FirstStrike) && s.has_keyword(k, Keyword::Vigilance));
    let counters = |s: &GameState| s.object(k).unwrap().counter(&CounterKind::PlusOnePlusOne);
    // A non-Ally: nothing.
    let t = cast_and_settle(&s, &GRIZZLY_BEARS, vec![]);
    assert!(t.pending.is_none());
    assert_eq!(counters(&t), 0);
    // An Ally: both Blademaster's and Cleric's triggers want an answer.
    let mut t = cast_and_settle(&s, &ONDU_CLERIC, vec![]);
    for _ in 0..4 {
        if t.pending.is_some() {
            t = settle(&option(&t, P0, 1));
        }
    }
    assert_eq!(counters(&t), 1);
    assert_eq!((t.power(k), t.toughness(k)), (Some(2), Some(2)));
}

/// Makindi Shieldmate: defender 0/3 that grows on Ally arrivals (its own
/// included).
#[test]
fn makindi_shieldmate_grows_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[MAKINDI_SHIELDMATE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = cast_and_settle(&s, &MAKINDI_SHIELDMATE, vec![]);
    let t = settle(&option(&t, P0, 1));
    let m = bf(&t, P0, &MAKINDI_SHIELDMATE);
    assert!(t.has_keyword(m, Keyword::Defender));
    assert_eq!((t.power(m), t.toughness(m)), (Some(1), Some(4)));
}

/// Kor Aeronaut: flying; kicked, a target creature gains flying (an
/// unkicked one has no trigger).
#[test]
fn kor_aeronaut_kicker_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[KOR_AERONAUT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &KOR_AERONAUT, vec![], kicked(1)));
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(bears)]));
    assert!(t.has_keyword(bears, Keyword::Flying));
    let a = bf(&t, P0, &KOR_AERONAUT);
    assert!(t.has_keyword(a, Keyword::Flying));
    let t = resolve_top(&cast(&s, P0, &KOR_AERONAUT, vec![], Payment::from_pool()));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(!t.has_keyword(bears, Keyword::Flying));
}

/// Kor Cartographer: may fetch a Plains tapped.
#[test]
fn kor_cartographer_fetches_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[KOR_CARTOGRAPHER])
        .library(P0, &[FOREST, PLAINS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = cast_and_settle(&s, &KOR_CARTOGRAPHER, vec![]);
    let t = option(&t, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    assert_eq!(candidates.len(), 1);
    let t = choose(&t, P0, candidates);
    let plains = bf(&t, P0, &PLAINS);
    assert!(t.object(plains).unwrap().tapped);
    // Declined.
    let t = cast_and_settle(&s, &KOR_CARTOGRAPHER, vec![]);
    let t = settle(&option(&t, P0, 0));
    assert!(t.find_on_battlefield(P0, &PLAINS).is_none());
}

/// Kor Duelist: double strike only while equipped.
#[test]
fn kor_duelist_double_strikes_when_equipped() {
    let s = Scenario::new().battlefield(P0, &[KOR_DUELIST]).build();
    let d = bf(&s, P0, &KOR_DUELIST);
    assert!(!s.has_keyword(d, Keyword::DoubleStrike));
    let s = Scenario::new()
        .battlefield(P0, &[KOR_DUELIST])
        .attached(P0, &LEONIN_SCIMITAR, P0, &KOR_DUELIST)
        .build();
    let d = bf(&s, P0, &KOR_DUELIST);
    assert!(s.has_keyword(d, Keyword::DoubleStrike));
}

/// Kor Hookmaster: tap an opposing creature; it doesn't untap during its
/// controller's next untap step.
#[test]
fn kor_hookmaster_freezes_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[KOR_HOOKMASTER])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &KOR_HOOKMASTER, vec![], Payment::from_pool()));
    // Only creatures an opponent controls.
    let mine = bf(&t, P0, &KOR_HOOKMASTER);
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    assert!(t.object(giant).unwrap().tapped);
    let t = advance_until(&t, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(t.object(giant).unwrap().tapped);
    assert!(!t.object(bears).unwrap().tapped);
}

/// Kor Outfitter: may attach target Equipment you control to target creature
/// you control (itself included).
#[test]
fn kor_outfitter_attaches_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LEONIN_SCIMITAR])
        .hand(P0, &[KOR_OUTFITTER])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sword = bf(&s, P0, &LEONIN_SCIMITAR);
    let t = resolve_top(&cast(&s, P0, &KOR_OUTFITTER, vec![], Payment::from_pool()));
    let t = choose_targets(&t, P0, vec![Target::Object(sword), Target::Object(bears)]);
    let t = settle(&t);
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(3)));
    // Declined, targeting itself: nothing attaches.
    let t = resolve_top(&cast(&s, P0, &KOR_OUTFITTER, vec![], Payment::from_pool()));
    let outfitter = bf(&t, P0, &KOR_OUTFITTER);
    let t = choose_targets(
        &t,
        P0,
        vec![Target::Object(sword), Target::Object(outfitter)],
    );
    let t = settle(&option(&settle(&t), P0, 0));
    assert_eq!(t.power(outfitter), Some(2));
}

/// Kor Sanctifiers: kicked, destroy target artifact or enchantment.
#[test]
fn kor_sanctifiers_kicker_destroys() {
    let s = Scenario::new()
        .battlefield(P1, &[LEONIN_SCIMITAR, GRIZZLY_BEARS])
        .hand(P0, &[KOR_SANCTIFIERS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sword = bf(&s, P1, &LEONIN_SCIMITAR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &KOR_SANCTIFIERS, vec![], kicked(1)));
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(sword)]));
    assert!(t.find_on_battlefield(P1, &LEONIN_SCIMITAR).is_none());
    // Unkicked: no trigger.
    let t = resolve_top(&cast(
        &s,
        P0,
        &KOR_SANCTIFIERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none() && t.stack.is_empty());
}

/// Kor Skyfisher: flying; returns a permanent you control (itself
/// included) as its enters trigger resolves.
#[test]
fn kor_skyfisher_returns_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[KOR_SKYFISHER])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &KOR_SKYFISHER, vec![], Payment::from_pool()));
    let t = settle(&t);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    let fisher = bf(&t, P0, &KOR_SKYFISHER);
    assert!(t.has_keyword(fisher, Keyword::Flying));
    assert!(candidates.contains(&fisher) && candidates.contains(&bears));
    let u = choose(&t, P0, vec![bears]);
    assert!(u.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // It may bounce itself.
    let v = choose(&t, P0, vec![fisher]);
    assert!(v.find_in_hand(P0, &KOR_SKYFISHER).is_some());
}

/// Landbind Ritual: 2 life per Plains (Plateau is a Plains).
#[test]
fn landbind_ritual_counts_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLATEAU, FOREST])
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[LANDBIND_RITUAL])
        .mana(P0, ManaType::White, 5)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &LANDBIND_RITUAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).life, 24);
}

/// Luminarch Ascension: a quest counter at each opponent's end step if you
/// didn't lose life this turn; {1}{W}: a 4/4 Angel with four counters.
#[test]
fn luminarch_ascension_collects_quest_counters() {
    let quest = CounterKind::Named("quest".into());
    let s = Scenario::new()
        .battlefield(P0, &[LUMINARCH_ASCENSION])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = bf(&s, P0, &LUMINARCH_ASCENSION);
    let t = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    let t = resolve_top(&advance_until(&t, |s| !s.stack.is_empty()));
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.object(a).unwrap().counter(&quest), 1);
    // After losing life this turn: no trigger at the opponent's end step.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LUMINARCH_ASCENSION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let t = advance_until(&t, |s| s.turn.step == Step::End);
    assert!(t.stack.is_empty());
    // Activation needs four counters.
    for (n, ok) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[LUMINARCH_ASCENSION])
            .counters(P0, &LUMINARCH_ASCENSION, quest.clone(), n)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let a = bf(&s, P0, &LUMINARCH_ASCENSION);
        let i = ability_index(&s, a, "Angel");
        let r = activate(&s, P0, a, i, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), ok, "{n} counters");
        if ok {
            let t = settle(&r.unwrap());
            let angels = named(&t, P0, "Angel Token");
            assert_eq!(angels.len(), 1);
            assert_eq!(
                (t.power(angels[0]), t.toughness(angels[0])),
                (Some(4), Some(4))
            );
            assert!(t.has_keyword(angels[0], Keyword::Flying));
        }
    }
}

/// Narrow Escape: return a permanent you control to hand and gain 4 life
/// (not an opponent's permanent).
#[test]
fn narrow_escape_saves_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[NARROW_ESCAPE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &NARROW_ESCAPE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &NARROW_ESCAPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(t.player(P0).life, 24);
}

/// Nimbus Wings: +1/+2 and flying.
#[test]
fn nimbus_wings_gives_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[NIMBUS_WINGS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &NIMBUS_WINGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(3), Some(4)));
    assert!(t.has_keyword(bears, Keyword::Flying));
}

/// Noble Vestige: flying; {T}: prevent the next 1 damage to a player or
/// planeswalker this turn.
#[test]
fn noble_vestige_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[NOBLE_VESTIGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let n = bf(&s, P0, &NOBLE_VESTIGE);
    assert!(s.has_keyword(n, Keyword::Flying));
    let i = ability_index(&s, n, "Prevent");
    let t =
        resolve_top(&activate(&s, P0, n, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    let t = resolve_top(&cast(
        &t,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 18);
}

/// Ondu Cleric: gain life equal to the number of Allies you control as the
/// trigger resolves (it may decline).
#[test]
fn ondu_cleric_gains_life_per_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[KAZANDU_BLADEMASTER])
        .hand(P0, &[ONDU_CLERIC])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mut t = cast_and_settle(&s, &ONDU_CLERIC, vec![]);
    // Two triggers (the Cleric's and the Blademaster's): answer yes to all.
    for _ in 0..4 {
        if t.pending.is_some() {
            t = settle(&option(&t, P0, 1));
        }
    }
    // Two Allies on the battlefield: the Cleric gains 2.
    assert_eq!(t.player(P0).life, 22);
    let mut t = cast_and_settle(&s, &ONDU_CLERIC, vec![]);
    for _ in 0..4 {
        if t.pending.is_some() {
            t = settle(&option(&t, P0, 0));
        }
    }
    assert_eq!(t.player(P0).life, 20);
}

// ----- Rulings ---------------------------------------------------------------

/// Equips the Leonin Scimitar P0 controls to `to` with its equip ability.
fn equip(s: &GameState, to: ObjectId) -> GameState {
    let scimitar = bf(s, P0, &LEONIN_SCIMITAR);
    let i = ability_index(s, scimitar, "Equip");
    resolve_top(
        &activate(
            s,
            P0,
            scimitar,
            i,
            vec![Target::Object(to)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Armament Master with Equipment equipped in play (rule 301.5c): other Kor
/// get +2/+2 once the Scimitar is attached to it, and lose it when the
/// Scimitar moves to another creature.
#[test]
fn armament_master_counts_equipment_equipped_in_play() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMAMENT_MASTER, KOR_SKYFISHER, LEONIN_SCIMITAR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let master = bf(&s, P0, &ARMAMENT_MASTER);
    let fisher = bf(&s, P0, &KOR_SKYFISHER);
    let s = equip(&s, master);
    assert_eq!((s.power(fisher), s.toughness(fisher)), (Some(4), Some(5)));
    let s = equip(&s, fisher);
    assert_eq!((s.power(fisher), s.toughness(fisher)), (Some(3), Some(4)));
}

/// Kor Duelist with Equipment equipped in play: double strike only while
/// equipped.
#[test]
fn kor_duelist_double_strikes_once_equipped_in_play() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_DUELIST, GRIZZLY_BEARS, LEONIN_SCIMITAR])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let duelist = bf(&s, P0, &KOR_DUELIST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(duelist, Keyword::DoubleStrike));
    let s = equip(&s, duelist);
    assert!(s.has_keyword(duelist, Keyword::DoubleStrike));
    let s = equip(&s, bears);
    assert!(!s.has_keyword(duelist, Keyword::DoubleStrike));
}

/// Celestial Mantle (ruling; rule 119.5): doubling a negative life total
/// makes it twice as negative (the player loses that much).
#[test]
fn celestial_mantle_doubles_a_negative_life_total() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLATINUM_ANGEL])
        .attached(P0, &CELESTIAL_MANTLE, P0, &GRIZZLY_BEARS)
        .life(P0, -4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let t = advance_until(&t, |s| !s.stack.is_empty());
    let t = settle(&t);
    assert_eq!(t.player(P1).life, 15);
    assert_eq!(t.player(P0).life, -8);
}

/// Iona, Shield of Emeria: the color is picked by its label (not an
/// assumed option index); opponents can't cast spells of it, multicolored
/// ones included, but its controller can.
#[test]
fn iona_named_color_blocks_multicolored_spells_too() {
    let s = Scenario::new()
        .hand(P0, &[IONA_SHIELD_OF_EMERIA, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_HELIX, GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &IONA_SHIELD_OF_EMERIA,
        vec![],
        Payment::from_pool(),
    ));
    let labels = queries::choice_labels(&t);
    let red = labels
        .iter()
        .position(|l| l.to_lowercase().contains("red"))
        .unwrap_or_else(|| panic!("no red among {labels:?}"));
    let t = option(&t, P0, red);
    assert!(
        try_cast(
            &t,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok(),
        "Iona's controller isn't affected"
    );
    let t = act(&t, GameAction::pass(P0));
    assert!(
        try_cast(
            &t,
            P1,
            &LIGHTNING_HELIX,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "red and white"
    );
    assert!(
        try_cast(
            &t,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Felidar Sovereign (ruling; 603.4): it triggers at 40 or more life but
/// does nothing if the life total is below 40 as it resolves.
#[test]
fn felidar_sovereign_checks_again_on_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[FELIDAR_SOVEREIGN])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .life(P0, 41)
        .step(Step::Untap)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let t = act(&t, GameAction::pass(P0));
    let t = resolve_top(&cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[bf(&t, P1, &MOUNTAIN)]),
    ));
    assert_eq!(t.player(P0).life, 38);
    let t = settle(&t);
    assert_eq!(t.status, GameStatus::InProgress);
}

/// Luminarch Ascension (ruling; 603.4): triggered at the opponent's end
/// step, it puts no counter if you lose life before it resolves.
#[test]
fn luminarch_ascension_life_lost_in_response() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMINARCH_ASCENSION])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = bf(&s, P0, &LUMINARCH_ASCENSION);
    let t = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(t.priority, Some(P1));
    let t = resolve_top(&cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[bf(&t, P1, &MOUNTAIN)]),
    ));
    let mut t = settle(&t);
    if t.pending.is_some() {
        // Were it asked, the answer would be yes.
        t = settle(&option(&t, P0, 1));
    }
    let quest = CounterKind::Named("quest".into());
    assert_eq!(t.object(a).unwrap().counter(&quest), 0);
}

// ----- Pitfall Trap to World Queller -----

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn tap(s: &GameState, player: PlayerId, land: &OracleId, mana: ManaType) -> GameState {
    let id = on_battlefield(s, player, land);
    activate_for_mana(s, player, id, 0, Payment::default(), mana).unwrap()
}

/// Pitfall Trap: destroys an attacking creature without flying; {W} instead of
/// its cost only while exactly one creature is attacking.
#[test]
fn pitfall_trap_needs_exactly_one_attacker_for_its_alternative_cost() {
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[PLAINS])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL])
            .hand(P0, &[PITFALL_TRAP])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 4])
            .build()
    };
    let attack_with = |s: &GameState, ids: &[ObjectId]| {
        let s = to_declare_attackers(s);
        let s = attack(&s, P1, ids, P0);
        let s = act(&s, GameAction::pass(P1));
        tap(&s, P0, &PLAINS, ManaType::White)
    };
    let s = setup();
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let angel = on_battlefield(&s, P1, &SERRA_ANGEL);
    // One attacker: {W} is enough.
    let one = attack_with(&s, &[giant]);
    let done = resolve_top(
        &cast_from(
            &one,
            P0,
            one.find_in_hand(P0, &PITFALL_TRAP).unwrap(),
            vec![Target::Object(giant)],
            alt.clone(),
        )
        .unwrap(),
    );
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // A flying attacker isn't a legal target.
    let flier = attack_with(&s, &[angel]);
    assert!(
        cast_from(
            &flier,
            P0,
            flier.find_in_hand(P0, &PITFALL_TRAP).unwrap(),
            vec![Target::Object(angel)],
            alt.clone()
        )
        .is_err()
    );
    // Two attackers: the alternative cost isn't available.
    let two = attack_with(&s, &[giant, bears]);
    assert!(
        cast_from(
            &two,
            P0,
            two.find_in_hand(P0, &PITFALL_TRAP).unwrap(),
            vec![Target::Object(giant)],
            alt
        )
        .is_err()
    );
}

/// Quest for the Holy Relic: a quest counter (optional) for each creature spell
/// you cast; five counters and a sacrifice find an Equipment and attach it.
#[test]
fn quest_for_the_holy_relic_fetches_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_HOLY_RELIC])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_THE_HOLY_RELIC);
    let counters = |s: &GameState| {
        s.object(quest)
            .unwrap()
            .counters
            .get(&CounterKind::Named("quest".into()))
            .copied()
            .unwrap_or(0)
    };
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger for a noncreature spell");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s), 1);

    // Five counters: search for an Equipment, attach it to a creature you control.
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_HOLY_RELIC, GRIZZLY_BEARS])
        .counters(
            P0,
            &QUEST_FOR_THE_HOLY_RELIC,
            CounterKind::Named("quest".into()),
            5,
        )
        .library(P0, &[FOREST, MAGE_SLAYER, SHOCK])
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_THE_HOLY_RELIC);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let slayer = find_in_library(&s, P0, &MAGE_SLAYER).unwrap();
    let i = ability_index(&s, quest, "Equipment");
    let s = resolve_top(&activate(&s, P0, quest, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![slayer]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        }) => choose(&s, P0, vec![bears]),
        _ => s,
    };
    let slayer = on_battlefield(&s, P0, &MAGE_SLAYER);
    assert_eq!(s.object(slayer).unwrap().attached_to, Some(bears));
    assert!(s.find_in_graveyard(P0, &QUEST_FOR_THE_HOLY_RELIC).is_some());

    // Fewer than five counters: it can't be activated.
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_HOLY_RELIC])
        .counters(
            P0,
            &QUEST_FOR_THE_HOLY_RELIC,
            CounterKind::Named("quest".into()),
            4,
        )
        .library(P0, &[MAGE_SLAYER])
        .build();
    let quest = on_battlefield(&s, P0, &QUEST_FOR_THE_HOLY_RELIC);
    let i = ability_index(&s, quest, "Equipment");
    assert!(activate(&s, P0, quest, i, vec![], Payment::default()).is_err());
}

/// Shepherd of the Lost: flying, first strike, vigilance.
#[test]
fn shepherd_of_the_lost_has_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[SHEPHERD_OF_THE_LOST])
        .build();
    let id = on_battlefield(&s, P0, &SHEPHERD_OF_THE_LOST);
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Vigilance] {
        assert!(s.has_keyword(id, k));
    }
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Shieldmate's Blessing: prevent the next 3 damage to any target this turn.
#[test]
fn shieldmates_blessing_prevents_three_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHIELDMATES_BLESSING, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIELDMATES_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Steppe Lynx: landfall, +2/+2 for each land you control that enters (not an
/// opponent's).
#[test]
fn steppe_lynx_grows_for_each_land() {
    let s = Scenario::new()
        .battlefield(P0, &[STEPPE_LYNX])
        .hand(P0, &[FOREST, ISLAND])
        .hand(P1, &[FOREST])
        .build();
    let lynx = on_battlefield(&s, P0, &STEPPE_LYNX);
    assert_eq!((s.power(lynx), s.toughness(lynx)), (Some(0), Some(1)));
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!((s.power(lynx), s.toughness(lynx)), (Some(2), Some(3)));
}

/// Sunspring Expedition: a quest counter (optional) for each land; remove three
/// and sacrifice: gain 8 life.
#[test]
fn sunspring_expedition_gains_eight_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSPRING_EXPEDITION])
        .hand(P0, &[FOREST])
        .build();
    let exp = on_battlefield(&s, P0, &SUNSPRING_EXPEDITION);
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(
        s.object(exp)
            .unwrap()
            .counters
            .get(&CounterKind::Named("quest".into()))
            .copied(),
        Some(1)
    );

    let s = Scenario::new()
        .battlefield(P0, &[SUNSPRING_EXPEDITION])
        .counters(
            P0,
            &SUNSPRING_EXPEDITION,
            CounterKind::Named("quest".into()),
            3,
        )
        .build();
    let exp = on_battlefield(&s, P0, &SUNSPRING_EXPEDITION);
    let i = ability_index(&s, exp, "gain 8 life");
    let s = resolve_top(&activate(&s, P0, exp, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 28);
    assert!(s.find_in_graveyard(P0, &SUNSPRING_EXPEDITION).is_some());
}

/// Windborne Charge: two target creatures you control get +2/+2 and flying.
#[test]
fn windborne_charge_needs_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[WINDBORNE_CHARGE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &WINDBORNE_CHARGE,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "two different creatures"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINDBORNE_CHARGE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(giant, Keyword::Flying));

    // One creature: it can't be cast.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WINDBORNE_CHARGE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &WINDBORNE_CHARGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// World Queller: at your upkeep you may choose a card type; each player
/// sacrifices a permanent of that type.
#[test]
fn world_queller_makes_everyone_sacrifice() {
    let setup = || {
        Scenario::new()
            .step(Step::Untap)
            .battlefield(P0, &[WORLD_QUELLER, GRIZZLY_BEARS, FOREST])
            .battlefield(P1, &[HILL_GIANT, ISLAND])
            .library(P0, &[FOREST; 6])
            .library(P1, &[FOREST; 6])
            .build()
    };
    let s = setup();
    let queller = on_battlefield(&s, P0, &WORLD_QUELLER);
    let bears = on_battlefield(&s, P0, &GRIZZLY_BEARS);
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Creature is index 2 in CardType::ALL.
    let s = option(&s, P0, 2);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Sacrifice { .. },
            ..
        }) => {
            let pick = if player == P0 { bears } else { giant };
            choose(&s, player, vec![pick])
        }
        _ => s,
    };
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Sacrifice { .. },
            ..
        }) => {
            let pick = if player == P0 { bears } else { giant };
            choose(&s, player, vec![pick])
        }
        _ => s,
    };
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &WORLD_QUELLER).is_some());
    let _ = queller;

    // Declined: nothing is sacrificed.
    let s = setup();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Rulings -----------------------------------------------------------------

/// World Queller (ruling; 101.4): each player chooses in turn, then all the
/// chosen permanents are sacrificed at the same time: "whenever one or
/// more creatures die" triggers once.
#[test]
fn zwb_world_queller_sacrifices_happen_at_once() {
    let mourner = CardDefinition::enchantment(OracleId::new("test-mourner"), "Mourner", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature())),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever one or more creatures die, you gain 1 life."),
        );
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[WORLD_QUELLER, GRIZZLY_BEARS])
        .permanent(P0, mourner)
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let labels = queries::choice_labels(&s);
    let creature = labels
        .iter()
        .position(|l| l.to_lowercase() == "creature")
        .unwrap_or_else(|| panic!("no creature among {labels:?}"));
    let mut s = option(&s, P0, creature);
    for _ in 0..2 {
        if let Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Sacrifice { .. },
            ..
        }) = s.pending.clone()
        {
            assert_eq!(player, P0);
            s = choose(&s, player, vec![bears]);
        }
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21, "one event");
}

/// Pitfall Trap: the alternative cost is optional; it can be cast for its
/// normal mana cost even when exactly one creature attacks.
#[test]
fn pitfall_trap_can_be_paid_normally() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PITFALL_TRAP])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let giant = on_battlefield(&s, P1, &HILL_GIANT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let mut s = s;
    for l in lands {
        s = activate_for_mana(&s, P0, l, 0, Payment::default(), ManaType::White).unwrap();
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &PITFALL_TRAP,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "all three mana were spent"
    );
}

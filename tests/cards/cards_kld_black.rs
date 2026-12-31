//! Behaviour tests for the black Kaladesh (KLD) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts `card` from P0's hand with a pool of `color` and resolves it: its
/// fabricate trigger is on the stack.
fn fabricated(card: &OracleId, color: ManaType, mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, color, mana)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "fabricate triggered");
    let id = s.find_on_battlefield(P0, card).unwrap();
    (resolve_top(&s), id)
}

fn servos(s: &GameState) -> usize {
    s.permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == "Servo Token"))
        .count()
}

/// Fabricate N (rule 702.123a): the controller chooses N +1/+1 counters on
/// it (option 0) or N Servos (option 1) as the trigger resolves.
fn check_fabricate(card: &OracleId, color: ManaType, mana: u32, n: u32) {
    let (s, id) = fabricated(card, color, mana);
    let counters = option(&s, P0, 0);
    assert_eq!(
        counters
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        n
    );
    assert_eq!(servos(&counters), 0);
    let tokens = option(&s, P0, 1);
    assert_eq!(
        tokens
            .object(id)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(servos(&tokens), n as usize);
}

/// Ambitious aetherborn: fabricate 1.
#[test]
fn ambitious_aetherborn_fabricates() {
    check_fabricate(&AMBITIOUS_AETHERBORN, ManaType::Black, 5, 1);
}

/// Maulfist squad: fabricate 1.
#[test]
fn maulfist_squad_fabricates() {
    check_fabricate(&MAULFIST_SQUAD, ManaType::Black, 4, 1);
}

/// Weaponcraft enthusiast: fabricate 2.
#[test]
fn weaponcraft_enthusiast_fabricates() {
    check_fabricate(&WEAPONCRAFT_ENTHUSIAST, ManaType::Black, 3, 2);
}

/// Marionette master: fabricate 3.
#[test]
fn marionette_master_fabricates() {
    check_fabricate(&MARIONETTE_MASTER, ManaType::Black, 6, 3);
}

/// Marionette Master: whenever an artifact you control is put into a
/// graveyard from the battlefield, target opponent loses life equal to its
/// power (4 with the counters).
#[test]
fn marionette_master_drains_when_an_artifact_dies() {
    let s = Scenario::new()
        .hand(P0, &[MARIONETTE_MASTER, LIGHTNING_BOLT])
        .battlefield(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARIONETTE_MASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 0);
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "the artifact died");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Eliminate the Competition: sacrifice X creatures as it's cast, destroy
/// X target creatures.
#[test]
fn eliminate_the_competition_trades_x_for_x() {
    let s = Scenario::new()
        .hand(P0, &[ELIMINATE_THE_COMPETITION])
        .battlefield(P0, &[GRIZZLY_BEARS, ORNITHOPTER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s.find_in_hand(P0, &ELIMINATE_THE_COMPETITION).unwrap();
    let mine: Vec<ObjectId> = s.permanents_controlled_by(P0);
    let theirs: Vec<ObjectId> = s.permanents_controlled_by(P1);
    let action = |x: u32, sac: &[ObjectId], targets: &[ObjectId]| {
        GameAction::cast(P0, card)
            .targets(targets.iter().map(|t| Target::Object(*t)).collect())
            .payment(Payment {
                additional: sac
                    .iter()
                    .map(|id| AdditionalCost::Sacrifice(*id))
                    .collect(),
                ..Payment::from_pool()
            })
            .x(x)
            .build()
    };
    assert!(apply(&s, action(2, &mine[..1], &theirs), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, action(2, &mine, &theirs)));
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert!(s.permanents_controlled_by(P1).is_empty());
}

/// Lost Legacy: choose a nonartifact, nonland card name; exile every card
/// with it from the target player's graveyard, hand and library; they draw
/// one for each exiled from their hand.
#[test]
fn lost_legacy_exiles_the_named_card_everywhere() {
    let s = Scenario::new()
        .hand(P0, &[LOST_LEGACY])
        .mana(P0, ManaType::Black, 3)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, FOREST])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .library(P1, &[LIGHTNING_BOLT, FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOST_LEGACY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Sol Ring".to_string()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact name"
    );
    let s = name(&s, P0, "Lightning Bolt");
    let bolts: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.owner == P1 && o.card.name == "Lightning Bolt")
        .map(|o| o.id)
        .collect();
    let s = choose(&s, P0, bolts);
    assert_eq!(s.player(P1).graveyard.len(), 0);
    assert_eq!(s.player(P1).hand.len(), 3, "the Forest and two drawn");
    assert_eq!(s.player(P1).library.len(), 1);
}

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// Whether choosing `targets` for the pending trigger is refused.
fn refuses_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Answers every pending "choose a number" with `pick(min, max)`.
fn answer_numbers(s: &GameState, pick: impl Fn(u32, u32) -> u32) -> GameState {
    let mut s = s.clone();
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Number { min, max, .. },
        ..
    }) = s.pending.clone()
    {
        s = option(&s, player, pick(min, max.unwrap()) as usize);
    }
    settle(&s)
}

/// Casts `card` from P0's hand with `mana` black and resolves the spell and
/// then its enters trigger up to a decision.
fn cast_black(card: &OracleId, mana: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Black, mana)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

// ----- Black creatures and spells ---------------------------------------------

/// Aetherborn Marauder: flying, lifelink; moves any number of +1/+1
/// counters from other permanents you control (not the opponent's).
#[test]
fn aetherborn_marauder_moves_counters_onto_itself() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[AETHERBORN_MARAUDER])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
            .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let go = |pick: &dyn Fn(u32, u32) -> u32| {
        let s = setup();
        let s = resolve_top(&cast(
            &s,
            P0,
            &AETHERBORN_MARAUDER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        answer_numbers(&s, pick)
    };
    let all = go(&|_, max| max);
    let marauder = all.find_on_battlefield(P0, &AETHERBORN_MARAUDER).unwrap();
    assert!(all.has_keyword(marauder, Keyword::Flying));
    assert!(all.has_keyword(marauder, Keyword::Lifelink));
    assert_eq!(counters_on(&all, marauder), 3);
    let bears = all.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = all.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(counters_on(&all, bears) + counters_on(&all, giant), 0);
    let angel = all.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(counters_on(&all, angel), 1, "not the opponent's");
    let none = go(&|min, _| min);
    let marauder = none.find_on_battlefield(P0, &AETHERBORN_MARAUDER).unwrap();
    assert_eq!(counters_on(&none, marauder), 0);
    let bears = none.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters_on(&none, bears), 2);
}

/// Aetherborn Marauder: a creature that loses its counters while damaged
/// can die.
#[test]
fn aetherborn_marauder_can_kill_a_damaged_creature() {
    let mut s = Scenario::new()
        .hand(P0, &[AETHERBORN_MARAUDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    s.object_mut(bears).unwrap().damage = 3;
    let s = resolve_top(&cast(
        &s,
        P0,
        &AETHERBORN_MARAUDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = answer_numbers(&s, |_, max| max);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Dhund Operative: with an artifact, +1/+0 and deathtouch.
#[test]
fn dhund_operative_needs_an_artifact() {
    let s = Scenario::new().battlefield(P0, &[DHUND_OPERATIVE]).build();
    let id = s.find_on_battlefield(P0, &DHUND_OPERATIVE).unwrap();
    assert_eq!(s.power(id), Some(2));
    assert!(!s.has_keyword(id, Keyword::Deathtouch));
    let s = Scenario::new()
        .battlefield(P0, &[DHUND_OPERATIVE, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &DHUND_OPERATIVE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    let s = Scenario::new()
        .battlefield(P0, &[DHUND_OPERATIVE])
        .battlefield(P1, &[SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &DHUND_OPERATIVE).unwrap();
    assert_eq!(s.power(id), Some(2), "their artifact doesn't count");
}

/// Dukhara Scavenger: you may put target artifact or creature card from your
/// graveyard on top of your library.
#[test]
fn dukhara_scavenger_puts_a_card_on_top() {
    let s = Scenario::new()
        .hand(P0, &[DUKHARA_SCAVENGER])
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 6)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUKHARA_SCAVENGER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refuses_targets(&s, P0, vec![Target::Object(island)]));
    assert!(refuses_targets(&s, P0, vec![Target::Object(theirs)]));
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    let yes = settle(&option(&s, P0, 1));
    let top = yes.object(yes.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Grizzly Bears");
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Embraal Bruiser: enters tapped; menace while you control an artifact.
#[test]
fn embraal_bruiser_enters_tapped_and_gains_menace() {
    let s = cast_black(&EMBRAAL_BRUISER, 2);
    let id = s.find_on_battlefield(P0, &EMBRAAL_BRUISER).unwrap();
    assert!(s.object(id).unwrap().tapped);
    assert!(!s.has_keyword(id, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[EMBRAAL_BRUISER, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &EMBRAAL_BRUISER).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
}

/// Essence Extraction: 3 damage to target creature and you gain 3 life.
#[test]
fn essence_extraction_damages_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_EXTRACTION])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ESSENCE_EXTRACTION,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESSENCE_EXTRACTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 23);
}

/// Fortuitous Find: return an artifact card and/or a creature card.
#[test]
fn fortuitous_find_returns_either_or_both() {
    let s = Scenario::new()
        .hand(P0, &[FORTUITOUS_FIND, FORTUITOUS_FIND])
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &FORTUITOUS_FIND).unwrap();
    let both = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![Target::Object(ring), Target::Object(bears)])
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    ));
    assert!(both.find_in_hand(P0, &SOL_RING).is_some());
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let one = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::from_pool())
            .modes(vec![1])
            .build(),
    ));
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(one.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Foundry Screecher: flying; +1/+0 while you control an artifact.
#[test]
fn foundry_screecher_grows_with_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNDRY_SCREECHER, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &FOUNDRY_SCREECHER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[FOUNDRY_SCREECHER])
        .build();
    let id = s.find_on_battlefield(P0, &FOUNDRY_SCREECHER).unwrap();
    assert_eq!(s.power(id), Some(2));
}

/// Fretwork Colony: can't block; at your upkeep a +1/+1 counter and you lose
/// 1 life.
#[test]
fn fretwork_colony_grows_and_costs_life() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FRETWORK_COLONY])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let colony = s.find_on_battlefield(P0, &FRETWORK_COLONY).unwrap();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0
    }));
    assert_eq!(counters_on(&s, colony), 1);
    assert_eq!(s.player(P0).life, 19);
    let blocking = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRETWORK_COLONY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let colony = blocking.find_on_battlefield(P0, &FRETWORK_COLONY).unwrap();
    let bears = blocking.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&blocking, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: colony,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Harsh Scrutiny: the opponent discards a creature card of your choice;
/// scry 1 even if there is none.
#[test]
fn harsh_scrutiny_discards_a_creature_card_and_scries() {
    let s = Scenario::new()
        .hand(P0, &[HARSH_SCRUTINY])
        .hand(P1, &[GRIZZLY_BEARS, SOL_RING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_hand(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARSH_SCRUTINY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ring]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SOL_RING).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let none = Scenario::new()
        .hand(P0, &[HARSH_SCRUTINY])
        .hand(P1, &[SOL_RING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &none,
        P0,
        &HARSH_SCRUTINY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. }))
        && !matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ) {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Lawless Broker: when it dies, a +1/+1 counter on target creature you
/// control.
#[test]
fn lawless_broker_leaves_a_counter_behind() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[LAWLESS_BROKER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let broker = s.find_on_battlefield(P0, &LAWLESS_BROKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(broker)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(refuses_targets(&s, P0, vec![Target::Object(giant)]));
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(counters_on(&s, bears), 1);
}

/// Make Obsolete: creatures your opponents control get -1/-1 until end of
/// turn (only those there as it resolves).
#[test]
fn make_obsolete_shrinks_their_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MAKE_OBSOLETE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &MAKE_OBSOLETE, vec![], Payment::from_pool()));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(2)));
}

/// Midnight Oil: seven hour counters; each draw step an additional card and
/// two counters fewer; maximum hand size is the counters; discarding costs 1
/// life.
#[test]
fn midnight_oil_draws_extra_and_burns_counters() {
    let s = cast_black(&MIDNIGHT_OIL, 4);
    let oil = s.find_on_battlefield(P0, &MIDNIGHT_OIL).unwrap();
    let hour = CounterKind::Named("hour".into());
    assert_eq!(s.object(oil).unwrap().counter(&hour), 7);
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[MIDNIGHT_OIL])
        .counters(P0, &MIDNIGHT_OIL, hour.clone(), 7)
        .unknown_library(P0, 5)
        .unknown_library(P1, 3)
        .build();
    let oil = s.find_on_battlefield(P0, &MIDNIGHT_OIL).unwrap();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::Draw && s.turn.active_player == P0
    }));
    assert_eq!(s.object(oil).unwrap().counter(&hour), 5);
    assert_eq!(s.player(P0).hand.len(), 2, "the draw and the extra card");
}

#[test]
fn midnight_oil_costs_life_for_each_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .battlefield(P0, &[MIDNIGHT_OIL])
        .unknown_hand(P0, 2)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "one life for each card discarded");
}

/// Morbid Curiosity: sacrifice an artifact or creature; draw cards equal to
/// its mana value.
#[test]
fn morbid_curiosity_draws_for_the_sacrificed_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[MORBID_CURIOSITY])
        .battlefield(P0, &[HILL_GIANT, ISLAND])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(&s, P0, &MORBID_CURIOSITY, vec![], sacrificing(island)).is_err(),
        "a land isn't an artifact or creature"
    );
    let s = resolve_top(&cast(&s, P0, &MORBID_CURIOSITY, vec![], sacrificing(giant)));
    assert_eq!(s.player(P0).hand.len(), 4, "its mana value, 4");
}

/// Night Market Lookout: whenever it becomes tapped, drain 1.
#[test]
fn night_market_lookout_drains_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NIGHT_MARKET_LOOKOUT])
        .build();
    let lookout = s.find_on_battlefield(P0, &NIGHT_MARKET_LOOKOUT).unwrap();
    let s = settle(&attack(&s, P0, &[lookout], P1));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Noxious Gearhulk: menace; you may destroy another target creature and
/// gain life equal to its toughness.
#[test]
fn noxious_gearhulk_destroys_and_gains_life() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[NOXIOUS_GEARHULK])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 6)
            .build()
    };
    let s = setup();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOXIOUS_GEARHULK,
        vec![],
        Payment::from_pool(),
    ));
    let hulk = s.find_on_battlefield(P0, &NOXIOUS_GEARHULK).unwrap();
    assert!(s.has_keyword(hulk, Keyword::Menace));
    assert!(refuses_targets(&s, P0, vec![Target::Object(hulk)]));
    let s = target_trigger(&s, P0, vec![Target::Object(giant)]);
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(yes.player(P0).life, 23);
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert_eq!(no.player(P0).life, 20);
}

/// Ovalchase Daredevil: from the graveyard, whenever an artifact you control
/// enters, you may return it to your hand.
#[test]
fn ovalchase_daredevil_returns_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .graveyard(P0, &[OVALCHASE_DAREDEVIL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    let yes = settle(&option(&s, P0, 1));
    assert!(yes.find_in_hand(P0, &OVALCHASE_DAREDEVIL).is_some());
    let no = settle(&option(&s, P0, 0));
    assert!(no.find_in_graveyard(P0, &OVALCHASE_DAREDEVIL).is_some());
}

/// Prakhata Club Security: a 3/4.
#[test]
fn prakhata_club_security_is_a_three_four() {
    let s = Scenario::new()
        .battlefield(P0, &[PRAKHATA_CLUB_SECURITY])
        .build();
    let id = s.find_on_battlefield(P0, &PRAKHATA_CLUB_SECURITY).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(4)));
}

/// Rush of Vitality: +1/+0, lifelink and indestructible.
#[test]
fn rush_of_vitality_grants_its_abilities() {
    let s = Scenario::new()
        .hand(P0, &[RUSH_OF_VITALITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUSH_OF_VITALITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Syndicate Trafficker: {1}, sacrifice an artifact: a +1/+1 counter and
/// indestructible.
#[test]
fn syndicate_trafficker_sacrifices_artifacts_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNDICATE_TRAFFICKER, SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let trafficker = s.find_on_battlefield(P0, &SYNDICATE_TRAFFICKER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, trafficker, "Sacrifice an artifact");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, trafficker, i, vec![], paid).unwrap());
    assert_eq!(counters_on(&s, trafficker), 1);
    assert!(s.has_keyword(trafficker, Keyword::Indestructible));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    let none = Scenario::new()
        .battlefield(P0, &[SYNDICATE_TRAFFICKER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let trafficker = none.find_on_battlefield(P0, &SYNDICATE_TRAFFICKER).unwrap();
    let i = ability_index(&none, trafficker, "Sacrifice an artifact");
    assert!(activate(&none, P0, trafficker, i, vec![], Payment::from_pool()).is_err());
}

/// Tidy Conclusion: destroy target creature; gain 1 life per artifact you
/// control.
#[test]
fn tidy_conclusion_gains_life_for_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[TIDY_CONCLUSION])
        .battlefield(P0, &[SOL_RING, ARCANE_SIGNET])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIDY_CONCLUSION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 22, "two artifacts of yours");
}

/// Underhanded Designs: when an artifact you control enters, pay {1} to
/// drain 1; {1}{B}, sacrifice: destroy a creature, only with two artifacts.
#[test]
fn underhanded_designs_drains_and_destroys() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .battlefield(P0, &[UNDERHANDED_DESIGNS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).life, 19);
    assert_eq!(paid.player(P0).life, 21);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P1).life, 20);
    let setup = |rings: usize| {
        let mut cards = vec![UNDERHANDED_DESIGNS];
        cards.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .battlefield(P0, &cards)
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = setup(2);
    let designs = s.find_on_battlefield(P0, &UNDERHANDED_DESIGNS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, designs, "Destroy target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            designs,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = setup(1);
    let designs = s.find_on_battlefield(P0, &UNDERHANDED_DESIGNS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, designs, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            designs,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Energy -----------------------------------------------------------------

/// Demon of Dark Schemes: flying; enters: all other creatures -2/-2;
/// whenever another creature dies you get {E}; {2}{B}, pay four {E}:
/// reanimate a creature card from a graveyard, tapped, under your control.
#[test]
fn demon_of_dark_schemes_shrinks_collects_energy_and_reanimates() {
    let s = Scenario::new()
        .hand(P0, &[DEMON_OF_DARK_SCHEMES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DEMON_OF_DARK_SCHEMES,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "2/2 dies"
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    let demon = s.find_on_battlefield(P0, &DEMON_OF_DARK_SCHEMES).unwrap();
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(5), Some(5)));
    assert!(s.has_keyword(demon, Keyword::Flying));
    assert_eq!(s.player(P0).energy(), 1, "one other creature died");
    let mut s = Scenario::new()
        .battlefield(P0, &[DEMON_OF_DARK_SCHEMES])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    s.player_mut(P0).set_energy(4);
    let demon = s.find_on_battlefield(P0, &DEMON_OF_DARK_SCHEMES).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, demon, "Put target creature card");
    let s = settle(
        &activate(
            &s,
            P0,
            demon,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(s.player(P0).energy(), 0);
}

/// Die Young: two {E}, then pay any amount; -1/-1 for each paid.
#[test]
fn die_young_shrinks_by_the_energy_paid() {
    let s = Scenario::new()
        .hand(P0, &[DIE_YOUNG])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIE_YOUNG,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).energy(), 2);
    // Each option pays some amount from 0 to 2 (in some order): it gets -1/-1
    // for each {E} paid.
    let mut paid_amounts = vec![];
    for i in 0..3 {
        let after = option(&s, P0, i);
        let paid = 2 - after.player(P0).energy();
        paid_amounts.push(paid);
        match after.toughness(bears) {
            Some(t) => assert_eq!(t, 2 - paid as i32),
            None => assert_eq!(paid, 2, "it died"),
        }
    }
    paid_amounts.sort();
    assert_eq!(paid_amounts, vec![0, 1, 2]);
}

/// Live Fast: draw two, lose 2 life, get {E}{E}.
#[test]
fn live_fast_draws_costs_life_and_gives_energy() {
    let s = Scenario::new()
        .hand(P0, &[LIVE_FAST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &LIVE_FAST, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).energy(), 2);
}

/// Thriving Rats: two {E}; attacking, pay {E}{E} for a +1/+1 counter.
#[test]
fn thriving_rats_pays_energy_for_a_counter() {
    let s = cast_black(&THRIVING_RATS, 2);
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRIVING_RATS])
        .build();
    s.player_mut(P0).set_energy(2);
    let rats = s.find_on_battlefield(P0, &THRIVING_RATS).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[rats], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(counters_on(&paid, rats), 1);
    assert_eq!(paid.player(P0).energy(), 0);
    let declined = option(&attacked, P0, 1);
    assert_eq!(counters_on(&declined, rats), 0);
}

/// "If a creature is destroyed this way" (rule 701.8a): one Rest in Peace
/// exiled instead was still destroyed.
#[test]
fn noxious_gearhulk_gains_life_for_a_creature_exiled_as_it_was_destroyed() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NOXIOUS_GEARHULK])
        .battlefield(P0, &[REST_IN_PEACE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &NOXIOUS_GEARHULK, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).life, 23);
}

/// Gonti, Lord of Luxury exiles `card` from the top of P1's library, with
/// P0 allowed to cast it, on a table with these lands of each.
fn gonti_takes(card: &OracleId, lands: &[OracleId]) -> (GameState, ObjectId) {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GONTI_LORD_OF_LUXURY])
        .battlefield(P0, lands)
        .battlefield(P1, &[SWAMP, GRIZZLY_BEARS])
        .library(P1, &[card.clone(), FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = play(&s, P0, &GONTI_LORD_OF_LUXURY, vec![]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let there = find_in_library(&s, P1, card).unwrap();
    let s = choose(&s, P0, vec![there]);
    let id = exiled(&s, card);
    (s, id)
}

/// A land card can't be played, but its caster may cast it face down for its
/// morph (601.3, 702.37c).
#[test]
fn gonti_casts_a_land_card_with_morph_face_down() {
    let (s, cavern) = gonti_takes(&ZOETIC_CAVERN, &[]);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, cavern).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, cavern, vec![], morph).unwrap());
    let down = s.permanents().find(|o| o.face_down).unwrap();
    assert_eq!((down.controller, down.owner), (P0, P1));
}

/// "If you control a Swamp, you may pay 4 life": the player casting it,
/// not its owner.
#[test]
fn gonti_casts_snuff_out_for_life_with_a_swamp_of_yours() {
    let for_life = |lands: &[OracleId]| {
        let (s, card) = gonti_takes(&SNUFF_OUT, lands);
        let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
        let life = Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::default()
        };
        let cast = cast_from(&s, P0, card, vec![bears], life);
        cast.ok().map(|s| s.player(P0).life)
    };
    assert_eq!(for_life(&[SWAMP]), Some(16));
    assert_eq!(for_life(&[FOREST]), None);
}

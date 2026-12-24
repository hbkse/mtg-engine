//! Edge of Eternities (EOE) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Skystinger: blocking a creature with flying it gets +5/+0 until end of
/// turn (and kills a Serra Angel); blocking one without flying, nothing.
#[test]
fn skystinger_grows_blocking_a_flyer() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[SKYSTINGER])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stinger = s.find_on_battlefield(P1, &SKYSTINGER).unwrap();
    let attacking = advance_until(&attack(&s, P0, &[angel, bear], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let on_bear = block(&attacking, P1, stinger, bear);
    assert!(on_bear.stack.is_empty(), "the Bear has no flying");
    let s = resolve_top(&block(&attacking, P1, stinger, angel));
    assert_eq!(s.power(stinger), Some(8));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// Plays `card` (in any zone it may be played from) as a land.
fn try_play_land(s: &GameState, card: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, card).build(),
        &ApplyFlags::NONE,
    )
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Icetill Explorer: a second land each turn, lands from the graveyard,
/// and landfall mills a card.
#[test]
fn icetill_explorer_plays_lands_from_the_graveyard_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[ICETILL_EXPLORER])
        .hand(P0, &[FOREST, MOUNTAIN])
        .graveyard(P0, &[PLAINS])
        .library(P0, &[SWAMP, ISLAND])
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&try_play_land(&s, forest).unwrap());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some(), "milled a card");
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let s = resolve_top(&try_play_land(&s, plains).unwrap());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    assert!(try_play_land(&s, mountain).is_err(), "only two land plays");
}

/// Intrepid Tenderfoot: "{3}: Put a +1/+1 counter on this creature.
/// Activate only as a sorcery."
#[test]
fn intrepid_tenderfoot_grows_at_sorcery_speed() {
    let position = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[INTREPID_TENDERFOOT])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = position(Step::PrecombatMain);
    let tenderfoot = s.find_on_battlefield(P0, &INTREPID_TENDERFOOT).unwrap();
    let i = ability_index(&s, tenderfoot, "{3}");
    let s = resolve_top(&activate(&s, P0, tenderfoot, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(tenderfoot), Some(3));
    let s = position(Step::BeginningOfCombat);
    assert!(activate(&s, P0, tenderfoot, i, vec![], Payment::from_pool()).is_err());
}

/// Larval Scoutlander: sacrificing a land or Lander as it enters fetches
/// two basic lands tapped; declining fetches none. At 7+ it's a flying
/// 3/3 creature.
#[test]
fn larval_scoutlander_trades_a_land_for_two() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[FOREST])
            .permanent(P0, cards::token(&cards::token_ids::LANDER).unwrap())
            .hand(P0, &[LARVAL_SCOUTLANDER])
            .mana(P0, ManaType::Green, 3)
            .library(P0, &[PLAINS, BEAR_CUB, ISLAND])
            .build()
    };
    let cast_it = |s: &GameState| {
        resolve_top(&resolve_top(&cast(
            s,
            P0,
            &LARVAL_SCOUTLANDER,
            vec![],
            Payment::from_pool(),
        )))
    };
    // Sacrificing the Lander.
    let s = cast_it(&position());
    let lander = s.find_on_battlefield_named(P0, "Lander Token").unwrap();
    let s = choose(&s, P0, vec![lander]);
    assert!(s.find_on_battlefield_named(P0, "Lander Token").is_none());
    let plains = s.player(P0).library[0];
    let island = s.player(P0).library[2];
    let s = choose(&s, P0, vec![plains, island]);
    for land in [PLAINS, ISLAND] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
    // Sacrificing a land works too; declining does nothing.
    let s = cast_it(&position());
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = cast_it(&position());
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());

    // 7+ | Flying, a 3/3 artifact creature.
    let charge = mtg_engine::mechanics::station::charge();
    let s = Scenario::new()
        .battlefield(P0, &[LARVAL_SCOUTLANDER])
        .counters(P0, &LARVAL_SCOUTLANDER, charge.clone(), 6)
        .build();
    let ship = s.find_on_battlefield(P0, &LARVAL_SCOUTLANDER).unwrap();
    assert_eq!(s.power(ship), None);
    let s = Scenario::new()
        .battlefield(P0, &[LARVAL_SCOUTLANDER])
        .counters(P0, &LARVAL_SCOUTLANDER, charge, 7)
        .build();
    let ship = s.find_on_battlefield(P0, &LARVAL_SCOUTLANDER).unwrap();
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(3), Some(3)));
    assert!(s.has_keyword(ship, Keyword::Flying));
}

/// Lashwhip Predator: {2} less while opponents control three or more
/// creatures.
#[test]
fn lashwhip_predator_costs_less_against_three_creatures() {
    let position = |creatures: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[LASHWHIP_PREDATOR])
            .mana(P0, ManaType::Green, 4)
            .battlefield(P1, creatures)
            .build()
    };
    let s = position(&[BEAR_CUB, BEAR_CUB, BEAR_CUB]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LASHWHIP_PREDATOR,
        vec![],
        Payment::from_pool(),
    ));
    let lashwhip = s.find_on_battlefield(P0, &LASHWHIP_PREDATOR).unwrap();
    assert!(s.has_keyword(lashwhip, Keyword::Reach));
    let s = position(&[BEAR_CUB, BEAR_CUB]);
    assert!(try_cast(&s, P0, &LASHWHIP_PREDATOR, vec![], Payment::from_pool()).is_err());
}

/// Loading Zone doubles counters put on a creature or a (noncreature)
/// Spacecraft you control, and can be warped for {G}.
#[test]
fn loading_zone_doubles_counters() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LOADING_ZONE, INTREPID_TENDERFOOT, LUMEN_CLASS_FRIGATE],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let tenderfoot = s.find_on_battlefield(P0, &INTREPID_TENDERFOOT).unwrap();
    let i = ability_index(&s, tenderfoot, "{3}");
    let grown =
        resolve_top(&activate(&s, P0, tenderfoot, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&grown, tenderfoot), 2);

    let ship = s.find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    let station = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![tenderfoot])],
        ..Payment::from_pool()
    };
    let s2 = resolve_top(&activate(&s, P0, ship, station, vec![], payment).unwrap());
    let charge = mtg_engine::mechanics::station::charge();
    assert_eq!(s2.object(ship).unwrap().counter(&charge), 4);

    // Warp {G}.
    let s = Scenario::new()
        .hand(P0, &[LOADING_ZONE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let zone = s.find_in_hand(P0, &LOADING_ZONE).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            zone,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Warp),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &LOADING_ZONE).is_some());
}

/// Meltstrider Eulogist draws when a creature you control with a +1/+1
/// counter dies, not for one without.
#[test]
fn meltstrider_eulogist_draws_for_countered_creatures() {
    let position = |counter: u32| {
        Scenario::new()
            .battlefield(P0, &[MELTSTRIDER_EULOGIST, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, counter)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .library(P0, &[FOREST])
            .build()
    };
    let bolt = |s: &GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
        advance_until(&s, |s| s.stack.is_empty())
    };
    assert_eq!(bolt(&position(1)).player(P0).hand.len(), 1);
    assert_eq!(bolt(&position(0)).player(P0).hand.len(), 0);
}

/// Meltstrider's Gear attaches itself as it enters: +2/+1 and reach.
#[test]
fn meltstriders_gear_attaches_on_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MELTSTRIDERS_GEAR])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MELTSTRIDERS_GEAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Reach));
}

/// Meltstrider's Resolve: the enchanted creature (+0/+2) fights up to one
/// creature an opponent controls, and can't be blocked by more than one
/// creature.
#[test]
fn meltstriders_resolve_fights_and_limits_blockers() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[MELTSTRIDERS_RESOLVE])
            .mana(P0, ManaType::Green, 1)
            .battlefield(P1, &[BEAR_CUB])
            .build()
    };
    let enchant = |s: &GameState, fight: Target| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            s,
            P0,
            &MELTSTRIDERS_RESOLVE,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        resolve_top(&trigger_targets(&s, vec![fight]))
    };
    let s = position();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = enchant(&s, Target::Object(theirs));
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.toughness(mine), Some(4));
    assert_eq!(s.object(mine).unwrap().damage, 2);
    let s = enchant(&position(), Target::Unchosen);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());

    // Can't be blocked by more than one creature.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MELTSTRIDERS_RESOLVE, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angels = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
    let s = advance_until(&attack(&s, P0, &[bear], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blockers: &[ObjectId]| {
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: bear,
                })
                .collect(),
        )
        .build()
    };
    assert!(apply(&s, blocks(&angels), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, blocks(&angels[..1]), &ApplyFlags::NONE).is_ok());
}

/// Mightform Harmonizer: landfall doubles a creature's power; warp {2}{G}.
#[test]
fn mightform_harmonizer_doubles_power_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGHTFORM_HARMONIZER, BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));

    let s = Scenario::new()
        .hand(P0, &[MIGHTFORM_HARMONIZER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand(P0, &MIGHTFORM_HARMONIZER).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Warp),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &MIGHTFORM_HARMONIZER).is_some());
}

/// Ouroboroid: at the beginning of combat on your turn, X +1/+1 counters
/// on each creature you control, X its power as the ability resolves.
#[test]
fn ouroboroid_grows_the_team_by_its_power() {
    ouroboroid_in_order(&[BEAR_CUB, OUROBOROID]);
}

/// Rule 608.2h: X is determined once, so the Bear gets two counters even
/// when Ouroboroid gets its own first.
#[test]
fn ouroboroid_determines_x_once() {
    ouroboroid_in_order(&[OUROBOROID, BEAR_CUB]);
}

/// Ouroboroid (2/4 with a counter) and a Bear, in the given battlefield
/// order: both get two counters; the opponent's Bear none.
fn ouroboroid_in_order(order: &[OracleId]) {
    let s = Scenario::new()
        .battlefield(P0, order)
        .counters(P0, &OUROBOROID, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let ouroboroid = s.find_on_battlefield(P0, &OUROBOROID).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, ouroboroid), 3);
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!(plus_counters(&s, theirs), 0);
}

/// Pull Through the Weft: up to two nonland permanent cards to hand, then
/// up to two lands onto the battlefield tapped.
#[test]
fn pull_through_the_weft_returns_permanents_and_lands() {
    let s = Scenario::new()
        .hand(P0, &[PULL_THROUGH_THE_WEFT])
        .mana(P0, ManaType::Green, 5)
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST, PLAINS, LIGHTNING_BOLT])
        .build();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let targets = |ids: [ObjectId; 4]| ids.iter().map(|id| Target::Object(*id)).collect();
    assert!(
        try_cast(
            &s,
            P0,
            &PULL_THROUGH_THE_WEFT,
            targets([bear, bolt, forest, plains]),
            Payment::from_pool()
        )
        .is_err(),
        "not a permanent card"
    );
    let all = resolve_top(&cast(
        &s,
        P0,
        &PULL_THROUGH_THE_WEFT,
        targets([bear, angel, forest, plains]),
        Payment::from_pool(),
    ));
    assert!(all.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(all.find_in_hand(P0, &SERRA_ANGEL).is_some());
    for land in [FOREST, PLAINS] {
        let id = all.find_on_battlefield(P0, &land).unwrap();
        assert!(all.object(id).unwrap().tapped);
    }
    let some = resolve_top(&cast(
        &s,
        P0,
        &PULL_THROUGH_THE_WEFT,
        vec![
            Target::Object(bear),
            Target::Unchosen,
            Target::Object(forest),
            Target::Unchosen,
        ],
        Payment::from_pool(),
    ));
    assert!(some.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(some.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(some.find_on_battlefield(P0, &FOREST).is_some());
    assert!(some.find_in_graveyard(P0, &PLAINS).is_some());
}

/// Sami's Curiosity: gain 2 life and a Lander.
#[test]
fn samis_curiosity_gains_life_and_a_lander() {
    let s = Scenario::new()
        .hand(P0, &[SAMIS_CURIOSITY])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAMIS_CURIOSITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_on_battlefield_named(P0, "Lander Token").is_some());
}

/// Seedship Agrarian: a Lander when it becomes tapped (attacking), and a
/// +1/+1 counter on landfall.
#[test]
fn seedship_agrarian_makes_landers_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEDSHIP_AGRARIAN])
        .hand(P0, &[FOREST])
        .build();
    let agrarian = s.find_on_battlefield(P0, &SEEDSHIP_AGRARIAN).unwrap();
    let grown = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(grown.power(agrarian), Some(4));
    assert!(
        grown
            .find_on_battlefield_named(P0, "Lander Token")
            .is_none()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[agrarian], P1));
    assert!(s.find_on_battlefield_named(P0, "Lander Token").is_some());
}

/// Seedship Impact: destroys an artifact or enchantment, with a Lander if
/// its mana value was 2 or less.
#[test]
fn seedship_impact_makes_a_lander_for_cheap_targets() {
    let s = Scenario::new()
        .hand(P0, &[SEEDSHIP_IMPACT])
        .mana(P0, ManaType::Green, 2)
        .battlefield(P1, &[MELTSTRIDERS_GEAR, LOADING_ZONE, BEAR_CUB])
        .build();
    let impact = |target: &OracleId| {
        let id = s.find_on_battlefield(P1, target).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &SEEDSHIP_IMPACT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    let cheap = impact(&MELTSTRIDERS_GEAR);
    assert!(cheap.find_in_graveyard(P1, &MELTSTRIDERS_GEAR).is_some());
    assert!(
        cheap
            .find_on_battlefield_named(P0, "Lander Token")
            .is_some()
    );
    let dear = impact(&LOADING_ZONE);
    assert!(dear.find_in_graveyard(P1, &LOADING_ZONE).is_some());
    assert!(dear.find_on_battlefield_named(P0, "Lander Token").is_none());
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SEEDSHIP_IMPACT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Shattered Wings: destroys an artifact, enchantment or flyer, then
/// surveil 1; a creature without flying can't be targeted.
#[test]
fn shattered_wings_destroys_a_flyer_and_surveils() {
    let s = Scenario::new()
        .hand(P0, &[SHATTERED_WINGS])
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, LOADING_ZONE])
        .build();
    let wings = |target: &OracleId| {
        let id = s.find_on_battlefield(P1, target).unwrap();
        try_cast(
            &s,
            P0,
            &SHATTERED_WINGS,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    let angel = resolve_top(&wings(&SERRA_ANGEL).unwrap());
    assert!(angel.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let top = angel.player(P0).library[0];
    let angel = choose(&angel, P0, vec![top]);
    assert!(angel.find_in_graveyard(P0, &FOREST).is_some());
    let zone = keep_all(&resolve_top(&wings(&LOADING_ZONE).unwrap()));
    assert!(zone.find_in_graveyard(P1, &LOADING_ZONE).is_some());
    assert!(wings(&BEAR_CUB).is_err());
}

/// Sledge-Class Seedship at 7+: a flying 4/5 that may put a creature card
/// from your hand onto the battlefield when it attacks.
#[test]
fn sledge_class_seedship_drops_a_creature_when_attacking() {
    let charge = mtg_engine::mechanics::station::charge();
    let position = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[SLEDGE_CLASS_SEEDSHIP])
            .counters(P0, &SLEDGE_CLASS_SEEDSHIP, charge.clone(), n)
            .hand(P0, &[SERRA_ANGEL, FOREST])
            .build()
    };
    let s = position(6);
    let ship = s.find_on_battlefield(P0, &SLEDGE_CLASS_SEEDSHIP).unwrap();
    assert_eq!(s.power(ship), None, "not a creature below 7");
    let s = position(7);
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(5)));
    assert!(s.has_keyword(ship, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[ship], P1));
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a creature card"
    );
    let dropped = choose(&s, P0, vec![angel]);
    assert!(dropped.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Terrasymbiosis: putting +1/+1 counters on your creature may draw that
/// many cards, once each turn; declining leaves it available.
#[test]
fn terrasymbiosis_draws_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRASYMBIOSIS, INTREPID_TENDERFOOT, LOADING_ZONE])
        .mana(P0, ManaType::Green, 9)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .build();
    let tenderfoot = s.find_on_battlefield(P0, &INTREPID_TENDERFOOT).unwrap();
    let i = ability_index(&s, tenderfoot, "{3}");
    let grow = |s: &GameState| {
        resolve_top(&activate(s, P0, tenderfoot, i, vec![], Payment::from_pool()).unwrap())
    };
    // Two counters (Loading Zone): may draw two. Declined first.
    let s = resolve_top(&grow(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = option(&resolve_top(&grow(&s)), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = grow(&s);
    assert!(s.pending.is_none() && s.stack.is_empty(), "done this turn");
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Thawbringer surveils 1 when it enters and when it dies.
#[test]
fn thawbringer_surveils_on_entering_and_dying() {
    let s = Scenario::new()
        .hand(P0, &[THAWBRINGER, LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .library(P0, &[FOREST, PLAINS])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THAWBRINGER,
        vec![],
        Payment::from_pool(),
    )));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let thawbringer = s.find_on_battlefield(P0, &THAWBRINGER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(thawbringer)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_in_graveyard(P0, &THAWBRINGER).is_some());
    let s = resolve_top(&s);
    let plains = s.player(P0).library[0];
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
}

/// Famished Worldsire devours lands (rule 702.82c): the lands sacrificed as
/// it enters give it three +1/+1 counters each; its enters trigger then
/// looks at that many cards and puts lands among them onto the battlefield
/// tapped.
#[test]
fn famished_worldsire_devours_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, BEAR_CUB])
        .hand(P0, &[FAMISHED_WORLDSIRE])
        .library(P0, &[PLAINS, BEAR_CUB, ISLAND, SWAMP, SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAMISHED_WORLDSIRE,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterSacrificing {
        object, candidates, ..
    }) = s.pending.clone()
    else {
        panic!("expected devour's choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3, "the three lands, not the Bear");
    let s = choose(&s, P0, candidates[..2].to_vec());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!((s.power(object), s.toughness(object)), (Some(6), Some(6)));
    // Its enters trigger: look at the top six.
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    let plains = s.player(P0).library[0];
    let island = s.player(P0).library[2];
    let s = choose(&s, P0, vec![plains, island]);
    for land in [PLAINS, ISLAND] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }

    // Devouring nothing: a 0/0 that dies.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[FAMISHED_WORLDSIRE])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAMISHED_WORLDSIRE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_graveyard(P0, &FAMISHED_WORLDSIRE).is_some());
}

/// Frenzied Baloth: combat damage can't be prevented, so Fog Bank's
/// prevention prevents none of the combat damage dealt to it.
#[test]
fn frenzied_baloth_makes_combat_damage_unpreventable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRENZIED_BALOTH])
        .battlefield(P1, &[FOG_BANK])
        .build();
    let baloth = s.find_on_battlefield(P0, &FRENZIED_BALOTH).unwrap();
    let fog = s.find_on_battlefield(P1, &FOG_BANK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[baloth], P1));
    let s = block(&s, P1, fog, baloth);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_in_graveyard(P1, &FOG_BANK).is_some());
    // Trample: the excess over lethal damage (2) is dealt to the player.
    assert_eq!(s.player(P1).life, 19);
}

/// Frenzied Baloth: creature spells you control can't be countered.
#[test]
fn frenzied_baloth_keeps_creature_spells_from_being_countered() {
    let s = Scenario::new()
        .battlefield(P0, &[FRENZIED_BALOTH])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .hand(P1, &[CANCEL])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let elves = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

/// A payment casting the spell for its warp cost from the pool.
fn warp() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::from_pool()
    }
}

fn tokens(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Atmospheric Greenhouse: "When this Spacecraft enters, put a +1/+1
/// counter on each creature you control." (only creatures: it isn't one
/// yet); "8+ | Flying, trample" as an artifact creature.
#[test]
fn atmospheric_greenhouse_counters_each_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ATMOSPHERIC_GREENHOUSE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ATMOSPHERIC_GREENHOUSE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ship = s.find_on_battlefield(P0, &ATMOSPHERIC_GREENHOUSE).unwrap();
    assert_eq!((plus(&s, bear), plus(&s, angel)), (1, 1));
    assert_eq!(plus(&s, theirs), 0);
    assert_eq!(plus(&s, ship), 0);
    assert!(!s.is_creature(ship));
}

#[test]
fn atmospheric_greenhouse_is_a_flying_trampler_at_eight() {
    let charge = mtg_engine::mechanics::station::charge();
    let at = |n| {
        Scenario::new()
            .battlefield(P0, &[ATMOSPHERIC_GREENHOUSE])
            .counters(P0, &ATMOSPHERIC_GREENHOUSE, charge.clone(), n)
            .build()
    };
    let s = at(7);
    let ship = s.find_on_battlefield(P0, &ATMOSPHERIC_GREENHOUSE).unwrap();
    assert!(!s.is_creature(ship));
    let s = at(8);
    let ship = s.find_on_battlefield(P0, &ATMOSPHERIC_GREENHOUSE).unwrap();
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(5), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Flying));
    assert!(s.has_keyword(ship, Keyword::Trample));
}

/// Bioengineered Future: its enters trigger makes a Lander; each creature
/// you control enters with a +1/+1 counter per land that entered under
/// your control this turn (none without a land).
#[test]
fn bioengineered_future_makes_a_lander_and_grows_creatures_per_land() {
    let s = Scenario::new()
        .hand(P0, &[BIOENGINEERED_FUTURE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BIOENGINEERED_FUTURE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 1);

    let s = Scenario::new()
        .battlefield(P0, &[BIOENGINEERED_FUTURE])
        .hand(P0, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let with_land = play_land(&s, P0, &FOREST);
    let cub = |s: &GameState| {
        let s = resolve_top(&cast(s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        plus(&s, bear)
    };
    assert_eq!(cub(&with_land), 1);
    assert_eq!(cub(&s), 0, "no land entered this turn");
}

/// Bioengineered Future: a land "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn bioengineered_future_counts_a_land_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BIOENGINEERED_FUTURE])
        .hand(P0, &[FOREST, BEAR_CUB, HARMLESS_OFFERING])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = give_away(&s, P0, forest);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(plus(&s, bear), 1);
}

/// Biosynthic Burst: a +1/+1 counter, reach, trample and indestructible,
/// and it untaps.
#[test]
fn biosynthic_burst_grows_protects_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[BIOSYNTHIC_BURST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIOSYNTHIC_BURST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bear), 1);
    for k in [Keyword::Reach, Keyword::Trample, Keyword::Indestructible] {
        assert!(s.has_keyword(bear, k));
    }
    assert!(!s.object(bear).unwrap().tapped);
}

/// Blooming Stinger: another creature you control gains deathtouch until
/// end of turn; the Stinger can't target itself.
#[test]
fn blooming_stinger_gives_another_creature_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BLOOMING_STINGER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOOMING_STINGER,
        vec![],
        Payment::from_pool(),
    ));
    let stinger = s.find_on_battlefield(P0, &BLOOMING_STINGER).unwrap();
    assert!(s.has_keyword(stinger, Keyword::Deathtouch));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(bear, Keyword::Deathtouch));
}

/// Broodguard Elite enters with X +1/+1 counters (also for its warp cost
/// {X}{G}); when it leaves, its counters go on target creature you control.
#[test]
fn broodguard_elite_enters_with_x_counters_and_passes_them_on() {
    let s = Scenario::new()
        .hand(P0, &[BROODGUARD_ELITE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cast_it = |x, payment| {
        let s = resolve_top(&cast_x(&s, P0, &BROODGUARD_ELITE, vec![], x, payment));
        let elite = s.find_on_battlefield(P0, &BROODGUARD_ELITE).unwrap();
        (s.power(elite), s.toughness(elite))
    };
    assert_eq!(cast_it(3, Payment::from_pool()), (Some(3), Some(3)));
    assert_eq!(cast_it(4, warp()), (Some(4), Some(4)));

    let s = Scenario::new()
        .battlefield(P0, &[BROODGUARD_ELITE, BEAR_CUB])
        .counters(P0, &BROODGUARD_ELITE, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let elite = s.find_on_battlefield(P0, &BROODGUARD_ELITE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(elite)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BROODGUARD_ELITE).is_some());
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!(plus(&s, bear), 3);
}

/// Diplomatic Relations: your creature gets +1/+0 and vigilance, then deals
/// damage equal to its power to a creature an opponent controls.
#[test]
fn diplomatic_relations_pumps_then_fights_one_way() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[DIPLOMATIC_RELATIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIPLOMATIC_RELATIONS,
            vec![Target::Object(angel), Target::Object(mine)],
            Payment::from_pool(),
        )
        .is_err(),
        "the first target is a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIPLOMATIC_RELATIONS,
        vec![Target::Object(mine), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(3));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert_eq!(s.object(mine).unwrap().damage, 0, "one-way");
}

/// Drix Fatemaker: its enters trigger puts a +1/+1 counter on target
/// creature; your creatures with +1/+1 counters have trample (an
/// opponent's doesn't). Cast here for its warp cost {1}{G}.
#[test]
fn drix_fatemaker_counters_and_grants_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[DRIX_FATEMAKER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &DRIX_FATEMAKER, vec![], warp()));
    let drix = s.find_on_battlefield(P0, &DRIX_FATEMAKER).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Trample));
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!(plus(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(drix, Keyword::Trample), "no counter");
    assert!(!s.has_keyword(theirs, Keyword::Trample), "not yours");
}

/// Edge Rover (an artifact creature with reach): when it dies, each player
/// creates a Lander.
#[test]
fn edge_rover_gives_each_player_a_lander() {
    let s = Scenario::new()
        .battlefield(P0, &[EDGE_ROVER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rover = s.find_on_battlefield(P0, &EDGE_ROVER).unwrap();
    assert!(s.has_keyword(rover, Keyword::Reach));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(rover)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &EDGE_ROVER).is_some());
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 1);
    assert_eq!(tokens(&s, P1, &cards::token_ids::LANDER), 1);
}

/// Landfall on Eumidian Terrabotanist (gain 1), Eusocial Engineering (a
/// Robot) and Icecave Crasher (+1/+0); an opponent's land does nothing.
#[test]
fn green_landfall_creatures_and_enchantment_trigger() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                EUMIDIAN_TERRABOTANIST,
                EUSOCIAL_ENGINEERING,
                ICECAVE_CRASHER,
            ],
        )
        .hand(P0, &[FOREST])
        .build();
    let crasher = s.find_on_battlefield(P0, &ICECAVE_CRASHER).unwrap();
    assert!(s.has_keyword(crasher, Keyword::Trample));
    let mut s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 3);
    for _ in 0..3 {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(tokens(&s, P0, &cards::token_ids::ROBOT_2_2_COLORLESS), 1);
    assert_eq!((s.power(crasher), s.toughness(crasher)), (Some(5), Some(4)));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EUMIDIAN_TERRABOTANIST])
        .hand(P1, &[FOREST])
        .build();
    assert!(play_land(&s, P1, &FOREST).stack.is_empty());
}

/// Eusocial Engineering can be cast for its warp cost {1}{G}.
#[test]
fn eusocial_engineering_can_be_warped() {
    let s = Scenario::new()
        .hand(P0, &[EUSOCIAL_ENGINEERING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &EUSOCIAL_ENGINEERING, vec![], warp()));
    assert!(s.find_on_battlefield(P0, &EUSOCIAL_ENGINEERING).is_some());
}

/// Fungal Colossus costs {X} less, X the number of differently named lands
/// you control: two Forests and a Mountain make it {4}{G}.
#[test]
fn fungal_colossus_costs_less_per_differently_named_land() {
    let with = |mana| {
        Scenario::new()
            .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
            .hand(P0, &[FUNGAL_COLOSSUS])
            .mana(P0, ManaType::Green, mana)
            .build()
    };
    assert!(try_cast(&with(4), P0, &FUNGAL_COLOSSUS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &with(5),
        P0,
        &FUNGAL_COLOSSUS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FUNGAL_COLOSSUS).is_some());
}

/// Galactic Wayfarer makes a Lander as it enters.
#[test]
fn galactic_wayfarer_makes_a_lander() {
    let s = Scenario::new()
        .hand(P0, &[GALACTIC_WAYFARER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GALACTIC_WAYFARER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 1);
}

/// Gene Pollinator: {T}, tap an untapped permanent you control: one mana
/// of any color. It can't tap itself for the second cost, nor an
/// opponent's or a tapped permanent.
#[test]
fn gene_pollinator_taps_another_permanent_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GENE_POLLINATOR, EDGE_ROVER])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let pollinator = s.find_on_battlefield(P0, &GENE_POLLINATOR).unwrap();
    let rover = s.find_on_battlefield(P0, &EDGE_ROVER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let tapping = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::from_pool()
    };
    for bad in [pollinator, forest, theirs] {
        assert!(activate_for_mana(&s, P0, pollinator, 0, tapping(bad), ManaType::Blue).is_err());
    }
    let s = activate_for_mana(&s, P0, pollinator, 0, tapping(rover), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(pollinator).unwrap().tapped);
    assert!(s.object(rover).unwrap().tapped);
}

/// Germinating Wurm: you gain 2 life as it enters, also when warped.
#[test]
fn germinating_wurm_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[GERMINATING_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GERMINATING_WURM,
        vec![],
        warp(),
    )));
    assert!(s.find_on_battlefield(P0, &GERMINATING_WURM).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Glacier Godmaw: a Lander as it enters; landfall gives creatures you
/// control +1/+1, vigilance and haste until end of turn.
#[test]
fn glacier_godmaw_lander_and_landfall_team_pump() {
    let s = Scenario::new()
        .hand(P0, &[GLACIER_GODMAW])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GLACIER_GODMAW,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0, &cards::token_ids::LANDER), 1);

    let s = Scenario::new()
        .battlefield(P0, &[GLACIER_GODMAW, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let godmaw = s.find_on_battlefield(P0, &GLACIER_GODMAW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(godmaw, Keyword::Trample));
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(godmaw), Some(7));
    for k in [Keyword::Vigilance, Keyword::Haste] {
        assert!(s.has_keyword(bear, k));
        assert!(!s.has_keyword(theirs, k));
    }
    assert_eq!(s.power(theirs), Some(2));
}

/// Harmonious Grovestrider: */* equal to the lands you control; ward {2}.
#[test]
fn harmonious_grovestrider_counts_lands_and_has_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HARMONIOUS_GROVESTRIDER, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let strider = s.find_on_battlefield(P0, &HARMONIOUS_GROVESTRIDER).unwrap();
    assert_eq!((s.power(strider), s.toughness(strider)), (Some(3), Some(3)));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(strider)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.stack.is_empty(), "Bolt countered");
    assert!(
        s.find_on_battlefield(P0, &HARMONIOUS_GROVESTRIDER)
            .is_some()
    );
}

/// Hemosymbic Mite: when it becomes tapped (attacking), another creature
/// you control gets +X/+X, X its power (2 with a counter).
#[test]
fn hemosymbic_mite_pumps_another_creature_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEMOSYMBIC_MITE, BEAR_CUB])
        .counters(P0, &HEMOSYMBIC_MITE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let mite = s.find_on_battlefield(P0, &HEMOSYMBIC_MITE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[mite], P1);
    let s = resolve_top(&trigger_targets(&s, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!(s.power(mite), Some(2), "another creature, not itself");
}

/// Tapestry Warden (3/4): a creature you control with toughness greater
/// than its power stations using its toughness (rule 702.184c); others use
/// their power.
#[test]
fn tapestry_warden_stations_with_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMEN_CLASS_FRIGATE, TAPESTRY_WARDEN, SERRA_ANGEL])
        .build();
    let ship = s.find_on_battlefield(P0, &LUMEN_CLASS_FRIGATE).unwrap();
    let warden = s.find_on_battlefield(P0, &TAPESTRY_WARDEN).unwrap();
    let station = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let tap = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::from_pool()
    };
    let s2 = resolve_top(&activate(&s, P0, ship, station, vec![], tap(warden)).unwrap());
    let charge = mtg_engine::mechanics::station::charge();
    assert_eq!(s2.object(ship).unwrap().counter(&charge), 4);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    // The Angel is 4/4: its power.
    let s3 = resolve_top(&activate(&s, P0, ship, station, vec![], tap(angel)).unwrap());
    assert_eq!(s3.object(ship).unwrap().counter(&charge), 4);
}

/// Tapestry Warden: it assigns combat damage equal to its toughness.
#[test]
fn tapestry_warden_assigns_damage_by_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TAPESTRY_WARDEN])
        .build();
    let warden = s.find_on_battlefield(P0, &TAPESTRY_WARDEN).unwrap();
    let s = attack(&s, P0, &[warden], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert_eq!(s.player(P1).life, 16);
}

/// Close Encounter: "As an additional cost to cast this spell, choose a
/// creature you control or a warped creature card you own in exile. Close
/// Encounter deals damage equal to the power of the chosen creature or
/// card to target creature."
#[test]
fn close_encounter_deals_damage_equal_to_a_chosen_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, FOREST, FOREST])
        .hand(P0, &[CLOSE_ENCOUNTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let payment = |chosen: ObjectId| Payment {
        additional: vec![AdditionalCost::Choose(chosen)],
        ..Payment::tap(&forests)
    };
    assert!(
        try_cast(
            &s,
            P0,
            &CLOSE_ENCOUNTER,
            vec![Target::Object(theirs)],
            payment(theirs)
        )
        .is_err(),
        "not a creature you control"
    );

    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOSE_ENCOUNTER,
        vec![Target::Object(theirs)],
        payment(mine),
    ));

    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage"
    );
}

#[test]
fn close_encounter_may_choose_a_warped_creature_card_in_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, FOREST, FOREST])
        .graveyard(P0, &[TIMELINE_CULLER])
        .hand(P0, &[CLOSE_ENCOUNTER])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    // Timeline Culler is warped, then exiled at the beginning of the end
    // step (rule 702.185a).
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let culler = s.find_in_graveyard(P0, &TIMELINE_CULLER).unwrap();
    let s = cast_from(
        &s,
        P0,
        culler,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Warp),
            ..Payment::tap(&[swamp])
        },
    )
    .unwrap();
    let mut g = Game { s: resolve_top(&s) };
    g.advance_to(1, Step::End);
    g.resolve_top();
    let warped = exiled(&g.s, &TIMELINE_CULLER);
    let bear = g.s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forests = g.s.find_all_on_battlefield(P0, &FOREST);

    let s = resolve_top(&cast(
        &g.s,
        P0,
        &CLOSE_ENCOUNTER,
        vec![Target::Object(bear)],
        Payment {
            additional: vec![AdditionalCost::Choose(warped)],
            ..Payment::tap(&forests)
        },
    ));

    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "2 damage");
}

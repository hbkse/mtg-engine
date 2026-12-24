//! Behaviour tests for the white Dragons of Tarkir (DTK) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target choice with `target`, if one is asked.
fn target_if_asked(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

/// Arashin Foremost: double strike; when it enters or attacks, another
/// target Warrior you control gains double strike.
#[test]
fn arashin_foremost_gives_another_warrior_double_strike() {
    let s = Scenario::new()
        .hand(P0, &[ARASHIN_FOREMOST])
        .battlefield(P0, &[SEEKER_OF_THE_WAY, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let warrior = s.find_on_battlefield(P0, &SEEKER_OF_THE_WAY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARASHIN_FOREMOST,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, Target::Object(warrior));
    let s = settle(&s);
    assert!(s.has_keyword(warrior, Keyword::DoubleStrike));
    assert!(
        !s.has_keyword(bears, Keyword::DoubleStrike),
        "not a Warrior"
    );
    let f = s.find_on_battlefield(P0, &ARASHIN_FOREMOST).unwrap();
    assert!(s.has_keyword(f, Keyword::DoubleStrike));
}

/// Artful Maneuver: +2/+2, then rebound at your next upkeep.
#[test]
fn artful_maneuver_rebounds() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARTFUL_MANEUVER])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ARTFUL_MANEUVER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(
        s.exile
            .iter()
            .any(|id| s.objects[id].card.oracle_id.as_ref() == Some(&ARTFUL_MANEUVER)),
        "exiled by rebound"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

/// Aven Sunstriker: flying, double strike, megamorph (a counter on turning
/// it face up).
#[test]
fn aven_sunstriker_megamorphs() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_SUNSTRIKER])
        .mana(P0, ManaType::White, 8)
        .build();
    let id = s.find_in_hand(P0, &AVEN_SUNSTRIKER).unwrap();
    let morph = || Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::DoubleStrike));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Center Soul: protection from a chosen color, with rebound.
#[test]
fn center_soul_gives_protection_from_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CENTER_SOUL, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CENTER_SOUL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.objects[id].card.oracle_id.as_ref() == Some(&CENTER_SOUL)),
        "rebound exiles it"
    );
}

#[test]
fn champion_of_arashin_and_dragons_eye_sentry_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAMPION_OF_ARASHIN, DRAGONS_EYE_SENTRY])
        .build();
    let c = s.find_on_battlefield(P0, &CHAMPION_OF_ARASHIN).unwrap();
    let d = s.find_on_battlefield(P0, &DRAGONS_EYE_SENTRY).unwrap();
    assert!(s.has_keyword(c, Keyword::Lifelink));
    assert!(s.has_keyword(d, Keyword::Defender) && s.has_keyword(d, Keyword::FirstStrike));
    assert_eq!((s.power(d), s.toughness(d)), (Some(1), Some(3)));
}

/// Dromoka Dunecaster: taps a creature without flying only.
#[test]
fn dromoka_dunecaster_taps_a_creature_without_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[DROMOKA_DUNECASTER])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let d = s.find_on_battlefield(P0, &DROMOKA_DUNECASTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, d, "Tap target creature without flying");
    assert!(
        activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

/// Casts `card` face down from P0's hand and returns the new permanent.
fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(s, GameAction::turn_face_up(P0, id).payment(morph()).build())
}

#[test]
fn vanilla_white_dragons_of_tarkir_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[DROMOKA_WARRIOR, TERRITORIAL_ROC])
        .build();
    let w = s.find_on_battlefield(P0, &DROMOKA_WARRIOR).unwrap();
    let r = s.find_on_battlefield(P0, &TERRITORIAL_ROC).unwrap();
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(1)));
    assert_eq!((s.power(r), s.toughness(r)), (Some(1), Some(3)));
    assert!(s.has_keyword(r, Keyword::Flying));
}

#[test]
fn fate_forgotten_exiles_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[BRAVE_THE_SANDS, GRIZZLY_BEARS])
        .hand(P0, &[FATE_FORGOTTEN])
        .mana(P0, ManaType::White, 3)
        .build();
    let ench = s.find_on_battlefield(P1, &BRAVE_THE_SANDS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FATE_FORGOTTEN,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &FATE_FORGOTTEN,
        vec![Target::Object(ench)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BRAVE_THE_SANDS).is_none());
}

/// Graceblade Artisan: +2/+2 for each Aura attached to it.
#[test]
fn graceblade_artisan_grows_with_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[GRACEBLADE_ARTISAN])
        .attached(P0, &SIEGECRAFT, P0, &GRACEBLADE_ARTISAN)
        .build();
    let a = s.find_on_battlefield(P0, &GRACEBLADE_ARTISAN).unwrap();
    // 2/3, +2/+4 from Siegecraft, +2/+2 for that Aura.
    assert_eq!((s.power(a), s.toughness(a)), (Some(6), Some(9)));
}

/// Great Teacher's Decree: +2/+1 for the team, with rebound.
#[test]
fn great_teachers_decree_pumps_and_rebounds() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GREAT_TEACHERS_DECREE])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GREAT_TEACHERS_DECREE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(
        s.exile
            .iter()
            .any(|id| s.objects[id].card.oracle_id.as_ref() == Some(&GREAT_TEACHERS_DECREE))
    );
}

/// Herald of Dromoka: other Warriors you control have vigilance.
#[test]
fn herald_of_dromoka_gives_warriors_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_DROMOKA, SEEKER_OF_THE_WAY, GRIZZLY_BEARS])
        .build();
    let herald = s.find_on_battlefield(P0, &HERALD_OF_DROMOKA).unwrap();
    let warrior = s.find_on_battlefield(P0, &SEEKER_OF_THE_WAY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(herald, Keyword::Vigilance));
    assert!(s.has_keyword(warrior, Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
}

/// Hidden Dragonslayer: turned face up, it destroys a creature with power 4
/// or greater an opponent controls.
#[test]
fn hidden_dragonslayer_destroys_a_big_creature_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[HIDDEN_DRAGONSLAYER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let (s, id) = cast_face_down(&s, &HIDDEN_DRAGONSLAYER);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, Target::Object(angel));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Lightwalker: flying only while it has a +1/+1 counter.
#[test]
fn lightwalker_flies_with_a_counter() {
    let s = Scenario::new().battlefield(P0, &[LIGHTWALKER]).build();
    let l = s.find_on_battlefield(P0, &LIGHTWALKER).unwrap();
    assert!(!s.has_keyword(l, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTWALKER])
        .counters(P0, &LIGHTWALKER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let l = s.find_on_battlefield(P0, &LIGHTWALKER).unwrap();
    assert!(s.has_keyword(l, Keyword::Flying));
}

#[test]
fn misthoof_kirin_and_sandstorm_charger_megamorph() {
    let s = Scenario::new()
        .hand(P0, &[MISTHOOF_KIRIN])
        .mana(P0, ManaType::White, 6)
        .build();
    let (s, id) = cast_face_down(&s, &MISTHOOF_KIRIN);
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Vigilance));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    let s = Scenario::new()
        .hand(P0, &[SANDSTORM_CHARGER])
        .mana(P0, ManaType::White, 8)
        .build();
    let (s, id) = cast_face_down(&s, &SANDSTORM_CHARGER);
    let s = turn_up(&s, id);
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(5)));
}

/// Myth Realized: collects lore counters from noncreature spells and
/// {2}{W}, and becomes a creature of that size for {W}.
#[test]
fn myth_realized_becomes_a_creature_sized_by_lore_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[MYTH_REALIZED])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let m = s.find_on_battlefield(P0, &MYTH_REALIZED).unwrap();
    let lore = CounterKind::Named("lore".to_string());
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(m).unwrap().counter(&lore), 1);
    let i = ability_index(&s, m, "{2}{W}: Put a lore counter");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(m).unwrap().counter(&lore), 2);
    let i = ability_index(&s, m, "becomes a Monk Avatar");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(m).unwrap();
    assert!(c.has_subtype("Monk") && c.has_subtype("Avatar"));
    assert_eq!((s.power(m), s.toughness(m)), (Some(2), Some(2)));
}

/// Ojutai Exemplars: each mode of its noncreature-spell trigger.
#[test]
fn ojutai_exemplars_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[OJUTAI_EXEMPLARS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let cast_shock = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    // Mode 1: tap target creature.
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
    // Mode 2: first strike and lifelink.
    let s = build();
    let e = s.find_on_battlefield(P0, &OJUTAI_EXEMPLARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.has_keyword(e, Keyword::FirstStrike) && s.has_keyword(e, Keyword::Lifelink));
    // Mode 3: blinks, returning tapped.
    let s = build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 2)
    } else {
        s
    };
    let s = settle(&s);
    let e2 = s.find_on_battlefield(P0, &OJUTAI_EXEMPLARS).unwrap();
    assert!(s.object(e2).unwrap().tapped);
    let _ = cast_shock;
}

/// Orator of Ojutai: draws if you revealed a Dragon card or controlled a
/// Dragon as you cast it, but not otherwise.
#[test]
fn orator_of_ojutai_draws_with_a_dragon() {
    let build = |hand: &[OracleId], field: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[ORATOR_OF_OJUTAI])
            .hand(P0, hand)
            .battlefield(P0, field)
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    // No Dragon: nothing.
    let s = settle(&cast(
        &build(&[], &[]),
        P0,
        &ORATOR_OF_OJUTAI,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    // Controlling a Dragon.
    let s = settle(&cast(
        &build(&[], &[SUNSCORCH_REGENT]),
        P0,
        &ORATOR_OF_OJUTAI,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // Revealing a Dragon card from hand.
    let s = build(&[SHIELDHIDE_DRAGON], &[]);
    let dragon = s.find_in_hand(P0, &SHIELDHIDE_DRAGON).unwrap();
    let orator = s.find_in_hand(P0, &ORATOR_OF_OJUTAI).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, orator)
            .payment(Payment {
                additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Reveal(dragon)],
                ..Payment::from_pool()
            })
            .build(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Profound Journey: returns a permanent card; rebounds.
#[test]
fn profound_journey_returns_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[PROFOUND_JOURNEY])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .mana(P0, ManaType::White, 7)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PROFOUND_JOURNEY,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &PROFOUND_JOURNEY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Radiant Purge: only multicolored creatures and enchantments.
#[test]
fn radiant_purge_needs_a_multicolored_target() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, MANTIS_RIDER, ABZAN_ASCENDANCY])
        .hand(P0, &[RADIANT_PURGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let rider = s.find_on_battlefield(P1, &MANTIS_RIDER).unwrap();
    let asc = s.find_on_battlefield(P1, &ABZAN_ASCENDANCY).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RADIANT_PURGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let a = settle(&cast(
        &s,
        P0,
        &RADIANT_PURGE,
        vec![Target::Object(rider)],
        Payment::from_pool(),
    ));
    assert!(a.find_on_battlefield(P1, &MANTIS_RIDER).is_none());
    let b = settle(&cast(
        &s,
        P0,
        &RADIANT_PURGE,
        vec![Target::Object(asc)],
        Payment::from_pool(),
    ));
    assert!(b.find_on_battlefield(P1, &ABZAN_ASCENDANCY).is_none());
}

#[test]
fn resupply_gains_six_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[RESUPPLY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(&s, P0, &RESUPPLY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 26);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn secure_the_wastes_makes_x_warriors() {
    let s = Scenario::new()
        .hand(P0, &[SECURE_THE_WASTES])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &SECURE_THE_WASTES,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let n = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Warrior Token")
        .count();
    assert_eq!(n, 3);
}

/// Shieldhide Dragon: flying, lifelink; turned face up it puts a counter on
/// each other Dragon you control.
#[test]
fn shieldhide_dragon_pumps_other_dragons_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[SHIELDHIDE_DRAGON])
        .battlefield(P0, &[SUNSCORCH_REGENT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 10)
        .build();
    let regent = s.find_on_battlefield(P0, &SUNSCORCH_REGENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let (s, id) = cast_face_down(&s, &SHIELDHIDE_DRAGON);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(
        s.object(regent)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Lifelink));
}

/// Silkwrap: exiles a creature with mana value 3 or less an opponent
/// controls until it leaves.
#[test]
fn silkwrap_exiles_a_cheap_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[SILKWRAP])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SILKWRAP, vec![], Payment::from_pool()));
    let s = target_if_asked(&s, Target::Object(cub));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Strongarm Monk and Student of Ojutai: noncreature spells pump the team
/// and gain 2 life.
#[test]
fn strongarm_monk_and_student_of_ojutai_react_to_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[STRONGARM_MONK, STUDENT_OF_OJUTAI])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let monk = s.find_on_battlefield(P0, &STRONGARM_MONK).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(monk), Some(4));
    assert_eq!(s.player(P0).life, 22);
}

/// Sunscorch Regent: grows and gains life whenever an opponent casts a
/// spell.
#[test]
fn sunscorch_regent_punishes_opposing_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSCORCH_REGENT])
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let r = s.find_on_battlefield(P0, &SUNSCORCH_REGENT).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(r).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P0).life, 19, "20 - 2 + 1");
}

/// Surge of Righteousness: black or red creatures that are attacking or
/// blocking only; you gain 2 life.
#[test]
fn surge_of_righteousness_hits_black_or_red_combatants() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .battlefield(P1, &[SENGIR_VAMPIRE])
        .hand(P0, &[SURGE_OF_RIGHTEOUSNESS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vampire = s.find_on_battlefield(P1, &SENGIR_VAMPIRE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    // Out of combat there's no legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &SURGE_OF_RIGHTEOUSNESS,
            vec![Target::Object(vampire)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, vampire, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    // The blocking Vampire (black) is a legal target; the attacking Bears
    // (green) are not.
    assert!(
        try_cast(
            &s,
            P0,
            &SURGE_OF_RIGHTEOUSNESS,
            vec![Target::Object(bears)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &SURGE_OF_RIGHTEOUSNESS,
        vec![Target::Object(vampire)],
        Payment::tap(&plains),
    ));
    assert!(s.find_in_graveyard(P1, &SENGIR_VAMPIRE).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// P0 controls a Hill Giant (3/3) and Savannah Lions (2/1): bolster puts
/// its counters on the Lions, the least toughness.
fn bolster_board() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The +1/+1 counters on P0's Savannah Lions and Hill Giant.
fn bolstered(s: &GameState) -> (u32, u32) {
    let count = |card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    (count(&SAVANNAH_LIONS), count(&HILL_GIANT))
}

/// Declares `attacker` (P0's) attacking P1 and resolves what triggered,
/// stopping at a decision.
fn attack_with(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[attacker], P1);
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Anafenza, Kin-Tree Spirit: "Whenever another nontoken creature you
/// control enters, bolster 1."
#[test]
fn anafenza_kin_tree_spirit_bolsters_when_a_creature_enters() {
    let s = bolster_board()
        .battlefield(P0, &[ANAFENZA_KIN_TREE_SPIRIT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(bolstered(&s), (1, 0));
}

/// Aven Tactician: "Flying. When this creature enters, bolster 1."
#[test]
fn aven_tactician_bolsters_one() {
    let s = bolster_board()
        .hand(P0, &[AVEN_TACTICIAN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle_all(&cast(&s, P0, &AVEN_TACTICIAN, vec![], Payment::from_pool()));
    assert_eq!(bolstered(&s), (1, 0));
}

/// Dromoka Captain: "First strike. Whenever this creature attacks, bolster
/// 1."
#[test]
fn dromoka_captain_bolsters_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[DROMOKA_CAPTAIN, HILL_GIANT])
        .build();
    let captain = s.find_on_battlefield(P0, &DROMOKA_CAPTAIN).unwrap();
    assert!(s.has_keyword(captain, Keyword::FirstStrike));
    let s = attack_with(&s, captain);
    // The Captain (1/1) has the least toughness.
    assert_eq!(
        s.object(captain)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Echoes of the Kin Tree: "{2}{W}: Bolster 1."
#[test]
fn echoes_of_the_kin_tree_bolsters_for_mana() {
    let s = bolster_board()
        .battlefield(P0, &[ECHOES_OF_THE_KIN_TREE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let echoes = s.find_on_battlefield(P0, &ECHOES_OF_THE_KIN_TREE).unwrap();
    let s = settle_all(&activate(&s, P0, echoes, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(bolstered(&s), (1, 0));
}

/// Enduring Victory: "Destroy target attacking or blocking creature.
/// Bolster 1."
#[test]
fn enduring_victory_destroys_an_attacker_and_bolsters() {
    let s = bolster_board()
        .active_player(P1)
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ENDURING_VICTORY])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Not attacking: not a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &ENDURING_VICTORY,
            vec![Target::Object(bears)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let s = settle_all(&cast(
        &s,
        P0,
        &ENDURING_VICTORY,
        vec![Target::Object(bears)],
        Payment::tap(&plains),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(bolstered(&s), (1, 0));
}

/// Gleam of Authority: "Enchanted creature gets +1/+1 for each +1/+1
/// counter on other creatures you control. Enchanted creature has vigilance
/// and '{W}, {T}: Bolster 1.'"
#[test]
fn gleam_of_authority_grows_with_others_counters_and_grants_bolster() {
    let s = bolster_board()
        .hand(P0, &[GLEAM_OF_AUTHORITY])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = settle_all(&cast(
        &s,
        P0,
        &GLEAM_OF_AUTHORITY,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    assert_eq!(s.power(giant), Some(3));
    let index = ability_index(&s, giant, "Bolster");
    let s = settle_all(&activate(&s, P0, giant, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(bolstered(&s), (1, 0));
    // One counter on another creature: +1/+1.
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(4)));
}

/// Sandcrafter Mage: "When this creature enters, bolster 1."
#[test]
fn sandcrafter_mage_bolsters_one() {
    let s = bolster_board()
        .hand(P0, &[SANDCRAFTER_MAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &SANDCRAFTER_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(bolstered(&s), (1, 0));
}

/// Scale Blessing: "Bolster 1, then put a +1/+1 counter on each creature
/// you control with a +1/+1 counter on it."
#[test]
fn scale_blessing_bolsters_then_doubles_up() {
    let s = bolster_board()
        .hand(P0, &[SCALE_BLESSING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle_all(&cast(&s, P0, &SCALE_BLESSING, vec![], Payment::from_pool()));
    assert_eq!(bolstered(&s), (2, 0));
}

/// Rules 702.17b, 509.1b: it can block a flying Dragon as though it had
/// reach, but not another flier.
#[test]
fn dragon_hunter_blocks_dragons_as_though_it_had_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIVAN_DRAGON, WIND_DRAKE])
        .battlefield(P1, &[DRAGON_HUNTER])
        .build();
    let dragon = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let drake = s.find_on_battlefield(P0, &WIND_DRAKE).unwrap();
    let hunter = s.find_on_battlefield(P1, &DRAGON_HUNTER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dragon, drake], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |pair: (ObjectId, ObjectId)| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: pair.0,
                    attacker: pair.1,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block((hunter, drake)).is_err(), "not a Dragon");
    assert!(try_block((hunter, dragon)).is_ok());
}

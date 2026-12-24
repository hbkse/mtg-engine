//! Avatar: The Last Airbender Eternal (TLE) multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The permanents `player` controls with this name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Mai and Zuko: Ally spells and artifact spells at instant speed, others
/// not; firebending 3.
#[test]
fn mai_and_zuko_cast_allies_and_artifacts_with_flash() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .battlefield(P0, &[MAI_AND_ZUKO])
        .hand(P0, &[FIRST_TIME_FLYER, BONESPLITTER, BEAR_CUB])
        .build();
    let s = act(&s, GameAction::pass(P1));
    for (card, castable) in [
        (FIRST_TIME_FLYER, true),
        (BONESPLITTER, true),
        (BEAR_CUB, false),
    ] {
        let cast = try_cast(&s, P0, &card, vec![], Payment::from_pool());
        assert_eq!(cast.is_ok(), castable, "{card}");
    }

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAI_AND_ZUKO])
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &MAI_AND_ZUKO)], P1));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
}

/// Aang and Katara count P0's tapped artifacts and creatures, an artifact
/// creature once, as the ability resolves.
#[test]
fn aang_and_katara_make_an_ally_per_tapped_permanent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield_tapped(P0, &[BEAR_CUB, BONESPLITTER, ORNITHOPTER, FOREST])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[AANG_AND_KATARA])
        .build();
    let s = resolve_top(&play(&s, P0, &AANG_AND_KATARA, vec![]));
    assert_eq!(named(&s, P0, "Ally Token").len(), 3);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AANG_AND_KATARA])
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &AANG_AND_KATARA)], P1));
    assert_eq!(named(&s, P0, "Ally Token").len(), 1, "itself, attacking");
}

/// Toph, Greatest Earthbender: earthbends for the mana spent on her; land
/// creatures have double strike.
#[test]
fn toph_greatest_earthbender_earthbends_for_the_mana_spent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[TOPH_GREATEST_EARTHBENDER])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play(&s, P0, &TOPH_GREATEST_EARTHBENDER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert_eq!(pt(&s, forest), (4, 4));
    assert!(s.has_keyword(forest, Keyword::DoubleStrike));
    let toph = bf(&s, P0, &TOPH_GREATEST_EARTHBENDER);
    assert!(!s.has_keyword(toph, Keyword::DoubleStrike));
}

/// Rule 608.2h: the mana spent on her is known after she has died.
#[test]
fn toph_greatest_earthbender_earthbends_after_dying() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[TOPH_GREATEST_EARTHBENDER, LIGHTNING_BOLT])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play(&s, P0, &TOPH_GREATEST_EARTHBENDER, vec![]);
    let toph = bf(&s, P0, &TOPH_GREATEST_EARTHBENDER);
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&play(&s, P0, &LIGHTNING_BOLT, vec![obj(toph)]));
    assert_eq!(pt(&s, forest), (4, 4));
}

/// Toph put onto the battlefield without being cast: no mana was spent, so
/// the land becomes a 0/0 and dies, and comes back tapped.
#[test]
fn toph_greatest_earthbender_not_cast_earthbends_zero() {
    let blink = CardDefinition::instant(OracleId::new("test-blink"), "Blink", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("gone"),
            Effect::put_onto_battlefield(Objects::named("gone")),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, TOPH_GREATEST_EARTHBENDER])
        .card_in_hand(P0, blink)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let toph = bf(&s, P0, &TOPH_GREATEST_EARTHBENDER);
    let card = s.find_in_hand_named(P0, "Blink").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![obj(toph)], Payment::from_pool()).unwrap());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(forest)]));
    assert!(s.object(forest).is_none_or(|o| !o.is_on_battlefield()));
    let s = resolve_stack(&s);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

/// Sokka and Suki: an entering Ally (themselves included) may take an
/// Equipment P0 controls; an entering Equipment brings an Ally.
#[test]
fn sokka_and_suki_equip_entering_allies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BONESPLITTER])
        .battlefield(P1, &[HOOK_SWORDS])
        .hand(P0, &[SOKKA_AND_SUKI, HOOK_SWORDS, BEAR_CUB])
        .build();
    let splitter = bf(&s, P0, &BONESPLITTER);
    let s = play(&s, P0, &SOKKA_AND_SUKI, vec![]);
    let pair = bf(&s, P0, &SOKKA_AND_SUKI);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &HOOK_SWORDS))],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(splitter)]));
    assert_eq!(s.object(splitter).unwrap().attached_to, Some(pair));

    // Not an Ally.
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());

    // An Equipment entering: its own trigger and theirs each make an Ally.
    let mut s = play(&s, P0, &HOOK_SWORDS, vec![]);
    for _ in 0..10 {
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert!(s.stack.is_empty());
    assert_eq!(named(&s, P0, "Ally Token").len(), 2);
    assert_eq!(s.object(splitter).unwrap().attached_to, Some(pair));
}

#[test]
fn aang_a_lot_to_learn_has_vigilance_with_a_lesson() {
    let with = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[AANG_A_LOT_TO_LEARN])
            .graveyard(P0, graveyard)
            .graveyard(P1, &[ROCKALANCHE])
            .build();
        s.has_keyword(bf(&s, P0, &AANG_A_LOT_TO_LEARN), Keyword::Vigilance)
    };
    assert!(with(&[ROCKALANCHE]));
    assert!(!with(&[LIGHTNING_BOLT]));
}

#[test]
fn aang_a_lot_to_learn_grows_when_your_other_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[AANG_A_LOT_TO_LEARN, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let aang = bf(&s, P0, &AANG_A_LOT_TO_LEARN);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bf(&s, P1, &BEAR_CUB))]);
    assert!(s.stack.is_empty(), "an opponent's creature");
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bf(&s, P0, &BEAR_CUB))]);
    assert_eq!(counters(&resolve_top(&s), aang), 1);
}

#[test]
fn hook_swords_arm_an_ally_during_your_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HOOK_SWORDS])
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &HOOK_SWORDS, vec![]));
    let ally = named(&s, P0, "Ally Token")[0];
    let swords = bf(&s, P0, &HOOK_SWORDS);
    assert_eq!(s.object(swords).unwrap().attached_to, Some(ally));
    assert_eq!(pt(&s, ally), (2, 2));
    assert!(s.has_keyword(ally, Keyword::FirstStrike));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, ally), (1, 1), "the opponent's turn");
    assert!(!s.has_keyword(ally, Keyword::FirstStrike));
}

/// Katara cast with or without her waterbend {2}, two artifacts paying it;
/// her enters trigger resolved.
fn katara(waterbend: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[BONESPLITTER, ORNITHOPTER])
        .hand(P0, &[KATARA_SEEKING_REVENGE, FOREST])
        .library(P0, &[PLAINS, PLAINS])
        .graveyard(P0, &[ROCKALANCHE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let helpers = vec![bf(&s, P0, &BONESPLITTER), bf(&s, P0, &ORNITHOPTER)];
    let payment = Payment {
        additional: if waterbend {
            vec![
                AdditionalCost::OptionalCost,
                AdditionalCost::Waterbend(helpers),
            ]
        } else {
            vec![]
        },
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &KATARA_SEEKING_REVENGE, vec![], payment);
    resolve_top(&resolve_top(&s))
}

#[test]
fn katara_seeking_revenge_discards_unless_waterbent() {
    let s = katara(true);
    assert!(s.object(bf(&s, P0, &BONESPLITTER)).unwrap().tapped);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).hand.len(), 2);
    let me = bf(&s, P0, &KATARA_SEEKING_REVENGE);
    assert_eq!(pt(&s, me), (4, 4), "one Lesson card");

    let s = katara(false);
    assert!(!s.object(bf(&s, P0, &BONESPLITTER)).unwrap().tapped);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Rule 608.2h: whether her additional cost was paid is known after she has
/// died.
#[test]
fn katara_seeking_revenge_dying_in_response_still_knows_her_cost() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KATARA_SEEKING_REVENGE, FOREST, LIGHTNING_BOLT])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::OptionalCost],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &KATARA_SEEKING_REVENGE, vec![], payment));
    let me = bf(&s, P0, &KATARA_SEEKING_REVENGE);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(me)]);
    assert!(s.find_in_graveyard(P0, &KATARA_SEEKING_REVENGE).is_some());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2, "drew, and kept both");
}

#[test]
fn stand_united_scries_for_an_ally() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[INVASION_REINFORCEMENTS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[STAND_UNITED])
        .unknown_library(P0, 3)
        .build();
    let ally = bf(&s, P0, &INVASION_REINFORCEMENTS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let on_ally = play(&s, P0, &STAND_UNITED, vec![obj(ally)]);
    assert_eq!(pt(&on_ally, ally), (3, 3));
    keep_all(&on_ally);
    let on_bear = play(&s, P0, &STAND_UNITED, vec![obj(bear)]);
    assert_eq!(pt(&on_bear, bear), (4, 4));
    assert!(on_bear.pending.is_none());
}

#[test]
fn zuko_seeking_honor_strikes_first_after_a_noncreature_spell() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZUKO_SEEKING_HONOR])
        .hand(P0, &[BEAR_CUB, BONESPLITTER])
        .build();
    let zuko = bf(&s, P0, &ZUKO_SEEKING_HONOR);
    let creature = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let s = play(&s, P0, &BONESPLITTER, vec![]);
    assert!(s.has_keyword(zuko, Keyword::FirstStrike));
    // Firebending 1, then the counter for the damage.
    let s = attack(&to_declare_attackers(&s), P0, &[zuko], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(counters(&resolve_top(&s), zuko), 1);
}

/// Hog-Monkey Rampage: the counter goes on a creature with power 4 or
/// greater before the fight, which happens either way.
#[test]
fn hog_monkey_rampage_grows_a_big_creature_then_fights() {
    let run = |mine: OracleId| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, std::slice::from_ref(&mine))
            .battlefield(P1, &[BORBORYGMOS])
            .hand(P0, &[HOG_MONKEY_RAMPAGE])
            .build();
        let (a, b) = (bf(&s, P0, &mine), bf(&s, P1, &BORBORYGMOS));
        assert!(
            try_cast(
                &s,
                P0,
                &HOG_MONKEY_RAMPAGE,
                vec![obj(b), obj(a)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = play(&s, P0, &HOG_MONKEY_RAMPAGE, vec![obj(a), obj(b)]);
        let grew = s
            .object(a)
            .filter(|o| o.is_on_battlefield())
            .is_some_and(|_| counters(&s, a) == 1);
        (
            grew,
            s.object(b)
                .filter(|o| o.is_on_battlefield())
                .map(|o| o.damage),
        )
    };
    // Craw Wurm is a 7/5 when it deals its damage, and Borborygmos dies.
    assert_eq!(run(CRAW_WURM).1, None);
    // A 10/10 lives to show its counter.
    assert_eq!(run(GIGANTOSAURUS), (true, None));
    assert_eq!(run(BEAR_CUB), (false, Some(2)), "power 2");
}

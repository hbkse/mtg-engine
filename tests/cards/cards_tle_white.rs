//! Behaviour tests for the white Avatar: The Last Airbender Eternal (TLE)
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Whether the active player P0's opponent can target `target` with a
/// Shock (P0 passes first).
fn opponent_can_shock(s: &GameState, target: Target) -> bool {
    let s = act(s, GameAction::pass(P0));
    try_cast(&s, P1, &SHOCK, vec![target], Payment::from_pool()).is_ok()
}

/// Whether P0 can't choose `target` for the trigger being put on the stack.
fn refuses_target(s: &GameState, target: ObjectId) -> bool {
    let choice = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(target)],
    };
    apply(s, choice, &ApplyFlags::NONE).is_err()
}

fn is_airbent(s: &GameState, card: &OracleId) -> bool {
    s.object(exiled(s, card)).unwrap().airbent
}

/// Appa, the Vigilant: himself or another Ally of yours entering gives your
/// creatures +1/+1, flying and vigilance; an opponent's Ally doesn't.
#[test]
fn appa_the_vigilant_rallies_for_himself_and_other_allies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(
            P0,
            &[APPA_THE_VIGILANT, KYOSHI_WARRIOR_GUARD, SAVANNAH_LIONS],
        )
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&play(&s, P0, &APPA_THE_VIGILANT, vec![]));
    let appa = bf(&s, P0, &APPA_THE_VIGILANT);
    assert_eq!(pt(&s, bear), (3, 3));
    assert_eq!(pt(&s, appa), (7, 7));
    assert!(s.has_keyword(bear, Keyword::Flying) && s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P1, &SAVANNAH_LIONS), Keyword::Flying));
    let s = resolve_top(&play(&s, P0, &KYOSHI_WARRIOR_GUARD, vec![]));
    assert_eq!(pt(&s, bear), (4, 4));
    let s = play(&s, P0, &SAVANNAH_LIONS, vec![]);
    assert!(s.stack.is_empty(), "not an Ally");
}

/// Sokka's Charge: Allies have double strike and lifelink on your turn only.
#[test]
fn sokkas_charge_works_during_your_turn() {
    let at = |active| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[SOKKAS_CHARGE, KYOSHI_WARRIOR_GUARD, BEAR_CUB])
            .build();
        let has = |card: &OracleId| {
            let id = bf(&s, P0, card);
            (
                s.has_keyword(id, Keyword::DoubleStrike),
                s.has_keyword(id, Keyword::Lifelink),
            )
        };
        (has(&KYOSHI_WARRIOR_GUARD), has(&BEAR_CUB))
    };
    assert_eq!(at(P0), ((true, true), (false, false)));
    assert_eq!(at(P1), ((false, false), (false, false)));
}

/// Earthshape: creatures no more powerful than the earthbent land (itself
/// included), and you, are protected.
#[test]
fn earthshape_protects_the_creatures_up_to_the_lands_power() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[EARTHSHAPE])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARTHSHAPE,
        vec![obj(lands[0])],
        Payment::tap(&lands),
    ));
    let (bear, angel) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SERRA_ANGEL));
    assert_eq!(pt(&s, lands[0]), (3, 3));
    for (id, protected) in [(lands[0], true), (bear, true), (angel, false)] {
        assert_eq!(s.has_keyword(id, Keyword::Hexproof), protected);
        assert_eq!(s.has_keyword(id, Keyword::Indestructible), protected);
    }
    assert!(!opponent_can_shock(&s, Target::Player(P0)));
    assert!(!opponent_can_shock(&s, obj(bear)));
    assert!(opponent_can_shock(&s, obj(angel)));
}

/// Earthshape already pumped by an earlier earthbend: the land's power now,
/// not 3, is the bound.
#[test]
fn earthshape_reads_the_lands_power_as_it_resolves() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PLAINS, SERRA_ANGEL])
        .counters(P0, &PLAINS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[EARTHSHAPE])
        .build();
    let land = bf(&s, P0, &PLAINS);
    let s = play(&s, P0, &EARTHSHAPE, vec![obj(land)]);
    assert_eq!(pt(&s, land), (4, 4));
    assert!(s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::Indestructible));
}

/// Air Nomad Student: a counter at your end step unless it attacked.
#[test]
fn air_nomad_student_grows_when_it_stays_home() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AIR_NOMAD_STUDENT, BEAR_CUB])
        .build();
    let student = bf(&s, P0, &AIR_NOMAD_STUDENT);
    let home = through_end_step(&attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1));
    assert_eq!(plus_counters(&home, student), 1);
    let away = through_end_step(&attack(&s, P0, &[student], P1));
    assert_eq!(plus_counters(&away, student), 0);
}

/// The Duke enters with a +1/+1 counter.
#[test]
fn the_duke_enters_with_a_counter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_DUKE_REBEL_SENTRY])
        .build();
    let s = play(&s, P0, &THE_DUKE_REBEL_SENTRY, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &THE_DUKE_REBEL_SENTRY)), (1, 2));
}

/// The Duke: any counter of his pays for a +1/+1 counter and hexproof on
/// another creature of yours; not on himself.
#[test]
fn the_duke_hands_a_counter_to_another_creature() {
    let charge = || CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[THE_DUKE_REBEL_SENTRY, BEAR_CUB])
        .counters(P0, &THE_DUKE_REBEL_SENTRY, charge(), 1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let duke = bf(&s, P0, &THE_DUKE_REBEL_SENTRY);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, duke, "Remove a counter");
    let paid = |counter| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            duke, counter, 1,
        )])],
        ..Payment::default()
    };
    let on = |target, counter| activate(&s, P0, duke, i, vec![obj(target)], paid(counter));
    assert!(on(duke, charge()).is_err(), "another");
    assert!(on(bf(&s, P1, &SAVANNAH_LIONS), charge()).is_err(), "yours");
    assert!(on(bear, CounterKind::PlusOnePlusOne).is_err(), "none there");
    let s = resolve_top(&on(bear, charge()).unwrap());
    assert!(s.object(duke).unwrap().tapped);
    assert_eq!(s.object(duke).unwrap().counter(&charge()), 0);
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
}

/// Inspired Insurgent destroys an artifact or enchantment, not a creature.
#[test]
fn inspired_insurgent_destroys_an_artifact_or_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[INSPIRED_INSURGENT])
        .battlefield(P1, &[PACIFISM, BEAR_CUB])
        .build();
    let use_on = |t| use_ability(&s, P0, &INSPIRED_INSURGENT, "Destroy", vec![obj(t)]);
    assert!(use_on(bf(&s, P1, &BEAR_CUB)).is_err());
    let s = resolve_top(&use_on(bf(&s, P1, &PACIFISM)).unwrap());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_in_graveyard(P0, &INSPIRED_INSURGENT).is_some());
}

fn jet_attacks() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JET_REBEL_LEADER])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                FOREST,
                BEAR_CUB,
                KINDLY_CUSTOMER,
                ISLAND,
                SAVANNAH_LIONS,
            ],
        )
        .build();
    let jet = bf(&s, P0, &JET_REBEL_LEADER);
    resolve_top(&attack(&s, P0, &[jet], P1))
}

/// Jet, Rebel Leader: a creature card of mana value 3 or less from the top
/// five enters tapped and attacking; the rest go to the bottom.
#[test]
fn jet_rebel_leader_finds_an_attacker() {
    let s = jet_attacks();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    for wrong in [angel, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![wrong]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "mana value 5, or the sixth card"
        );
    }
    let s = choose(&s, P0, vec![bear]);
    let bear = s.object(bf(&s, P0, &BEAR_CUB)).unwrap();
    assert!(bear.tapped);
    assert_eq!(bear.attacking, Some(AttackTarget::Player(P1)));
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P0).library[0], lions, "now on top");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 3 - 2);
}

/// Jet, Rebel Leader: "you may".
#[test]
fn jet_rebel_leader_may_decline() {
    let s = choose(&jet_attacks(), P0, vec![]);
    assert_eq!(s.permanents().count(), 1);
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Kindly Customer draws a card and Koala-Sheep gains 3 life as they enter.
#[test]
fn kindly_customer_draws_and_koala_sheep_gains_life() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KINDLY_CUSTOMER, KOALA_SHEEP])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&play(&s, P0, &KINDLY_CUSTOMER, vec![]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&play(&s, P0, &KOALA_SHEEP, vec![]));
    assert_eq!(s.player(P0).life, 23);
}

/// Monk Gyatso may airbend another creature of yours that becomes a target,
/// before the spell resolves; he doesn't see himself targeted.
#[test]
fn monk_gyatso_airbends_a_targeted_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MONK_GYATSO, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SHOCK])
        .build();
    let shock = |t| cast(&s, P0, &SHOCK, vec![obj(t)], Payment::from_pool());
    assert_eq!(shock(bf(&s, P0, &MONK_GYATSO)).stack.len(), 1);
    assert_eq!(shock(bf(&s, P1, &SAVANNAH_LIONS)).stack.len(), 1);
    let s = resolve_top(&shock(bf(&s, P0, &BEAR_CUB)));
    let no = resolve_top(&option(&s, P0, 0));
    assert!(no.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let yes = option(&s, P0, 1);
    assert!(is_airbent(&yes, &BEAR_CUB));
    let yes = resolve_top(&yes);
    let pay = Payment {
        alternative: Some(AlternativeCost::Airbend),
        ..Payment::from_pool()
    };
    let yes = cast_from(&yes, P0, exiled(&yes, &BEAR_CUB), vec![], pay).unwrap();
    bf(&resolve_top(&yes), P0, &BEAR_CUB);
}

/// Pipsqueak can't attack alone, unless he has a +1/+1 counter.
#[test]
fn pipsqueak_attacks_alone_only_with_a_counter() {
    let at = |counters| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PIPSQUEAK_REBEL_STRONGARM, BEAR_CUB])
            .counters(
                P0,
                &PIPSQUEAK_REBEL_STRONGARM,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .build()
    };
    let s = at(0);
    let (pip, bear) = (
        bf(&s, P0, &PIPSQUEAK_REBEL_STRONGARM),
        bf(&s, P0, &BEAR_CUB),
    );
    assert!(try_declare_attack(&s, P0, &[pip], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[pip, bear], P1).is_ok());
    let s = at(1);
    let pip = bf(&s, P0, &PIPSQUEAK_REBEL_STRONGARM);
    assert!(try_declare_attack(&s, P0, &[pip], P1).is_ok());
}

/// Sokka, Swordmaster: Equipment spells cost {1} less for each Ally you
/// control, himself included; not other artifacts.
#[test]
fn sokka_swordmaster_makes_equipment_cheaper() {
    let can = |mana, card: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[SOKKA_SWORDMASTER, KYOSHI_WARRIOR_GUARD])
            .battlefield(P1, &[KYOSHI_WARRIOR_GUARD])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, mana)
            .build();
        try_cast(&s, P0, &card, vec![], Payment::from_pool()).is_ok()
    };
    // Loxodon Warhammer costs {3}, Prophetic Prism {2}.
    assert!(can(1, LOXODON_WARHAMMER));
    assert!(!can(0, LOXODON_WARHAMMER));
    assert!(!can(1, PROPHETIC_PRISM));
}

/// Sokka, Swordmaster: at your combat, he picks up up to one Equipment.
#[test]
fn sokka_swordmaster_picks_up_an_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[SOKKA_SWORDMASTER, LOXODON_WARHAMMER])
        .battlefield(P1, &[LOXODON_WARHAMMER])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let theirs = bf(&s, P1, &LOXODON_WARHAMMER);
    assert!(refuses_target(&s, theirs));
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    let sokka = bf(&s, P0, &SOKKA_SWORDMASTER);
    assert_eq!(pt(&none, sokka), (3, 3));
    let hammer = bf(&s, P0, &LOXODON_WARHAMMER);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(hammer)]));
    assert_eq!(s.object(hammer).unwrap().attached_to, Some(sokka));
    assert_eq!(pt(&s, sokka), (6, 3));
}

/// Sokka's Sword Training: +2/+2 and a Clue.
#[test]
fn sokkas_sword_training_pumps_and_makes_a_clue() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SOKKAS_SWORD_TRAINING])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &SOKKAS_SWORD_TRAINING, vec![obj(bear)]);
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

/// Suki, Kyoshi Captain: other Warriors get +1/+1; {3}{W} gives attacking
/// Warriors (herself too) double strike.
#[test]
fn suki_kyoshi_captain_leads_warriors() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                SUKI_KYOSHI_CAPTAIN,
                KYOSHI_WARRIOR_GUARD,
                BEAR_CUB,
                KARGAN_WARLEADER,
            ],
        )
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let [suki, guard, bear, home] = [
        SUKI_KYOSHI_CAPTAIN,
        KYOSHI_WARRIOR_GUARD,
        BEAR_CUB,
        KARGAN_WARLEADER,
    ]
    .map(|c| bf(&s, P0, &c));
    // Kargan Warleader gives other Warriors +1/+1 as well.
    assert_eq!(pt(&s, suki), (4, 4));
    assert_eq!(pt(&s, guard), (4, 5));
    assert_eq!(pt(&s, bear), (2, 2));
    let s = attack(&s, P0, &[suki, guard, bear], P1);
    let i = ability_index(&s, suki, "double strike");
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&activate(&s, P0, suki, i, vec![], Payment::tap(&lands)).unwrap());
    let has = |id| s.has_keyword(id, Keyword::DoubleStrike);
    assert!(has(suki) && has(guard));
    assert!(!has(bear), "not a Warrior");
    assert!(!has(home), "not attacking");
}

/// A creature of P0's bounced this turn (with Unsummon).
fn a_creature_left(s: &GameState) -> GameState {
    let bear = bf(s, P0, &BEAR_CUB);
    play(s, P0, &UNSUMMON, vec![obj(bear)])
}

/// Tale of Momo: {2} less if a creature left the battlefield under your
/// control this turn; it finds an Ally creature card, from either zone.
#[test]
fn tale_of_momo_costs_less_and_finds_an_ally() {
    let with = |mana| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[TALE_OF_MOMO, UNSUMMON])
            .library(P0, &[FOREST, APPA_THE_VIGILANT, SERRA_ANGEL])
            .graveyard(P0, &[KYOSHI_WARRIOR_GUARD, BEAR_CUB])
            .mana(P0, ManaType::White, mana)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let cast_it = |s: &GameState| try_cast(s, P0, &TALE_OF_MOMO, vec![], Payment::from_pool());
    assert!(cast_it(&with(1)).is_err());
    assert!(cast_it(&with(2)).is_ok(), "{{2}}{{W}} in full");
    let s = resolve_top(&cast_it(&a_creature_left(&with(1))).unwrap());
    // Both zones: which to search comes first.
    let s = option(&s, P0, 2);
    let appa = find_in_library(&s, P0, &APPA_THE_VIGILANT).unwrap();
    let guard = s.find_in_graveyard(P0, &KYOSHI_WARRIOR_GUARD).unwrap();
    for (pick, card) in [(appa, APPA_THE_VIGILANT), (guard, KYOSHI_WARRIOR_GUARD)] {
        let s = choose(&s, P0, vec![pick]);
        assert!(s.find_in_hand(P0, &card).is_some());
    }
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bear],
    };
    assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err(), "not an Ally");
}

/// That's Rough Buddy: one counter, or two if a creature left the
/// battlefield under your control this turn; and a card.
#[test]
fn thats_rough_buddy_puts_one_or_two_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[THATS_ROUGH_BUDDY, UNSUMMON])
        .library(P0, &[FOREST])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let buddy = |s: &GameState| {
        let s = play(s, P0, &THATS_ROUGH_BUDDY, vec![obj(angel)]);
        assert!(s.find_in_hand(P0, &FOREST).is_some());
        plus_counters(&s, angel)
    };
    assert_eq!(buddy(&s), 1);
    assert_eq!(buddy(&a_creature_left(&s)), 2);
    let theirs = play(&s, P0, &UNSUMMON, vec![obj(bf(&s, P1, &BEAR_CUB))]);
    assert_eq!(buddy(&theirs), 1, "not under your control");
}

/// Toucan-Puffin gives a creature you control +2/+0.
#[test]
fn toucan_puffin_pumps_your_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TOUCAN_PUFFIN])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &TOUCAN_PUFFIN, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (4, 2));
}

/// Aang, Air Nomad gives your other creatures vigilance.
#[test]
fn aang_air_nomad_gives_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[AANG_AIR_NOMAD, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &AANG_AIR_NOMAD), Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::Vigilance));
}

/// Aang's Defense: only a blocking creature you control.
#[test]
fn aangs_defense_helps_your_blocker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL, PLAINS])
        .hand(P0, &[AANGS_DEFENSE])
        .library(P0, &[FOREST])
        .build();
    let (bear, lions) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &SAVANNAH_LIONS));
    let s = attack(&s, P1, &[lions], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&block(&s, P0, bear, lions), GameAction::pass(P1));
    let land = bf(&s, P0, &PLAINS);
    let on = |t| try_cast(&s, P0, &AANGS_DEFENSE, vec![obj(t)], Payment::tap(&[land]));
    assert!(on(bf(&s, P0, &SERRA_ANGEL)).is_err(), "not blocking");
    assert!(on(lions).is_err(), "attacking, and not yours");
    let s = resolve_top(&on(bear).unwrap());
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Allied Teamwork: an Ally token, and Allies get +1/+1.
#[test]
fn allied_teamwork_makes_and_pumps_allies() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ALLIED_TEAMWORK])
        .build();
    let s = resolve_top(&play(&s, P0, &ALLIED_TEAMWORK, vec![]));
    let ally = s.find_on_battlefield_named(P0, "Ally Token").unwrap();
    assert_eq!(pt(&s, ally), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
}

/// Appa, Aang's Companion: another attacking creature without flying gains
/// it.
#[test]
fn appa_aangs_companion_lifts_another_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[APPA_AANGS_COMPANION, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let [appa, bear, lions] =
        [APPA_AANGS_COMPANION, BEAR_CUB, SAVANNAH_LIONS].map(|c| bf(&s, P0, &c));
    let s = attack(&s, P0, &[appa, bear], P1);
    for wrong in [appa, lions] {
        assert!(refuses_target(&s, wrong));
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Katara, Heroic Healer: a counter on each other creature you control.
#[test]
fn katara_heroic_healer_strengthens_the_others() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[KATARA_HEROIC_HEALER])
        .build();
    let s = resolve_top(&play(&s, P0, &KATARA_HEROIC_HEALER, vec![]));
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &SAVANNAH_LIONS)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &KATARA_HEROIC_HEALER)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P1, &SERRA_ANGEL)), 0);
}

/// Momo, Rambunctious Rascal: 4 damage to an opponent's tapped creature.
#[test]
fn momo_rambunctious_rascal_hits_a_tapped_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P0, &[MOMO_RAMBUNCTIOUS_RASCAL])
        .build();
    let s = play(&s, P0, &MOMO_RAMBUNCTIOUS_RASCAL, vec![]);
    for player in [P0, P1] {
        assert!(refuses_target(&s, bf(&s, player, &BEAR_CUB)));
    }
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Sledding Otter-Penguin: {3}: a +1/+1 counter. Wolf Cove Villager enters
/// tapped.
#[test]
fn sledding_otter_penguin_grows_and_wolf_cove_villager_enters_tapped() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SLEDDING_OTTER_PENGUIN])
        .hand(P0, &[WOLF_COVE_VILLAGER])
        .build();
    let s = resolve_top(&use_ability(&s, P0, &SLEDDING_OTTER_PENGUIN, "{3}", vec![]).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &SLEDDING_OTTER_PENGUIN)), (3, 4));
    let s = play(&s, P0, &WOLF_COVE_VILLAGER, vec![]);
    assert!(s.object(bf(&s, P0, &WOLF_COVE_VILLAGER)).unwrap().tapped);
}

/// `s` with P0 having `n` experience counters.
fn experienced(s: &GameState, n: u32) -> GameState {
    let mut s = s.clone();
    let counters = &mut s.player_mut(P0).counters;
    counters.insert(CounterKind::experience(), n);
    s
}

fn experience(s: &GameState) -> u32 {
    s.player(P0).counter(&CounterKind::experience())
}

/// Aang, Airbending Master: creatures of yours leaving together without dying
/// are one experience counter; dying ones none; an Ally for each in your
/// upkeep.
#[test]
fn aang_learns_as_creatures_leave_without_dying() {
    let sweep = |name: &str, effect| {
        CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![], effect)
    };
    let others = || Objects::Matching(ObjectFilter::creature().max_power(3));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[AANG_AIRBENDING_MASTER])
        .card_in_hand(P0, sweep("Bounce", Effect::ReturnToHand(others())))
        .card_in_hand(P0, sweep("Slay", Effect::Destroy(others())))
        .mana(P0, ManaType::White, 5)
        .build();
    let s = play(&s, P0, &AANG_AIRBENDING_MASTER, vec![]);
    let aang = bf(&s, P0, &AANG_AIRBENDING_MASTER);
    assert!(refuses_target(&s, aang), "another creature");
    let s = choose_targets(&s, P0, vec![obj(bf(&s, P0, &HILL_GIANT))]);
    let s = resolve_stack(&s);
    assert!(is_airbent(&s, &HILL_GIANT));
    assert_eq!(experience(&s), 1);
    let free = |s: &GameState, name| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_stack(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    assert_eq!(experience(&free(&s, "Slay")), 1);
    assert_eq!(experience(&free(&s, "Bounce")), 2);

    let s = at_upkeep_of(
        Scenario::new().battlefield(P0, &[AANG_AIRBENDING_MASTER]),
        P0,
    );
    let s = resolve_stack(&experienced(&s, 3));
    let allies = s.permanents().filter(|o| o.card.name == "Ally Token");
    assert_eq!(allies.count(), 3);
}

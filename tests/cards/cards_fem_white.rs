//! Behaviour tests for the white Fallen Empires (FEM) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn heroism_asks_for_each_red_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                HILL_GIANT,
                GOBLIN_PIKER,
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[HEROISM, SAVANNAH_LIONS])
        .build();
    let attackers = [HILL_GIANT, GOBLIN_PIKER, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&MOUNTAIN))
        .map(|o| o.id)
        .collect();
    let s = act(&attack(&s, P0, &attackers, P1), GameAction::pass(P0));
    let heroism = bf(&s, P1, &HEROISM);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bf(&s, P1, &SAVANNAH_LIONS))],
        ..Payment::default()
    };
    let i = ability_index(&s, heroism, "attacking red creature");
    let s = resolve_top(&activate(&s, P1, heroism, i, vec![], payment).unwrap());
    // Paid for the first (the Giant), not the second.
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let s = if s.pending.is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 3 - 2);
}

#[test]
fn farrels_mantle_strikes_another_creature_instead() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[CRAW_WURM])
        .attached(P0, &FARRELS_MANTLE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    for (accept, life) in [(true, 20), (false, 18)] {
        let s = option(&s, P0, usize::from(accept));
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, life);
        assert_eq!(s.object(wurm).is_none(), accept);
    }
}

#[test]
fn farrelite_priest_overworked_four_times_is_sacrificed() {
    for (times, alive) in [(3, true), (4, false)] {
        let mut s = Scenario::new()
            .battlefield(P0, &[FARRELITE_PRIEST])
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let priest = bf(&s, P0, &FARRELITE_PRIEST);
        for _ in 0..times {
            s = activate(
                &s,
                P0,
                priest,
                0,
                vec![],
                Payment {
                    pool: Some(vec![0]),
                    ..Payment::default()
                },
            )
            .unwrap();
        }
        assert_eq!(s.player(P0).mana_pool.get(ManaType::White), times);
        assert_eq!(through_end_step(&s).object(priest).is_some(), alive);
    }
}

/// Icatian Skirmishers: the creatures banded with it as the trigger
/// resolves gain first strike, not other attackers.
#[test]
fn icatian_skirmishers_give_their_band_first_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ICATIAN_SKIRMISHERS, BENALISH_HERO, CRAW_WURM, HILL_GIANT],
        )
        .build();
    let [skirmishers, hero, wurm, giant] = [
        &ICATIAN_SKIRMISHERS,
        &BENALISH_HERO,
        &CRAW_WURM,
        &HILL_GIANT,
    ]
    .map(|c| bf(&s, P0, c));
    let all = [skirmishers, hero, wurm, giant];
    let s = attack_banding(&s, P0, &all, &[&[skirmishers, hero, wurm]], P1);
    let s = resolve_top(&s);
    assert_eq!(
        [hero, wurm, giant].map(|c| s.has_keyword(c, Keyword::FirstStrike)),
        [true, true, false]
    );
}

/// Icatian Infantry: {1} for first strike, {1} for banding.
#[test]
fn icatian_infantry_buys_each() {
    let s = Scenario::new()
        .battlefield(P0, &[ICATIAN_INFANTRY])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id = bf(&s, P0, &ICATIAN_INFANTRY);
    let has =
        |s: &GameState| [Keyword::FirstStrike, Keyword::Banding].map(|k| s.has_keyword(id, k));
    let s = resolve_top(&use_ability(&s, P0, &ICATIAN_INFANTRY, "first strike", vec![]).unwrap());
    assert_eq!(has(&s), [true, false]);
    let s = resolve_top(&use_ability(&s, P0, &ICATIAN_INFANTRY, "banding", vec![]).unwrap());
    assert_eq!(has(&s), [true, true]);
}

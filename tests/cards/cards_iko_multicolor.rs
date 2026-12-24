//! Behaviour tests for the multicolored Ikoria: Lair of Behemoths (IKO) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn im_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn im_to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn im_counter(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(kind.into()))
}

fn im_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Alert Heedbonder: vigilance; gains life for each creature with vigilance at the end step.
#[test]
fn im_alert_heedbonder_gains_life_per_vigilance_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ALERT_HEEDBONDER, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = im_settle(&s);
    assert_eq!(
        s.player(P0).life,
        22,
        "Heedbonder and the Angel, not theirs"
    );
}

/// Back for More: reanimate, then the creature fights up to one creature you don't control.
#[test]
fn im_back_for_more_returns_a_creature_that_fights() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BACK_FOR_MORE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BACK_FOR_MORE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(im_refused(&s, vec![Target::Object(giant)]));
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = im_settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

#[test]
fn im_back_for_more_needs_no_fight_target() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[BACK_FOR_MORE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BACK_FOR_MORE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = im_settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Chevill: deathtouch; marks a creature with a bounty counter; rewards its death.
#[test]
fn im_chevill_puts_a_bounty_counter_at_upkeep() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[CHEVILL_BANE_OF_MONSTERS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(im_refused(&s, vec![Target::Object(mine)]));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = im_settle(&s);
    assert_eq!(im_counter(&s, giant, "bounty"), 1);
}

#[test]
fn im_chevill_does_not_mark_a_second_creature() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[CHEVILL_BANE_OF_MONSTERS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P1, &HILL_GIANT, CounterKind::Named("bounty".into()), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(im_counter(&s, bears, "bounty"), 0);
    assert!(s.stack.is_empty());
}

#[test]
fn im_chevill_pays_when_a_marked_permanent_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CHEVILL_BANE_OF_MONSTERS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::Named("bounty".into()), 1)
        .hand(P0, &[SHOCK, SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // An unmarked creature dies: nothing.
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let _ = giant;
}

#[test]
fn im_chevill_ignores_an_unmarked_death() {
    let s = Scenario::new()
        .battlefield(P0, &[CHEVILL_BANE_OF_MONSTERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Cunning Nightbonder: flash spells cost {1} less and can't be countered.
#[test]
fn im_cunning_nightbonder_discounts_flash_spells() {
    let with = Scenario::new()
        .battlefield(P0, &[CUNNING_NIGHTBONDER])
        .hand(P0, &[SPRINGJAW_TRAP, GRIZZLY_BEARS])
        .build();
    assert!(try_cast(&with, P0, &SPRINGJAW_TRAP, vec![], Payment::from_pool()).is_ok());
    assert!(
        try_cast(&with, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "only spells with flash"
    );
    let without = Scenario::new().hand(P0, &[SPRINGJAW_TRAP]).build();
    assert!(try_cast(&without, P0, &SPRINGJAW_TRAP, vec![], Payment::from_pool()).is_err());
}

#[test]
fn im_cunning_nightbonder_protects_flash_spells_from_counterspells() {
    for protected in [true, false] {
        let mut b = Scenario::new()
            .hand(P0, &[ADAPTIVE_SHIMMERER])
            .hand(P1, &[ESSENCE_SCATTER])
            .mana(P1, ManaType::Blue, 1)
            .mana(P1, ManaType::Colorless, 1);
        b = if protected {
            b.battlefield(P0, &[CUNNING_NIGHTBONDER])
                .mana(P0, ManaType::Colorless, 4)
        } else {
            b.mana(P0, ManaType::Colorless, 5)
        };
        let s = b.build();
        let s = cast(&s, P0, &ADAPTIVE_SHIMMERER, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P0));
        let s = im_settle(&cast(
            &s,
            P1,
            &ESSENCE_SCATTER,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        ));
        assert_eq!(
            s.find_on_battlefield(P0, &ADAPTIVE_SHIMMERER).is_some(),
            protected
        );
    }
}

/// Death's Oasis: a nontoken creature dying digs for a cheaper one; sacrificing it gains life.
#[test]
fn im_deaths_oasis_returns_a_cheaper_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHS_OASIS, GRIZZLY_BEARS])
        .graveyard(P0, &[LLANOWAR_ELVES, HILL_GIANT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // The Bears have mana value 2: the Elves (1) qualify, the Giant (4) and the Bears themselves do not.
    assert!(s.pending.is_some());
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let s = choose(&s, P0, vec![elves]);
    let s = im_settle(&s);
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "two cards milled");
}

#[test]
fn im_deaths_oasis_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHS_OASIS, SKYCAT_SOVEREIGN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sov = s.find_on_battlefield(P0, &SKYCAT_SOVEREIGN).unwrap();
    let i = ability_index(&s, sov, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, sov, i, vec![], Payment::from_pool()).unwrap());
    let token = s
        .permanents()
        .find(|o| o.card.name == "Cat Bird Token")
        .map(|o| o.id)
        .unwrap();
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3, "nothing milled");
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn im_deaths_oasis_sacrifices_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHS_OASIS, SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let o = s.find_on_battlefield(P0, &DEATHS_OASIS).unwrap();
    let i = ability_index(&s, o, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, o, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 25, "the Angel's mana value is 5");
    assert!(s.find_on_battlefield(P0, &DEATHS_OASIS).is_none());
}

/// Dire Tactics: exile a creature; lose life equal to its toughness unless you control a Human.
#[test]
fn im_dire_tactics_costs_life_without_a_human() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DIRE_TACTICS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_TACTICS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn im_dire_tactics_is_free_with_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[CHECKPOINT_OFFICER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DIRE_TACTICS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_TACTICS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn im_dire_tactics_on_your_own_human_loses_life_if_it_was_the_only_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CHECKPOINT_OFFICER])
        .hand(P0, &[DIRE_TACTICS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_TACTICS,
        vec![Target::Object(human)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "Checkpoint Officer's toughness is 2");
}

/// Eerie Ultimatum: any number of permanent cards with different names.
#[test]
fn im_eerie_ultimatum_returns_different_names_only() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .hand(P0, &[EERIE_ULTIMATUM])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.player(P0).graveyard.clone();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bear_ids: Vec<ObjectId> = bears
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EERIE_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [vec![bear_ids[0], bear_ids[1]], vec![shock]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: bad
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose(&s, P0, vec![bear_ids[0], giant]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Emergent Ultimatum: three monocolored cards, an opponent keeps one out of play.
#[test]
fn im_emergent_ultimatum_casts_the_other_cards_free() {
    let s = Scenario::new()
        .library(P0, &[SHOCK, LLANOWAR_ELVES, HILL_GIANT, PLAINS, PACIFISM])
        .hand(P0, &[EMERGENT_ULTIMATUM])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENT_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![plains]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land is colorless"
    );
    let s = choose(&s, P0, vec![shock, elves, giant]);
    let giant_exiled = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Hill Giant")
        .unwrap();
    let s = choose(&s, P1, vec![giant_exiled]);
    // The chosen card was shuffled into the library; the other two may be cast free.
    assert!(find_in_library(&s, P0, &HILL_GIANT).is_some());
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastAnyOf { free: true, .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let elves = exiled(&s, &LLANOWAR_ELVES);
    let s = cast_from(&s, P0, elves, vec![], free()).unwrap();
    // Stop casting: the Shock stays exiled, and so does the Ultimatum.
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none());
    let names: Vec<String> = s
        .exile
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert!(names.contains(&"Shock".to_string()));
    assert!(names.contains(&"Emergent Ultimatum".to_string()));
}

/// Frondland Felidar: creatures with vigilance can tap creatures.
#[test]
fn im_frondland_felidar_gives_vigilance_creatures_a_tap_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[FRONDLAND_FELIDAR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let f = s.find_on_battlefield(P0, &FRONDLAND_FELIDAR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(f, Keyword::Vigilance));
    assert_eq!(
        s.characteristics(bears)
            .unwrap()
            .abilities
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count(),
        0
    );
    let i = ability_index(&s, f, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
}

/// General Kudro of Drannith: anthem for other Humans; exiles on entering; sacrifices two Humans.
#[test]
fn im_general_kudro_pumps_other_humans_and_exiles_cards() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GENERAL_KUDRO_OF_DRANNITH, CHECKPOINT_OFFICER, GRIZZLY_BEARS],
        )
        .graveyard(P1, &[SHOCK])
        .hand(P0, &[CHECKPOINT_OFFICER])
        .mana(P0, ManaType::White, 3)
        .build();
    let k = s
        .find_on_battlefield(P0, &GENERAL_KUDRO_OF_DRANNITH)
        .unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        (s.power(k), s.power(human), s.power(bears)),
        (Some(3), Some(2), Some(2))
    );
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHECKPOINT_OFFICER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = im_settle(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
}

#[test]
fn im_general_kudro_exiles_when_it_enters_itself() {
    let s = Scenario::new()
        .graveyard(P1, &[SHOCK])
        .graveyard(P0, &[SHOCK])
        .hand(P0, &[GENERAL_KUDRO_OF_DRANNITH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let mine = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GENERAL_KUDRO_OF_DRANNITH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(im_refused(&s, vec![Target::Object(mine)]));
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = im_settle(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
}

#[test]
fn im_general_kudro_sacrifices_two_humans_to_destroy_a_big_creature() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GENERAL_KUDRO_OF_DRANNITH,
                CHECKPOINT_OFFICER,
                CHECKPOINT_OFFICER,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let k = s
        .find_on_battlefield(P0, &GENERAL_KUDRO_OF_DRANNITH)
        .unwrap();
    let humans: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Checkpoint Officer")
        .map(|o| o.id)
        .collect();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, k, "Sacrifice two Humans");
    let pay = |a: ObjectId, b: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(a), AdditionalCost::Sacrifice(b)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(giant)],
            pay(humans[0], humans[1])
        )
        .is_err(),
        "power 3 is too small"
    );
    assert!(
        activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(angel)],
            pay(humans[0], humans[0])
        )
        .is_err(),
        "two different Humans"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Object(angel)],
            pay(humans[0], humans[1]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).is_none());
}

/// General's Enforcer: legendary Humans are indestructible; exiles a card, and a creature card makes a Human Soldier.
#[test]
fn im_generals_enforcer_protects_legendary_humans() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GENERALS_ENFORCER,
                GENERAL_KUDRO_OF_DRANNITH,
                CHECKPOINT_OFFICER,
            ],
        )
        .build();
    let kudro = s
        .find_on_battlefield(P0, &GENERAL_KUDRO_OF_DRANNITH)
        .unwrap();
    let officer = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let enforcer = s.find_on_battlefield(P0, &GENERALS_ENFORCER).unwrap();
    assert!(s.has_keyword(kudro, Keyword::Indestructible));
    assert!(!s.has_keyword(officer, Keyword::Indestructible));
    assert!(
        !s.has_keyword(enforcer, Keyword::Indestructible),
        "not legendary"
    );
}

#[test]
fn im_generals_enforcer_exiles_and_makes_a_token_for_creature_cards() {
    for (card, token) in [(GRIZZLY_BEARS, true), (SHOCK, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[GENERALS_ENFORCER])
            .graveyard(P1, std::slice::from_ref(&card))
            .mana(P0, ManaType::Colorless, 2)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        let e = s.find_on_battlefield(P0, &GENERALS_ENFORCER).unwrap();
        let target = s.find_in_graveyard(P1, &card).unwrap();
        let i = ability_index(&s, e, "Exile target card");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                e,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(s.find_in_graveyard(P1, &card).is_none());
        let tokens = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Human Soldier Token")
            .count();
        assert_eq!(tokens, usize::from(token));
    }
}

/// Genesis Ultimatum: permanents among the top five enter; the rest go to your hand.
#[test]
fn im_genesis_ultimatum_splits_the_top_five() {
    let s = Scenario::new()
        .library(
            P0,
            &[HILL_GIANT, SHOCK, FOREST, GRIZZLY_BEARS, SHOCK, PLAINS],
        )
        .hand(P0, &[GENESIS_ULTIMATUM])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GENESIS_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only permanent cards"
    );
    let s = choose(&s, P0, vec![giant, forest]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 3, "the Bears and two Shocks");
    assert_eq!(s.player(P0).library.len(), 1, "the sixth card stays");
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Genesis Ultimatum")
    );
}

/// Inspired Ultimatum: life, damage and cards.
#[test]
fn im_inspired_ultimatum_gains_deals_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRED_ULTIMATUM])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSPIRED_ULTIMATUM,
        vec![Target::Player(P0), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 25);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).hand.len(), 5);
}

/// Jubilant Skybonder: spells that target your fliers cost {2} more.
#[test]
fn im_jubilant_skybonder_taxes_spells_aimed_at_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[JUBILANT_SKYBONDER, SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "{{2}} more"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let mut rich = s.clone();
    rich.player_mut(P1).mana_pool.add(ManaType::Colorless, 2);
    assert!(
        try_cast(
            &rich,
            P1,
            &SHOCK,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Kinnan, Bonder Prodigy: doubles nonland mana; looks for a non-Human creature.
#[test]
fn im_kinnan_doubles_mana_from_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[KINNAN_BONDER_PRODIGY, LLANOWAR_ELVES, FOREST])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let after_land = im_settle(&activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap());
    assert_eq!(after_land.player(P0).mana_pool.get(ManaType::Green), 1);
    let after_elves = im_settle(&activate(&s, P0, elves, 0, vec![], Payment::default()).unwrap());
    assert_eq!(after_elves.player(P0).mana_pool.get(ManaType::Green), 2);
}

#[test]
fn im_kinnan_puts_a_non_human_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[KINNAN_BONDER_PRODIGY])
        .library(
            P0,
            &[
                CHECKPOINT_OFFICER,
                GRIZZLY_BEARS,
                SHOCK,
                FOREST,
                PLAINS,
                HILL_GIANT,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let k = s.find_on_battlefield(P0, &KINNAN_BONDER_PRODIGY).unwrap();
    let human = find_in_library(&s, P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, k, "Look at the top five");
    let s = resolve_top(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![human]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Human isn't allowed"
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Narset of the Ancient Way.
#[test]
fn im_narset_plus_one_gains_life_and_adds_restricted_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_OF_THE_ANCIENT_WAY])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let n = s
        .find_on_battlefield(P0, &NARSET_OF_THE_ANCIENT_WAY)
        .unwrap();
    let i = ability_index(&s, n, "You gain 2 life");
    let s = activate(&s, P0, n, i, vec![], Payment::default()).unwrap();
    let s = im_settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = im_settle(&s);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not for creature spells"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn im_narset_minus_two_discards_for_damage() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[NARSET_OF_THE_ANCIENT_WAY])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[HILL_GIANT])
            .library(P0, &[FOREST])
            .build()
    };
    let s = setup();
    let n = s
        .find_on_battlefield(P0, &NARSET_OF_THE_ANCIENT_WAY)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, n, "Draw a card, then you may discard");
    let s = activate(&s, P0, n, i, vec![], Payment::default()).unwrap();
    let s = im_settle(&s);
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = choose(&s, P0, vec![giant]);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = im_settle(&s);
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage"
    );

    // A land discarded this way does nothing.
    let s = setup();
    let i = ability_index(&s, n, "Draw a card, then you may discard");
    let s = activate(&s, P0, n, i, vec![], Payment::default()).unwrap();
    let s = im_settle(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = choose(&s, P0, vec![forest]);
    let s = im_settle(&s);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn im_narset_ultimate_pings_whenever_you_cast_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_OF_THE_ANCIENT_WAY])
        .counters(P0, &NARSET_OF_THE_ANCIENT_WAY, CounterKind::Loyalty, 2)
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let n = s
        .find_on_battlefield(P0, &NARSET_OF_THE_ANCIENT_WAY)
        .unwrap();
    let i = ability_index(&s, n, "emblem");
    let s = im_settle(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20, "creature spells don't trigger it");
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = im_settle(&s);
    assert_eq!(s.player(P1).life, 16, "Shock and the emblem");
}

/// Offspring's Revenge: a 1/1 copy of a red, white or black creature card, with haste.
#[test]
fn im_offsprings_revenge_copies_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[OFFSPRINGS_REVENGE])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat
            && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(im_refused(&s, vec![Target::Object(bears)]), "green");
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = im_settle(&s);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Serra Angel")
        .map(|o| o.id)
        .unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(s.has_keyword(token, Keyword::Flying));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_none());
}

/// Primal Empathy: draw with the greatest power, otherwise a +1/+1 counter.
#[test]
fn im_primal_empathy_draws_with_the_greatest_power() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[PRIMAL_EMPATHY, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = im_settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn im_primal_empathy_otherwise_adds_a_counter() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[PRIMAL_EMPATHY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = im_settle(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let s = im_settle(&s);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn im_primal_empathy_ties_count_as_greatest() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[PRIMAL_EMPATHY, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = im_settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Proud Wildbonder: creatures with trample may assign their damage as though unblocked.
#[test]
fn im_proud_wildbonder_lets_trample_creatures_ignore_blockers() {
    for (attacker, expect) in [(EXCAVATION_MOLE, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PROUD_WILDBONDER, attacker.clone()])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let a = s.find_on_battlefield(P0, &attacker).unwrap();
        let g = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = im_to_blockers(&attack(&s, P0, &[a], P1));
        let s = block(&s, P1, g, a);
        let s = advance_until(&s, |s| {
            s.pending.is_some() || s.turn.step == Step::EndOfCombat
        });
        let asked = matches!(
            s.pending,
            Some(Decision::AssignCombatDamage {
                as_though_unblocked: Some(_),
                ..
            })
        );
        assert_eq!(asked, expect);
    }
}

/// Quartzwood Crasher: a token as big as the damage dealt by tramplers.
#[test]
fn im_quartzwood_crasher_makes_a_token_from_the_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUARTZWOOD_CRASHER, EXCAVATION_MOLE, GRIZZLY_BEARS])
        .build();
    let crasher = s.find_on_battlefield(P0, &QUARTZWOOD_CRASHER).unwrap();
    let mole = s.find_on_battlefield(P0, &EXCAVATION_MOLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[crasher, mole, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = im_settle(&s);
    assert_eq!(s.player(P1).life, 20 - 6 - 3 - 2);
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Dinosaur Beast Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 1, "one token for the whole group");
    assert_eq!(
        s.power(tokens[0]),
        Some(9),
        "the tramplers' 6 + 3, not the Bears' 2"
    );
    assert!(s.has_keyword(tokens[0], Keyword::Trample));
}

#[test]
fn im_quartzwood_crasher_ignores_creatures_without_trample() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[QUARTZWOOD_CRASHER, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = im_settle(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Dinosaur Beast Token")
            .count(),
        0
    );
}

/// Ruinous Ultimatum: destroys only your opponents' nonland permanents.
#[test]
fn im_ruinous_ultimatum_destroys_opposing_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, PACIFISM])
        .hand(P0, &[RUINOUS_ULTIMATUM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUINOUS_ULTIMATUM,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Savai Thundermane: pay {2} when you cycle to deal 2 damage and gain 2 life.
#[test]
fn im_savai_thundermane_pays_to_deal_damage() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[SAVAI_THUNDERMANE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LAVA_SERPENT])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &LAVA_SERPENT).unwrap();
    let i = ability_index(&s, id, "ycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = im_settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 22);

    let s = setup();
    let id = s.find_in_hand(P0, &LAVA_SERPENT).unwrap();
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = im_settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Skull Prophet: {B} or {G}; mills two.
#[test]
fn im_skull_prophet_makes_mana_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[SKULL_PROPHET])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let p = s.find_on_battlefield(P0, &SKULL_PROPHET).unwrap();
    let i = ability_index(&s, p, "Mill two");
    let milled = resolve_top(&activate(&s, P0, p, i, vec![], Payment::default()).unwrap());
    assert_eq!(milled.player(P0).graveyard.len(), 2);
    let black = activate_for_mana(&s, P0, p, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(black.player(P0).mana_pool.get(ManaType::Black), 1);
    let green = activate_for_mana(&s, P0, p, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(activate_for_mana(&s, P0, p, 0, Payment::default(), ManaType::Red).is_err());
}

/// Skycat Sovereign: bigger with other fliers; makes Cat Birds.
#[test]
fn im_skycat_sovereign_grows_with_other_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCAT_SOVEREIGN, SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sov = s.find_on_battlefield(P0, &SKYCAT_SOVEREIGN).unwrap();
    assert_eq!((s.power(sov), s.toughness(sov)), (Some(2), Some(2)));
    let i = ability_index(&s, sov, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, sov, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(sov), s.toughness(sov)), (Some(3), Some(3)));
}

/// Slitherwisp: flash; draws and drains for other flash spells you cast.
#[test]
fn im_slitherwisp_rewards_flash_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SLITHERWISP])
        .hand(P0, &[SPRINGJAW_TRAP, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let w = s.find_on_battlefield(P0, &SLITHERWISP).unwrap();
    assert!(s.has_keyword(w, Keyword::Flash));
    let s = im_settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20, "no flash");
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = im_settle(&cast(&s, P0, &SPRINGJAW_TRAP, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Song of Creation: draw two per spell, an extra land drop, discard your hand at the end step.
#[test]
fn im_song_of_creation_draws_two_per_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SONG_OF_CREATION])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn im_song_of_creation_gives_an_extra_land_and_discards_at_the_end() {
    let s = Scenario::new()
        .battlefield(P0, &[SONG_OF_CREATION])
        .hand(P0, &[FOREST, FOREST, FOREST, SHOCK])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, s.find_in_hand(P0, &FOREST).unwrap()).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one additional land"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = im_settle(&s);
    assert!(s.player(P0).hand.is_empty());
}

/// Sonorous Howlbonder: creatures with menace need three blockers.
#[test]
fn im_sonorous_howlbonder_needs_three_blockers_for_menace_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SONOROUS_HOWLBONDER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let h = s.find_on_battlefield(P0, &SONOROUS_HOWLBONDER).unwrap();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .map(|o| o.id)
        .unwrap();
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = im_to_blockers(&attack(&s, P0, &[h, mine], P1));
    let declare = |blocks: &[(ObjectId, ObjectId)]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blocks
                    .iter()
                    .map(|(blocker, attacker)| BlockDeclaration {
                        blocker: *blocker,
                        attacker: *attacker,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        declare(&[(theirs[0], h), (theirs[1], h)]).is_err(),
        "two aren't enough"
    );
    assert!(declare(&[(theirs[0], h), (theirs[1], h), (theirs[2], h)]).is_ok());
    assert!(
        declare(&[(theirs[0], mine)]).is_ok(),
        "no menace, one blocker"
    );
}

/// Sprite Dragon: grows on noncreature spells.
#[test]
fn im_sprite_dragon_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SPRITE_DRAGON])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let d = s.find_on_battlefield(P0, &SPRITE_DRAGON).unwrap();
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Haste));
    let s = im_settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(d), Some(1));
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(d), Some(2));
}

/// Titans' Nest: surveils at upkeep; exiles graveyard cards for restricted {C}.
#[test]
fn im_titans_nest_surveils_at_upkeep() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Untap)
        .battlefield(P0, &[TITANS_NEST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        )
    });
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn im_titans_nest_mana_is_for_colored_spells_without_x() {
    let s = Scenario::new()
        .battlefield(P0, &[TITANS_NEST])
        .graveyard(P0, &[SHOCK, SHOCK])
        .hand(P0, &[GRIZZLY_BEARS, SPRINGJAW_TRAP])
        .build();
    let nest = s.find_on_battlefield(P0, &TITANS_NEST).unwrap();
    let card = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    };
    let s = im_settle(&activate(&s, P0, nest, 1, vec![], pay).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert!(
        try_cast(&s, P0, &SPRINGJAW_TRAP, vec![], Payment::from_pool()).is_err(),
        "an artifact is colorless"
    );
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 1);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Whirlwind of Thought: draw on noncreature spells.
#[test]
fn im_whirlwind_of_thought_draws_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIRLWIND_OF_THOUGHT])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = im_settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = im_settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card for the Shock");
}

/// Winota: non-Human attackers put a Human from the top six into play attacking.
#[test]
fn im_winota_puts_a_human_onto_the_battlefield_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINOTA_JOINER_OF_FORCES, GRIZZLY_BEARS])
        .library(
            P0,
            &[
                SHOCK,
                FOREST,
                CHECKPOINT_OFFICER,
                HILL_GIANT,
                PLAINS,
                FOREST,
                FOREST,
            ],
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let officer = find_in_library(&s, P0, &CHECKPOINT_OFFICER).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = im_settle(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a Human"
    );
    let s = choose(&s, P0, vec![officer]);
    let s = im_settle(&s);
    let o = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    assert!(s.object(o).unwrap().tapped);
    assert!(s.has_keyword(o, Keyword::Indestructible));
    assert!(s.object(o).unwrap().attacking.is_some());
    assert_eq!(s.player(P0).library.len(), 6);
}

#[test]
fn im_winota_ignores_human_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINOTA_JOINER_OF_FORCES])
        .library(P0, &[CHECKPOINT_OFFICER, FOREST])
        .build();
    let w = s.find_on_battlefield(P0, &WINOTA_JOINER_OF_FORCES).unwrap();
    let s = attack(&s, P0, &[w], P1);
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

/// Fiend Artisan: grows with creature cards in your graveyard; tutors a cheaper creature.
#[test]
fn im_fiend_artisan_counts_graveyard_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FIEND_ARTISAN])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let a = s.find_on_battlefield(P0, &FIEND_ARTISAN).unwrap();
    assert_eq!((s.power(a), s.toughness(a)), (Some(3), Some(3)));
}

#[test]
fn im_fiend_artisan_sacrifices_for_a_creature_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .battlefield(P0, &[FIEND_ARTISAN, GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, LLANOWAR_ELVES, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let a = s.find_on_battlefield(P0, &FIEND_ARTISAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let i = ability_index(&s, a, "Search your library");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate_x(&s, P0, a, i, vec![], pay, 2).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4 is above X"
    );
    let s = choose(&s, P0, vec![elves]);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Zenith Flare: X is "the number of cards with a cycling ability in your
/// graveyard".
#[test]
fn zenith_flare_counts_cards_with_cycling() {
    let s = Scenario::new()
        .hand(P0, &[ZENITH_FLARE])
        .graveyard(P0, &[MARAUDING_MAKO, MARAUDING_MAKO, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let life = (s.player(P0).life, s.player(P1).life);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZENITH_FLARE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, life.1 - 2);
    assert_eq!(s.player(P0).life, life.0 + 2);
}

/// Labyrinth Raptor: "Whenever a creature you control with menace becomes
/// blocked, defending player sacrifices a creature of their choice that's
/// blocking it."
#[test]
fn labyrinth_raptor_makes_a_blocker_be_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[LABYRINTH_RAPTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .step(Step::DeclareAttackers)
        .build();
    let raptor = s.find_on_battlefield(P0, &LABYRINTH_RAPTOR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[raptor], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: raptor,
                },
                BlockDeclaration {
                    blocker: cub,
                    attacker: raptor,
                },
            ],
        )
        .build(),
    );
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    if let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
        assert_eq!(player, P1);
        s = choose(&s, P1, vec![cub]);
    }
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "sacrificed");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_some(),
        "not blocking"
    );
}

/// Zilortha: "Lethal damage dealt to creatures you control is determined by
/// their power rather than their toughness."
#[test]
fn zilortha_judges_lethal_damage_by_power() {
    let wall = CardDefinition::creature(
        OracleId::new("test-wall"),
        "Test Wall",
        "{0}",
        &["Wall"],
        1,
        5,
    );
    let s = Scenario::new()
        .battlefield(P0, &[ZILORTHA_STRENGTH_INCARNATE])
        .permanent(P0, wall)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let wall = s.find_on_battlefield_named(P0, "Test Wall").unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield_named(P0, "Test Wall").is_none(),
        "2 damage to a 1-power creature"
    );
    // Zilortha itself (7/3) survives 3 damage.
    let s = Scenario::new()
        .battlefield(P0, &[ZILORTHA_STRENGTH_INCARNATE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let z = s
        .find_on_battlefield(P0, &ZILORTHA_STRENGTH_INCARNATE)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(z)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &ZILORTHA_STRENGTH_INCARNATE)
            .is_some()
    );
}

/// Rielle: "Whenever you discard one or more cards for the first time each
/// turn, draw that many cards."
#[test]
fn rielle_draws_for_the_first_discard_group_each_turn() {
    let discard_two = CardDefinition::sorcery(OracleId::new("test-purge"), "Test Purge", "{0}")
        .spell(
            vec![],
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(2)),
            },
        );
    let discard_one =
        CardDefinition::sorcery(OracleId::new("test-purge-one"), "Test Purge One", "{0}").spell(
            vec![],
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(1)),
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[RIELLE_THE_EVERWISE])
        .card_in_hand(P0, discard_two)
        .card_in_hand(P0, discard_one)
        .hand(P0, &[FOREST, FOREST, ISLAND])
        .library(P0, &[ISLAND; 6])
        .build();
    let card = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    if s.pending.is_some() {
        let forests: Vec<ObjectId> = s
            .player(P0)
            .hand
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == "Forest")
            .collect();
        s = choose(&s, P0, forests);
    }
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2, "drew two");
    // The second discard this turn draws nothing.
    let card = s.find_in_hand_named(P0, "Test Purge One").unwrap();
    let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    if s.pending.is_some() {
        let one = s.player(P0).hand[0];
        s = choose(&s, P0, vec![one]);
    }
    assert!(s.stack.is_empty(), "no trigger");
}

/// Jegantha: "{T}: Add {W}{U}{B}{R}{G}. This mana can't be spent to pay
/// generic mana costs."
#[test]
fn jegantha_mana_cant_pay_generic_costs() {
    let s = Scenario::new()
        .battlefield(P0, &[JEGANTHA_THE_WELLSPRING])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let j = s.find_on_battlefield(P0, &JEGANTHA_THE_WELLSPRING).unwrap();
    let index = s
        .abilities_of(j)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, j, index, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 5);
    // {1}{G}: the {1} can't be paid with it.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Zirda: "Abilities you activate that aren't mana abilities cost {2} less
/// to activate. This effect can't reduce the mana in that cost to less
/// than one mana."
#[test]
fn zirda_makes_activated_abilities_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[ZIRDA_THE_DAWNWAKER])
        .hand(P0, &[MARAUDING_MAKO])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let serpent = s.find_in_hand(P0, &MARAUDING_MAKO).unwrap();
    let index = ability_index(&s, serpent, "Cycling");
    let s = activate(&s, P0, serpent, index, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.player(P0).mana_pool.is_empty(),
        "cycling {{2}} cost {{1}}"
    );
}

/// The companions put into hand for {3} (rule 116.2g).
#[test]
fn lurrus_as_a_companion_comes_to_hand_for_three() {
    let s = Scenario::new()
        .companion(
            P0,
            mtg_engine::cards::card(&LURRUS_OF_THE_DREAM_DEN).unwrap(),
        )
        .mana(P0, ManaType::White, 3)
        .build();
    let s = apply(
        &s,
        GameAction::companion(P0, Payment::from_pool()),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_in_hand(P0, &LURRUS_OF_THE_DREAM_DEN).is_some());
}

/// Lurrus: "Once during each of your turns, you may cast a permanent spell
/// with mana value 2 or less from your graveyard."
#[test]
fn lurrus_recasts_a_cheap_permanent_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LURRUS_OF_THE_DREAM_DEN])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        cast_from(&s, P0, angel, vec![], Payment::from_pool()).is_err(),
        "mana value 5"
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err(),
        "once each turn"
    );
}

/// Kaheera: "Each other creature you control that's a Cat, Elemental,
/// Nightmare, Dinosaur, or Beast gets +1/+1 and has vigilance."
#[test]
fn kaheera_pumps_the_listed_types() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KAHEERA_THE_ORPHANGUARD,
                BEAR_CUB,
                GRIZZLY_BEARS,
                LABYRINTH_RAPTOR,
            ],
        )
        .build();
    let raptor = s.find_on_battlefield(P0, &LABYRINTH_RAPTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(raptor), Some(3), "a Dinosaur");
    assert!(s.has_keyword(raptor, Keyword::Vigilance));
    assert_eq!(s.power(bears), Some(2), "a Bear");
}

/// Obosh: "If a source you control with an odd mana value would deal
/// damage to a permanent or player, it deals double that damage."
#[test]
fn obosh_doubles_damage_from_odd_mana_value_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[OBOSH_THE_PREYPIERCER])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let life = s.player(P1).life;
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, life - 6, "Bolt is mana value 1");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, life - 10, "Shock is mana value 1 too");
}

/// Keruga: "When Keruga enters, draw a card for each other permanent you
/// control with mana value 3 or greater."
#[test]
fn keruga_draws_for_big_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[KERUGA_THE_MACROSAGE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &KERUGA_THE_MACROSAGE,
        vec![],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).hand.len(), 1, "only the Angel");
}

/// Zirda, the Dawnwaker: "Companion — Each permanent card in your starting
/// deck has an activated ability" (rules 103.2b, 702.139a): mana abilities
/// count (basic lands' and Llanowar Elves'); a vanilla creature doesn't.
#[test]
fn zirda_as_a_companion_needs_activated_abilities_on_every_permanent() {
    let deck = |cards: &[OracleId]| -> Vec<CardDefinition> {
        cards
            .iter()
            .map(|c| mtg_engine::cards::card(c).unwrap())
            .collect()
    };
    let zirda = mtg_engine::cards::card(&ZIRDA_THE_DAWNWAKER).unwrap();
    let config = |p0: Vec<CardDefinition>| {
        GameConfig {
            shuffle: false,
            mulligans: false,
            starting_player: Some(P0),
            ..GameConfig::two_player(p0, deck(&[FOREST; 10]))
        }
        .with_sideboard(P0, vec![zirda.clone()])
        .with_companion(P0, 0)
    };
    let ok = GameState::new(config(deck(&[FOREST, LLANOWAR_ELVES, LIGHTNING_BOLT]))).unwrap();
    assert_eq!(ok.player(P0).companion, Some(ZIRDA_THE_DAWNWAKER));
    assert_eq!(
        GameState::new(config(deck(&[FOREST, GRIZZLY_BEARS]))).unwrap_err(),
        SetupError::CompanionConditionNotMet(0)
    );
}

#[test]
fn channeled_force_discards_x_draws_x_and_deals_x() {
    let s = Scenario::new()
        .hand(P0, &[CHANNELED_FORCE, ISLAND, FOREST])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &CHANNELED_FORCE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let discards =
        [ISLAND, FOREST].map(|c| AdditionalCost::Discard(s.find_in_hand(P0, &c).unwrap()));
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1), Target::Object(bears)])
                .payment(Payment {
                    additional: discards.to_vec(),
                    ..Payment::from_pool()
                })
                .x(2)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P1).hand.len(), 2, "P1 drew two");
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );
}

/// Dire Tactics: "If you don't control a Human" is satisfied by a
/// noncreature Human permanent (a changeling artifact): no life lost.
#[test]
fn dire_tactics_does_not_cost_life_with_a_noncreature_human() {
    let s = Scenario::new()
        .hand(P0, &[DIRE_TACTICS])
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_TACTICS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
}

/// Slitherwisp sees Mutual Destruction, which has flash on the stack as
/// long as you control a permanent with flash (rules 113.6e, 601.3d).
#[test]
fn im_slitherwisp_sees_a_spell_with_flash_as_long_as() {
    let s = Scenario::new()
        .battlefield(P0, &[SLITHERWISP, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MUTUAL_DESTRUCTION])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(mine)],
        ..Payment::from_pool()
    };
    let s = cast(
        &s,
        P0,
        &MUTUAL_DESTRUCTION,
        vec![Target::Object(theirs)],
        pay,
    );
    assert_eq!(s.stack.len(), 2, "the spell and Slitherwisp's trigger");
    let s = im_settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Boneyard Lurker returns a permanent card, not an instant.
#[test]
fn im_boneyard_lurker_returns_a_permanent_card() {
    let sc = Scenario::new().graveyard(P0, &[SHOCK, FOREST]);
    let (s, _) = mutate_onto_bear(sc, &BONEYARD_LURKER, &GRIZZLY_BEARS, true);
    let in_graveyard = |c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    assert!(im_refused(&s, in_graveyard(&SHOCK)));
    let s = im_settle(&choose_targets(&s, P0, in_graveyard(&FOREST)));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Brokkos may be cast from the graveyard for its mutate cost and no other
/// way, and merges from there.
#[test]
fn im_brokkos_mutates_from_the_graveyard() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[BROKKOS_APEX_OF_FOREVER])
            .battlefield(P0, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let brokkos = s.find_in_graveyard(P0, &BROKKOS_APEX_OF_FOREVER).unwrap();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(cast_from(&s, P0, brokkos, vec![], Payment::from_pool()).is_err());
    let payment = Payment {
        alternative: Some(AlternativeCost::Mutate),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, brokkos, vec![Target::Object(bear)], payment).unwrap();
    let s = im_settle(&option(&resolve_top(&s), P0, 0));
    assert_eq!(pt(&s, bear), (6, 6));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.find_in_graveyard(P0, &BROKKOS_APEX_OF_FOREVER).is_none());
}

/// Illuna exiles down to a nonland permanent card, which goes onto the
/// battlefield or into hand, as its controller chooses.
#[test]
fn im_illuna_puts_the_card_where_you_choose() {
    let sc = Scenario::new().library(P0, &[SHOCK, FOREST, SERRA_ANGEL, SHOCK]);
    let (s, id) = mutate_onto_bear(sc, &ILLUNA_APEX_OF_WISHES, &GRIZZLY_BEARS, true);
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Trample));
    let asked = im_settle(&s);
    assert_eq!(asked.exile.len(), 3);
    let s = im_settle(&option(&asked, P0, 0));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.exile.len(), 2);
    let s = im_settle(&option(&asked, P0, 1));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    // Nothing found: nothing to choose.
    let sc = Scenario::new().library(P0, &[SHOCK, FOREST]);
    let (s, _) = mutate_onto_bear(sc, &ILLUNA_APEX_OF_WISHES, &GRIZZLY_BEARS, true);
    let s = im_settle(&s);
    assert!(s.pending.is_none() && s.exile.len() == 2);
}

/// Lore Drakkis returns an instant or sorcery card.
#[test]
fn im_lore_drakkis_returns_an_instant() {
    let sc = Scenario::new().graveyard(P0, &[SHOCK, FOREST]);
    let (s, _) = mutate_onto_bear(sc, &LORE_DRAKKIS, &GRIZZLY_BEARS, true);
    let in_graveyard = |c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    assert!(im_refused(&s, in_graveyard(&FOREST)));
    let s = im_settle(&choose_targets(&s, P0, in_graveyard(&SHOCK)));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// Necropanther returns a creature card with mana value 3 or less.
#[test]
fn im_necropanther_returns_a_small_creature() {
    let sc = Scenario::new().graveyard(P0, &[SERRA_ANGEL, LLANOWAR_ELVES]);
    let (s, _) = mutate_onto_bear(sc, &NECROPANTHER, &GRIZZLY_BEARS, true);
    let in_graveyard = |c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    assert!(im_refused(&s, in_graveyard(&SERRA_ANGEL)));
    let s = im_settle(&choose_targets(&s, P0, in_graveyard(&LLANOWAR_ELVES)));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

/// Nethroi returns any number of creature cards with total power 10 or less.
#[test]
fn im_nethroi_returns_total_power_ten() {
    let sc = Scenario::new().graveyard(
        P0,
        &[SERRA_ANGEL, HONEY_MAMMOTH, LLANOWAR_ELVES, MYSTERIOUS_EGG],
    );
    let (s, id) = mutate_onto_bear(sc, &NETHROI_APEX_OF_DEATH, &GRIZZLY_BEARS, true);
    assert!(s.has_keyword(id, Keyword::Deathtouch) && s.has_keyword(id, Keyword::Lifelink));
    let cards = |cs: &[&OracleId]| -> Vec<Target> {
        cs.iter()
            .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
            .collect()
    };
    // 4 + 6 + 1.
    let eleven = cards(&[&SERRA_ANGEL, &HONEY_MAMMOTH, &LLANOWAR_ELVES]);
    assert!(im_refused(&s, eleven));
    // 4 + 6 + 0.
    let ten = cards(&[&SERRA_ANGEL, &HONEY_MAMMOTH, &MYSTERIOUS_EGG]);
    let s = im_settle(&choose_targets(&s, P0, ten));
    for card in [&SERRA_ANGEL, &HONEY_MAMMOTH, &MYSTERIOUS_EGG] {
        assert!(s.find_on_battlefield(P0, card).is_some());
    }
}

/// Parcelbeast: a land on top may enter; whatever doesn't goes to hand.
#[test]
fn im_parcelbeast_puts_a_land_down_or_takes_the_card() {
    let look = |top: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[PARCELBEAST])
            .library(P0, &[top.clone(), SHOCK])
            .mana(P0, ManaType::Green, 1)
            .build();
        let beast = bf(&s, P0, &PARCELBEAST);
        let i = ability_index(&s, beast, "Look at the top card");
        im_settle(&activate(&s, P0, beast, i, vec![], Payment::from_pool()).unwrap())
    };
    let asked = look(&FOREST);
    let forest = find_in_library(&asked, P0, &FOREST).unwrap();
    let s = im_settle(&choose(&asked, P0, vec![forest]));
    let land = bf(&s, P0, &FOREST);
    assert!(!s.object(land).unwrap().tapped);
    assert!(s.player(P0).hand.is_empty());
    let s = im_settle(&choose(&asked, P0, vec![]));
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![forest]),
        None => s,
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = look(&SERRA_ANGEL);
    let s = match s.pending {
        Some(_) => choose(&s, P0, vec![find_in_library(&s, P0, &SERRA_ANGEL).unwrap()]),
        None => s,
    };
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Regal Leosaur: the others get +2/+1.
#[test]
fn im_regal_leosaur_pumps_the_others() {
    let sc = Scenario::new().battlefield(P0, &[LLANOWAR_ELVES]);
    let (s, id) = mutate_onto_bear(sc, &REGAL_LEOSAUR, &GRIZZLY_BEARS, true);
    let s = im_settle(&s);
    assert_eq!(pt(&s, bf(&s, P0, &LLANOWAR_ELVES)), (3, 2));
    assert_eq!(pt(&s, id), (2, 2));
}

/// Snapdax deals 4 damage and gains 4 life; with no legal target, neither.
#[test]
fn im_snapdax_drains_a_creature() {
    let sc = Scenario::new().battlefield(P1, &[SERRA_ANGEL]);
    let (s, id) = mutate_onto_bear(sc, &SNAPDAX_APEX_OF_THE_HUNT, &GRIZZLY_BEARS, true);
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = im_settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 24);
    let (s, _) = mutate_onto_bear(
        Scenario::new(),
        &SNAPDAX_APEX_OF_THE_HUNT,
        &GRIZZLY_BEARS,
        true,
    );
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Trumpeting Gnarr makes a 3/3 Beast, a creature to mutate onto in turn.
#[test]
fn im_trumpeting_gnarr_makes_a_beast() {
    let sc = Scenario::new().hand(P0, &[TRUMPETING_GNARR]);
    let (s, _) = mutate_onto_bear(sc, &TRUMPETING_GNARR, &GRIZZLY_BEARS, true);
    let s = im_settle(&s);
    let beasts = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| o.id)
            .collect()
    };
    let beast = beasts(&s)[0];
    assert_eq!(pt(&s, beast), (3, 3));
    let s = im_settle(&mutate(&s, P0, &TRUMPETING_GNARR, beast, true));
    let gnarr = s.characteristics(beast).unwrap();
    assert_eq!(gnarr.name, "Trumpeting Gnarr");
    assert_eq!(s.permanents().count(), 3, "two Gnarrs and a new Beast");
}

/// Vadrok casts a noncreature card with mana value 3 or less from the
/// graveyard for nothing, as its ability resolves.
#[test]
fn im_vadrok_casts_a_noncreature_card_free() {
    let sc = Scenario::new().graveyard(P0, &[SHOCK, LLANOWAR_ELVES]);
    let (s, id) = mutate_onto_bear(sc, &VADROK_APEX_OF_THUNDER, &GRIZZLY_BEARS, true);
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::FirstStrike));
    let in_graveyard = |c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    assert!(im_refused(&s, in_graveyard(&LLANOWAR_ELVES)));
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = im_settle(&choose_targets(&s, P0, in_graveyard(&SHOCK)));
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    let s = im_settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

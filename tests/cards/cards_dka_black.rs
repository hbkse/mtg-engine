//! Behaviour tests for the black Dark Ascension (DKA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Murder (from the store) on `target`, paid from the pool, with its dies
/// triggers settled up to a decision.
fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// A test instant: target creature gains indestructible until end of turn.
fn ward() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-ward"), "Test Ward", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
    )
}

/// Chosen of Markov: {T}, tap an untapped Vampire you control: transform
/// into a 4/4 Vampire. A Vampire that just arrived can be tapped for it.
#[test]
fn chosen_of_markov_transforms_by_tapping_a_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[CHOSEN_OF_MARKOV_MARKOVS_SERVANT, FALKENRATH_TORTURER])
        .build();
    let c = s
        .find_on_battlefield(P0, &CHOSEN_OF_MARKOV_MARKOVS_SERVANT)
        .unwrap();
    let v = s.find_on_battlefield(P0, &FALKENRATH_TORTURER).unwrap();
    let i = ability_index(&s, c, "Transform this creature");
    let s = settle(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![v])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, c), "Markov's Servant");
    assert_eq!(stats(&s, c), (Some(4), Some(4)));
    assert!(s.object(v).unwrap().tapped);
    // Without a Vampire to tap it can't be activated.
    let s = Scenario::new()
        .battlefield(P0, &[CHOSEN_OF_MARKOV_MARKOVS_SERVANT, GRIZZLY_BEARS])
        .build();
    let c = s
        .find_on_battlefield(P0, &CHOSEN_OF_MARKOV_MARKOVS_SERVANT)
        .unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, c, "Transform this creature");
    assert!(
        activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![b])],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

/// Curse of Thirst: at the enchanted player's upkeep, damage equal to the
/// number of Curses attached to them, counted on resolution.
#[test]
fn curse_of_thirst_counts_curses() {
    let s = Scenario::new()
        .hand(P0, &[CURSE_OF_THIRST, CURSE_OF_THIRST])
        .mana(P0, ManaType::Black, 10)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_THIRST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_THIRST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(
        s.player(P1).life,
        16,
        "two Curses, two triggers, 2 damage each"
    );
    assert_eq!(s.player(P0).life, 20);
}

/// Deadly Allure: deathtouch and must be blocked if able this turn;
/// flashback {G}.
#[test]
fn deadly_allure_forces_a_block_and_has_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[THRABEN_PUREBLOODS])
        .hand(P0, &[DEADLY_ALLURE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let griffin = s.find_on_battlefield(P1, &THRABEN_PUREBLOODS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DEADLY_ALLURE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    let card = s.find_in_graveyard(P0, &DEADLY_ALLURE).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![Target::Object(bears)], flashback()).is_ok(),
        "flashback {{G}}"
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&s, P1, &[]).is_err(),
        "the defender must block if able"
    );
    let s = block(&s, P1, griffin, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.find_on_battlefield(P1, &THRABEN_PUREBLOODS).is_none(),
        "deathtouch"
    );
}

/// Death's Caress: destroy target creature; if it was a Human, gain life
/// equal to its toughness, even if it wasn't destroyed.
#[test]
fn deaths_caress_gains_life_for_humans() {
    let build = |card| {
        Scenario::new()
            .battlefield(P1, &[card])
            .hand(P0, &[DEATHS_CARESS])
            .mana(P0, ManaType::Black, 5)
            .life(P0, 10)
            .build()
    };
    let s = build(DOOMED_TRAVELER);
    let t = s.find_on_battlefield(P1, &DOOMED_TRAVELER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DEATHS_CARESS,
        vec![Target::Object(t)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 11, "a 1/1 Human");
    let s = build(ELGAUD_INQUISITOR);
    let t = s.find_on_battlefield(P1, &ELGAUD_INQUISITOR).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DEATHS_CARESS,
        vec![Target::Object(t)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 12, "a 2/2 Human");
    let s = build(GRIZZLY_BEARS);
    let t = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DEATHS_CARESS,
        vec![Target::Object(t)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 10, "not a Human");
}

/// Death's Caress on an indestructible Human: not destroyed, still gains.
#[test]
fn deaths_caress_checks_humanity_even_if_not_destroyed() {
    let s = Scenario::new()
        .battlefield(P1, &[ELGAUD_INQUISITOR])
        .card_in_hand(P1, ward())
        .hand(P0, &[DEATHS_CARESS])
        .mana(P0, ManaType::Black, 5)
        .life(P0, 10)
        .build();
    let t = s.find_on_battlefield(P1, &ELGAUD_INQUISITOR).unwrap();
    let s = cast(
        &s,
        P0,
        &DEATHS_CARESS,
        vec![Target::Object(t)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &OracleId::new("test-ward"),
        vec![Target::Object(t)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &ELGAUD_INQUISITOR).is_some());
    assert_eq!(s.player(P0).life, 12);
}

/// Falkenrath Torturer: sacrifice a creature for flying; a Human also gives
/// it a +1/+1 counter.
#[test]
fn falkenrath_torturer_sacrifices_for_flying_and_humans_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_TORTURER, DOOMED_TRAVELER, GRIZZLY_BEARS])
        .build();
    let t = s.find_on_battlefield(P0, &FALKENRATH_TORTURER).unwrap();
    let human = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, t, "Sacrifice a creature");
    let sac = |s: &GameState, v: ObjectId| {
        settle(
            &activate(
                s,
                P0,
                t,
                i,
                vec![],
                Payment {
                    additional: vec![AdditionalCost::Sacrifice(v)],
                    ..Payment::from_pool()
                },
            )
            .unwrap(),
        )
    };
    let s = sac(&s, bears);
    assert!(s.has_keyword(t, Keyword::Flying));
    assert_eq!(plus(&s, t), 0, "not a Human");
    let s = sac(&s, human);
    assert_eq!(plus(&s, t), 1, "a Human");
    // It can sacrifice itself.
    let s = sac(&s, t);
    assert!(s.find_on_battlefield(P0, &FALKENRATH_TORTURER).is_none());
}

/// Farbog Boneflinger: -2/-2 to a target creature, mandatory.
#[test]
fn farbog_boneflinger_gives_minus_two() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, THRABEN_PUREBLOODS])
        .hand(P0, &[FARBOG_BONEFLINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let griffin = s.find_on_battlefield(P1, &THRABEN_PUREBLOODS).unwrap();
    let s = cast(&s, P0, &FARBOG_BONEFLINGER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(griffin)]);
    let s = settle(&s);
    assert_eq!(stats(&s, griffin), (Some(1), Some(3)));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

/// Farbog Boneflinger alone: it must target itself.
#[test]
fn farbog_boneflinger_alone_targets_itself() {
    let s = Scenario::new()
        .hand(P0, &[FARBOG_BONEFLINGER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast(&s, P0, &FARBOG_BONEFLINGER, vec![], Payment::from_pool());
    let s = settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let b = s.find_on_battlefield(P0, &FARBOG_BONEFLINGER).unwrap();
        settle(&choose_targets(&s, P0, vec![Target::Object(b)]))
    } else {
        s
    };
    assert!(
        s.find_on_battlefield(P0, &FARBOG_BONEFLINGER).is_none(),
        "it gave itself -2/-2 and died"
    );
}

/// Fiend of the Shadows: on combat damage to a player, that player exiles a
/// card from their hand and you may play it; sacrifice a Human to
/// regenerate.
#[test]
fn fiend_of_the_shadows_steals_a_card_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[FIEND_OF_THE_SHADOWS])
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P0, &[FOREST, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let f = s.find_on_battlefield(P0, &FIEND_OF_THE_SHADOWS).unwrap();
    let s = hit_unblocked(&s, f);
    let s = settle(&s);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice { player, .. }) if player == P1 => {
            let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
            settle(&choose(&s, P1, vec![bears]))
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    let exiled = exiled_owned_by(&s, P1);
    assert_eq!(exiled.len(), 1);
    // P0 plays it from exile (after combat, in the second main phase).
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let r = cast_from(&s, P0, exiled[0], vec![], Payment::tap(&forests));
    assert!(r.is_ok(), "{:?}", r.err());
}

/// Fiend of the Shadows: sacrifice a Human to regenerate it.
#[test]
fn fiend_of_the_shadows_regenerates_by_sacrificing_a_human() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FIEND_OF_THE_SHADOWS, DOOMED_TRAVELER])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let f = s.find_on_battlefield(P0, &FIEND_OF_THE_SHADOWS).unwrap();
    let human = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let i = ability_index(&s, f, "Regenerate this creature");
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(f)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(human)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FIEND_OF_THE_SHADOWS).is_some());
    assert!(s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_none());
}

/// Geralf's Messenger: enters tapped, the target opponent loses 2 life;
/// undying brings it back (and it triggers again).
#[test]
fn geralfs_messenger_drains_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[GERALFS_MESSENGER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(&s, P0, &GERALFS_MESSENGER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    let m = s.find_on_battlefield(P0, &GERALFS_MESSENGER).unwrap();
    assert!(s.object(m).unwrap().tapped);
    assert_eq!(s.player(P1).life, 18);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GERALFS_MESSENGER])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let m = s.find_on_battlefield(P0, &GERALFS_MESSENGER).unwrap();
    let s = murder(&s, P1, m);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        settle(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    } else {
        settle(&s)
    };
    let m = s.find_on_battlefield(P0, &GERALFS_MESSENGER).unwrap();
    assert_eq!(stats(&s, m), (Some(4), Some(3)));
    assert!(s.object(m).unwrap().tapped);
    assert_eq!(s.player(P1).life, 18);
}

/// Gravecrawler: can't block; castable from your graveyard only while you
/// control a Zombie.
#[test]
fn gravecrawler_casts_from_the_graveyard_with_a_zombie() {
    let s = Scenario::new()
        .graveyard(P0, &[GRAVECRAWLER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let g = s.find_in_graveyard(P0, &GRAVECRAWLER).unwrap();
    assert!(cast_from(&s, P0, g, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[HIGHBORN_GHOUL])
        .graveyard(P0, &[GRAVECRAWLER])
        .mana(P0, ManaType::Black, 1)
        .build();
    let g = s.find_in_graveyard(P0, &GRAVECRAWLER).unwrap();
    let s = settle(&cast_from(&s, P0, g, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRAVECRAWLER).is_some());
}

/// Gravecrawler can't block.
#[test]
fn gravecrawler_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRAVECRAWLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let g = s.find_on_battlefield(P0, &GRAVECRAWLER).unwrap();
    let b = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[b], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P0, &[(g, b)]).is_err());
    assert_eq!(stats(&s, g), (Some(2), Some(1)));
}

/// Gruesome Discovery: target player discards two cards; with morbid, you
/// look at their hand and choose the two.
#[test]
fn gruesome_discovery_discards_two_or_you_choose_with_morbid() {
    let build = |morbid: bool| {
        Scenario::new()
            .hand(P0, &[GRUESOME_DISCOVERY])
            .hand(P1, &[GRIZZLY_BEARS, BEAR_CUB, FOREST])
            .mana(P0, ManaType::Black, 4)
            .creature_died_this_turn(morbid)
            .build()
    };
    let s = build(false);
    let s = cast(
        &s,
        P0,
        &GRUESOME_DISCOVERY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bears, cub]);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
    // Morbid: the caster chooses.
    let s = build(true);
    let s = cast(
        &s,
        P0,
        &GRUESOME_DISCOVERY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Harrowing Journey: target player draws three cards and loses 3 life.
#[test]
fn harrowing_journey_draws_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[HARROWING_JOURNEY])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HARROWING_JOURNEY,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

/// Highborn Ghoul: intimidate.
#[test]
fn highborn_ghoul_has_intimidate() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HIGHBORN_GHOUL])
        .battlefield(P1, &[GRIZZLY_BEARS, HIGHBORN_GHOUL])
        .build();
    let g = s.find_on_battlefield(P0, &HIGHBORN_GHOUL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ghoul = s.find_on_battlefield(P1, &HIGHBORN_GHOUL).unwrap();
    assert!(s.has_keyword(g, Keyword::Intimidate));
    let s = attack(&s, P0, &[g], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, g)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(ghoul, g)]).is_ok());
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Increasing Ambition: search for a card; cast from a graveyard, for two.
#[test]
fn increasing_ambition_tutors_one_or_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[INCREASING_AMBITION])
        .library(P0, &[GRIZZLY_BEARS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &INCREASING_AMBITION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_graveyard(P0, &INCREASING_AMBITION).unwrap();
    let s = cast_from(&s, P0, card, vec![], flashback()).unwrap();
    let s = resolve_top(&s);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![cub, forest]);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &INCREASING_AMBITION).is_none());
}

/// Mikaeus, the Unhallowed: intimidate; other non-Human creatures get +1/+1
/// and undying; a Human that deals damage to you is destroyed.
#[test]
fn mikaeus_the_unhallowed_buffs_non_humans_with_undying() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[MIKAEUS_THE_UNHALLOWED, GRIZZLY_BEARS, DOOMED_TRAVELER],
        )
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let m = s.find_on_battlefield(P0, &MIKAEUS_THE_UNHALLOWED).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert!(s.has_keyword(m, Keyword::Intimidate));
    assert_eq!(stats(&s, m), (Some(5), Some(5)), "not buffed itself");
    assert_eq!(stats(&s, bears), (Some(3), Some(3)));
    assert_eq!(stats(&s, human), (Some(1), Some(1)), "Humans aren't buffed");
    // Undying: the Bears return with a counter (and the anthem).
    let s = murder(&s, P1, bears);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus(&s, bears), 1);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    // A Human has no undying.
    let s = murder(&s, P1, human);
    assert!(s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_none());
}

/// Mikaeus: a Human that deals damage to you is destroyed.
#[test]
fn mikaeus_the_unhallowed_destroys_humans_that_damage_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIKAEUS_THE_UNHALLOWED])
        .battlefield(P1, &[DOOMED_TRAVELER, GRIZZLY_BEARS])
        .build();
    let human = s.find_on_battlefield(P1, &DOOMED_TRAVELER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[human, bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert!(
        s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none(),
        "destroyed"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Ravenous Demon: sacrifice a Human to transform it, at sorcery speed.
#[test]
fn ravenous_demon_transforms_by_sacrificing_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_DEMON_ARCHDEMON_OF_GREED, DOOMED_TRAVELER])
        .build();
    let d = s
        .find_on_battlefield(P0, &RAVENOUS_DEMON_ARCHDEMON_OF_GREED)
        .unwrap();
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let i = ability_index(&s, d, "Sacrifice a Human");
    let pay_h = Payment {
        additional: vec![AdditionalCost::Sacrifice(h)],
        ..Payment::from_pool()
    };
    // Not at instant speed.
    let busy = {
        let mut t = s.clone();
        t.stack.clear();
        advance_until(&t, |t| t.turn.step == Step::BeginningOfCombat)
    };
    assert!(activate(&busy, P0, d, i, vec![], pay_h.clone()).is_err());
    let s = settle(&activate(&s, P0, d, i, vec![], pay_h).unwrap());
    assert_eq!(face_name(&s, d), "Archdemon of Greed");
    assert_eq!(stats(&s, d), (Some(9), Some(9)));
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::Trample));
}

/// Archdemon of Greed: sacrifice a Human each upkeep, or tap it and take 9.
#[test]
fn archdemon_of_greed_demands_a_human_each_upkeep() {
    let upkeep = |humans: bool| {
        let sc = Scenario::new()
            .battlefield_transformed(P0, &[RAVENOUS_DEMON_ARCHDEMON_OF_GREED])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        let sc = if humans {
            sc.battlefield(P0, &[DOOMED_TRAVELER])
        } else {
            sc
        };
        let s = sc.build();
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        settle(&s)
    };
    let s = upkeep(true);
    assert!(s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_none());
    assert_eq!(s.player(P0).life, 20);
    let s = upkeep(false);
    let d = s
        .find_on_battlefield(P0, &RAVENOUS_DEMON_ARCHDEMON_OF_GREED)
        .unwrap();
    assert!(s.object(d).unwrap().tapped);
    assert_eq!(s.player(P0).life, 11);
}

/// Reap the Seagraf: a 2/2 Zombie; flashback {4}{U}.
#[test]
fn reap_the_seagraf_makes_a_zombie_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[REAP_THE_SEAGRAF])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &REAP_THE_SEAGRAF,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Zombie Token"), 1);
    let card = s.find_in_graveyard(P0, &REAP_THE_SEAGRAF).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(count_named(&s, P0, "Zombie Token"), 2);
    assert!(s.find_in_graveyard(P0, &REAP_THE_SEAGRAF).is_none());
}

/// Sightless Ghoul: can't block; undying.
#[test]
fn sightless_ghoul_cant_block_and_has_undying() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIGHTLESS_GHOUL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let g = s.find_on_battlefield(P0, &SIGHTLESS_GHOUL).unwrap();
    let b = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[b], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P0, &[(g, b)]).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIGHTLESS_GHOUL])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let g = s.find_on_battlefield(P0, &SIGHTLESS_GHOUL).unwrap();
    let s = murder(&s, P1, g);
    let g = s.find_on_battlefield(P0, &SIGHTLESS_GHOUL).unwrap();
    assert_eq!(plus(&s, g), 1);
}

/// Skirsdag Flayer: sacrifice a Human (itself included) to destroy a
/// target creature, even itself.
#[test]
fn skirsdag_flayer_sacrifices_a_human_to_destroy_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SKIRSDAG_FLAYER, DOOMED_TRAVELER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let f = s.find_on_battlefield(P0, &SKIRSDAG_FLAYER).unwrap();
    let h = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, f, "Destroy target creature");
    let s2 = settle(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(h)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s2.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s2.find_on_battlefield(P0, &DOOMED_TRAVELER).is_none());
    // Targeting itself and sacrificing itself to pay.
    let s3 = settle(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(f)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(f)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s3.find_on_battlefield(P0, &SKIRSDAG_FLAYER).is_none());
    // A non-Human can't be sacrificed for it.
    let s4 = Scenario::new()
        .battlefield(P0, &[SKIRSDAG_FLAYER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let f = s4.find_on_battlefield(P0, &SKIRSDAG_FLAYER).unwrap();
    let b = s4.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s4,
            P0,
            f,
            i,
            vec![Target::Object(b)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(b)],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

/// Spiteful Shadows: whenever enchanted creature is dealt damage, it deals
/// that much damage to its controller.
#[test]
fn spiteful_shadows_reflects_damage_to_the_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SPITEFUL_SHADOWS, P1, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17, "all 3 damage, though it was lethal");
}

/// Tragic Slip: -1/-1, or -13/-13 with morbid.
#[test]
fn tragic_slip_checks_morbid() {
    let build = |morbid| {
        Scenario::new()
            .battlefield(P1, &[SILVERCLAW_GRIFFIN])
            .hand(P0, &[TRAGIC_SLIP])
            .mana(P0, ManaType::Black, 1)
            .creature_died_this_turn(morbid)
            .build()
    };
    let s = build(false);
    let g = s.find_on_battlefield(P1, &SILVERCLAW_GRIFFIN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TRAGIC_SLIP,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, g), (Some(2), Some(1)));
    let s = build(true);
    let g = s.find_on_battlefield(P1, &SILVERCLAW_GRIFFIN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TRAGIC_SLIP,
        vec![Target::Object(g)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SILVERCLAW_GRIFFIN).is_none());
}

/// Undying Evil: the target gains undying until end of turn.
#[test]
fn undying_evil_gives_undying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[UNDYING_EVIL])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &UNDYING_EVIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = murder(&s, P1, bears);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus(&s, back), 1);
}

/// Vengeful Vampire: flying; undying.
#[test]
fn vengeful_vampire_returns_once() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VENGEFUL_VAMPIRE])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 6)
        .build();
    let v = s.find_on_battlefield(P0, &VENGEFUL_VAMPIRE).unwrap();
    assert!(s.has_keyword(v, Keyword::Flying));
    let s = murder(&s, P1, v);
    let v = s.find_on_battlefield(P0, &VENGEFUL_VAMPIRE).unwrap();
    assert_eq!(stats(&s, v), (Some(4), Some(3)));
    let s = murder(&s, P1, v);
    assert!(s.find_on_battlefield(P0, &VENGEFUL_VAMPIRE).is_none());
}

/// Wakedancer: a Zombie when it enters if a creature died this turn.
#[test]
fn wakedancer_makes_a_zombie_with_morbid() {
    let build = |morbid| {
        Scenario::new()
            .hand(P0, &[WAKEDANCER])
            .mana(P0, ManaType::Black, 3)
            .creature_died_this_turn(morbid)
            .build()
    };
    let s = settle(&cast(
        &build(true),
        P0,
        &WAKEDANCER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Zombie Token"), 1);
    let s = settle(&cast(
        &build(false),
        P0,
        &WAKEDANCER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Zombie Token"), 0);
    assert!(s.find_on_battlefield(P0, &WAKEDANCER).is_some());
}

/// Zombie Apocalypse: all your Zombie creature cards return tapped, then
/// all Humans (yours and theirs) are destroyed.
#[test]
fn zombie_apocalypse_returns_zombies_then_destroys_humans() {
    let s = Scenario::new()
        .hand(P0, &[ZOMBIE_APOCALYPSE])
        .graveyard(P0, &[HIGHBORN_GHOUL, GRIZZLY_BEARS])
        .graveyard(P1, &[GRAVECRAWLER])
        .battlefield(P0, &[ELGAUD_INQUISITOR])
        .battlefield(P1, &[DOOMED_TRAVELER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ZOMBIE_APOCALYPSE,
        vec![],
        Payment::from_pool(),
    ));
    let ghoul = s.find_on_battlefield(P0, &HIGHBORN_GHOUL).unwrap();
    assert!(s.object(ghoul).unwrap().tapped);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "not a Zombie"
    );
    assert!(
        s.find_in_graveyard(P1, &GRAVECRAWLER).is_some(),
        "not your graveyard"
    );
    assert!(s.find_on_battlefield(P0, &ELGAUD_INQUISITOR).is_none());
    assert!(s.find_on_battlefield(P1, &DOOMED_TRAVELER).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Curse of Misfortunes: at the beginning of your upkeep, you may search
/// for a Curse card without the name of a Curse attached to the enchanted
/// player and put it onto the battlefield attached to that player.
#[test]
fn curse_of_misfortunes_fetches_a_different_curse() {
    let mut s = Scenario::new()
        .battlefield(P0, &[CURSE_OF_MISFORTUNES])
        .library(
            P0,
            &[CURSE_OF_MISFORTUNES, TRESPASSERS_CURSE, GRIZZLY_BEARS],
        )
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    let on_p1 = s.find_on_battlefield(P0, &CURSE_OF_MISFORTUNES).unwrap();
    s.object_mut(on_p1).unwrap().attached_to_player = Some(P1);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let lib = s.player(P0).library.clone();
    let same_name = lib[0];
    let trespassers = lib[1];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![same_name],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "a Curse with the name of one attached to that player"
    );
    let s = choose(&s, P0, vec![trespassers]);
    let curse = s.find_on_battlefield(P0, &TRESPASSERS_CURSE).unwrap();
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
}

//! Behaviour tests for the green Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn aggressive_mammoth_gives_other_creatures_you_control_trample() {
    // Trample. Other creatures you control have trample.
    let s = Scenario::new()
        .battlefield(P0, &[AGGRESSIVE_MAMMOTH, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mammoth = s.find_on_battlefield(P0, &AGGRESSIVE_MAMMOTH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(mammoth), s.toughness(mammoth)), (Some(8), Some(8)));
    assert!(s.has_keyword(mammoth, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));

    // The granted trample works: a Bear Cub blocked by a 1/1.
    let mut game = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AGGRESSIVE_MAMMOTH, BEAR_CUB])
            .battlefield(P1, &[LLANOWAR_ELVES]),
    );
    let bear = game.bf(P0, &BEAR_CUB);
    let elves = game.bf(P1, &LLANOWAR_ELVES);
    game.attack(P0, &[bear], P1);
    game.advance_to(1, Step::DeclareBlockers);
    game.block(P1, &[(elves, bear)]);
    game.advance_to(1, Step::CombatDamage);
    assert!(
        matches!(
            game.s.pending,
            Some(Decision::AssignCombatDamage {
                trample_to: Some(_),
                ..
            })
        ),
        "with trample the bear may assign excess to the player"
    );
    game.step_forward();
    assert_eq!(game.life(P1), 19, "one damage trampled over");
}

#[test]
fn ambush_wolf_has_flash_and_exiles_a_graveyard_card() {
    // Flash. When this creature enters, exile up to one target card from a
    // graveyard.
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[AMBUSH_WOLF])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    // P1 (active) passes; P0 casts on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let s = resolve_top(&cast(&s, P0, &AMBUSH_WOLF, vec![], Payment::from_pool()));
    let wolf = s.find_on_battlefield(P0, &AMBUSH_WOLF).unwrap();
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(4), Some(2)));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.player(P1).graveyard.is_empty());
    exiled(&s, &SERRA_ANGEL);
}

#[test]
fn bite_down_deals_damage_equal_to_power_one_way() {
    // Target creature you control deals damage equal to its power to target
    // creature or planeswalker you don't control.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[MAGNIGOTH_SENTRY])
        .battlefield(P1, &[GIGANTOSAURUS, SERRA_ANGEL])
        .hand(P0, &[BITE_DOWN])
        .build();
    let sentry = s.find_on_battlefield(P0, &MAGNIGOTH_SENTRY).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BITE_DOWN,
        vec![Target::Object(sentry), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage kills the 4/4"
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(sentry).unwrap().damage, 0, "it isn't a fight");
}

#[test]
fn broken_wings_destroys_a_flier_but_not_a_ground_creature() {
    // Destroy target artifact, enchantment, or creature with flying.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[BROKEN_WINGS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BROKEN_WINGS,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature without flying isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROKEN_WINGS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn bushwhack_searches_for_a_basic_land() {
    // Choose one — Search your library for a basic land card, reveal it, put
    // it into your hand, then shuffle.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[BUSHWHACK])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let forest = s.player(P0).library[1];
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BUSHWHACK,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![forest], "only the basic land"),
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn bushwhack_fight_mode() {
    // ...or target creature you control fights target creature you don't
    // control.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[BUSHWHACK])
        .battlefield(P0, &[MAGNIGOTH_SENTRY])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let sentry = s.find_on_battlefield(P0, &MAGNIGOTH_SENTRY).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BUSHWHACK,
        vec![Target::Object(sentry), Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(sentry).unwrap().damage, 2, "the bear hit back");
}

#[test]
fn cackling_prowler_grows_at_end_step_if_a_creature_died() {
    // Ward {2}. Morbid — At the beginning of your end step, if a creature
    // died this turn, put a +1/+1 counter on this creature.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .creature_died_this_turn(true)
        .battlefield(P0, &[CACKLING_PROWLER])
        .build();
    let prowler = s.find_on_battlefield(P0, &CACKLING_PROWLER).unwrap();
    assert_eq!((s.power(prowler), s.toughness(prowler)), (Some(4), Some(3)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(
        s.object(prowler)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(prowler), Some(5));

    // No death, no counter.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[CACKLING_PROWLER])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number == 2);
    let prowler = s.find_on_battlefield(P0, &CACKLING_PROWLER).unwrap();
    assert_eq!(
        s.object(prowler)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

#[test]
fn cackling_prowler_has_ward_2() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .hand(P1, &[GIANT_GROWTH])
        .battlefield(P0, &[CACKLING_PROWLER])
        .build();
    let prowler = s.find_on_battlefield(P0, &CACKLING_PROWLER).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(prowler)],
        Payment::from_pool(),
    );
    assert_eq!(
        s.stack.len(),
        2,
        "ward triggers when an opponent targets it"
    );
    // P1 can't pay {2}: the spell is countered.
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty());
    assert_eq!(s.power(prowler), Some(4));
    assert!(s.find_in_graveyard(P1, &GIANT_GROWTH).is_some());
}

#[test]
fn circuitous_route_fetches_basics_and_gates_tapped() {
    // Search your library for up to two basic land cards and/or Gate cards,
    // put them onto the battlefield tapped, then shuffle.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[CIRCUITOUS_ROUTE])
        .library(P0, &[BEAR_CUB, AZORIUS_GUILDGATE, FOREST, CRYPTIC_CAVES])
        .build();
    let lib = s.player(P0).library.clone();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CIRCUITOUS_ROUTE,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                candidates, max: 2, ..
            },
            ..
        }) => assert_eq!(candidates, &vec![lib[1], lib[2]], "basic land or Gate"),
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![lib[1], lib[2]]);
    let gate = s.find_on_battlefield(P0, &AZORIUS_GUILDGATE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(gate).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn druid_of_the_cowl_taps_for_green() {
    // {T}: Add {G}.
    let s = Scenario::new()
        .battlefield(P0, &[DRUID_OF_THE_COWL])
        .build();
    let druid = s.find_on_battlefield(P0, &DRUID_OF_THE_COWL).unwrap();
    assert_eq!((s.power(druid), s.toughness(druid)), (Some(1), Some(3)));
    let s = activate(&s, P0, druid, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(s.object(druid).unwrap().tapped);
}

#[test]
fn dwynen_pumps_other_elves_and_gains_life_per_attacking_elf() {
    // Reach. Other Elf creatures you control get +1/+1. Whenever Dwynen
    // attacks, you gain 1 life for each attacking Elf you control.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DWYNEN_GILT_LEAF_DAEN, LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let dwynen = s.find_on_battlefield(P0, &DWYNEN_GILT_LEAF_DAEN).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(dwynen, Keyword::Reach));
    assert_eq!((s.power(dwynen), s.toughness(dwynen)), (Some(3), Some(4)));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(2), Some(2)));
    assert_eq!(s.power(bear), Some(2), "not an Elf");
    let s = attack(&s, P0, &[dwynen, elves, bear], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "two attacking Elves");
}

#[test]
fn elvish_regrower_returns_a_permanent_card() {
    // When this creature enters, return target permanent card from your
    // graveyard to your hand.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .hand(P0, &[ELVISH_REGROWER])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELVISH_REGROWER,
        vec![],
        Payment::from_pool(),
    ));
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(opt)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
}

#[test]
fn felling_blow_counters_then_deals_damage_equal_to_power() {
    // Put a +1/+1 counter on target creature you control. Then that creature
    // deals damage equal to its power to target creature an opponent
    // controls.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[FELLING_BLOW])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[DRUID_OF_THE_COWL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let druid = s.find_on_battlefield(P1, &DRUID_OF_THE_COWL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FELLING_BLOW,
        vec![Target::Object(bear), Target::Object(druid)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(
        s.find_in_graveyard(P1, &DRUID_OF_THE_COWL).is_some(),
        "3 damage (the power after the counter) kills the 1/3"
    );
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

#[test]
fn fynn_gives_two_poison_counters_on_deathtouch_combat_damage() {
    // Deathtouch. Whenever a creature you control with deathtouch deals
    // combat damage to a player, that player gets two poison counters.
    let mut game = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FYNN_THE_FANGBEARER, BEAR_CUB]),
    );
    let fynn = game.bf(P0, &FYNN_THE_FANGBEARER);
    let bear = game.bf(P0, &BEAR_CUB);
    assert!(game.s.has_keyword(fynn, Keyword::Deathtouch));
    game.attack(P0, &[fynn, bear], P1);
    game.advance_to(1, Step::CombatDamage);
    assert_eq!(game.life(P1), 17);
    while !game.s.stack.is_empty() {
        game.resolve_top();
    }
    assert_eq!(
        game.s.player(P1).poison(),
        2,
        "only Fynn has deathtouch; the bear adds none"
    );
}

#[test]
fn genesis_wave_puts_cheap_permanents_onto_the_battlefield() {
    // Reveal the top X cards of your library. You may put any number of
    // permanent cards with mana value X or less from among them onto the
    // battlefield. Then put all cards revealed this way that weren't put onto
    // the battlefield into your graveyard.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(P0, &[GENESIS_WAVE])
        .library(P0, &[BEAR_CUB, OPT, SERRA_ANGEL, FOREST])
        .build();
    let lib = s.player(P0).library.clone();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &GENESIS_WAVE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    // Top 2: Bear Cub (mv 2) and Opt (not a permanent).
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates, &vec![lib[0]]);
            choose(&s, P0, vec![lib[0]])
        }
        other => panic!("{other:?}"),
    };
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        2,
        "Serra Angel and Forest untouched"
    );
}

#[test]
fn gnarlback_rhino_draws_when_you_target_it() {
    // Trample. Whenever you cast a spell that targets this creature, draw a
    // card.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[GNARLBACK_RHINO])
        .library(P0, &[FOREST])
        .build();
    let rhino = s.find_on_battlefield(P0, &GNARLBACK_RHINO).unwrap();
    assert!(s.has_keyword(rhino, Keyword::Trample));
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(rhino)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.power(rhino), Some(7));
}

#[test]
fn imperious_perfect_pumps_elves_and_makes_elf_warriors() {
    // Other Elves you control get +1/+1. {G}, {T}: Create a 1/1 green Elf
    // Warrior creature token.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[IMPERIOUS_PERFECT, LLANOWAR_ELVES])
        .build();
    let perfect = s.find_on_battlefield(P0, &IMPERIOUS_PERFECT).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.power(perfect), Some(2));
    assert_eq!(s.power(elves), Some(2));
    let s = resolve_top(&activate(&s, P0, perfect, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(perfect).unwrap().tapped);
    let token = s
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Elf Warrior Token")
        .map(|o| o.id)
        .expect("an Elf Warrior token");
    assert_eq!(
        (s.power(token), s.toughness(token)),
        (Some(2), Some(2)),
        "1/1 plus the lord"
    );
}

#[test]
fn inspiring_call_draws_per_countered_creature_and_grants_indestructible() {
    // Draw a card for each creature you control with a +1/+1 counter on it.
    // Those creatures gain indestructible until end of turn.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .hand(P0, &[INSPIRING_CALL])
        .battlefield(P0, &[BEAR_CUB, MAGNIGOTH_SENTRY, DRUID_OF_THE_COWL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &MAGNIGOTH_SENTRY, CounterKind::PlusOnePlusOne, 2)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sentry = s.find_on_battlefield(P0, &MAGNIGOTH_SENTRY).unwrap();
    let druid = s.find_on_battlefield(P0, &DRUID_OF_THE_COWL).unwrap();
    let s = resolve_top(&cast(&s, P0, &INSPIRING_CALL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.has_keyword(sentry, Keyword::Indestructible));
    assert!(!s.has_keyword(druid, Keyword::Indestructible));
}

#[test]
fn joraga_invocation_pumps_and_forces_blocks() {
    // Each creature you control gets +3/+3 until end of turn and must be
    // blocked this turn if able.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .hand(P0, &[JORAGA_INVOCATION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[DRUID_OF_THE_COWL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let druid = s.find_on_battlefield(P1, &DRUID_OF_THE_COWL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JORAGA_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert_eq!(s.power(druid), Some(1), "only your creatures");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the bear must be blocked if able"
    );
    let s = block(&s, P1, druid, bear);
    assert!(s.object(druid).unwrap().is_blocking());
}

/// Joraga Invocation: rule 611.2c, a creature you get later in the turn
/// doesn't get +3/+3, but must be blocked if able.
#[test]
fn joraga_invocation_later_creatures_must_be_blocked() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[JORAGA_INVOCATION, RAGING_GOBLIN])
        .battlefield(P1, &[DRUID_OF_THE_COWL])
        .build();
    let druid = s.find_on_battlefield(P1, &DRUID_OF_THE_COWL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JORAGA_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &RAGING_GOBLIN, vec![], Payment::from_pool()));
    let late = s.find_on_battlefield(P0, &RAGING_GOBLIN).unwrap();
    assert_eq!(s.power(late), Some(1));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[late], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let none = GameAction::declare_blockers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = block(&s, P1, druid, late);
    assert!(s.object(druid).unwrap().is_blocking());
}

#[test]
fn loot_allows_an_additional_land_each_turn() {
    // You may play an additional land on each of your turns.
    let s = Scenario::new()
        .battlefield(P0, &[LOOT_EXUBERANT_EXPLORER])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let loot = s.find_on_battlefield(P0, &LOOT_EXUBERANT_EXPLORER).unwrap();
    assert_eq!((s.power(loot), s.toughness(loot)), (Some(1), Some(4)));
    let s = play_land(&s, P0, &FOREST);
    let s = play_land(&s, P0, &FOREST);
    let third = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, third).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one additional land"
    );
}

#[test]
fn loot_puts_a_creature_from_the_top_six_onto_the_battlefield() {
    // {4}{G}{G}, {T}: Look at the top six cards of your library. You may
    // reveal a creature card with mana value less than or equal to the number
    // of lands you control from among them and put it onto the battlefield.
    // Put the rest on the bottom in a random order.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .battlefield(P0, &[LOOT_EXUBERANT_EXPLORER, FOREST, FOREST, FOREST])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                BEAR_CUB,
                OPT,
                FOREST,
                GIGANTOSAURUS,
                PLAINS,
                MAGNIGOTH_SENTRY,
            ],
        )
        .build();
    let loot = s.find_on_battlefield(P0, &LOOT_EXUBERANT_EXPLORER).unwrap();
    let lib = s.player(P0).library.clone();
    let s = resolve_top(&activate(&s, P0, loot, 1, vec![], Payment::from_pool()).unwrap());
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                candidates, looked, ..
            },
            ..
        }) => {
            assert_eq!(looked.len(), 6);
            assert_eq!(
                candidates,
                &vec![lib[1]],
                "only Bear Cub has mana value <= 3"
            );
            choose(&s, P0, vec![lib[1]])
        }
        other => panic!("{other:?}"),
    };
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 6);
    assert_eq!(
        s.object(library[0]).unwrap().card.oracle_id,
        Some(MAGNIGOTH_SENTRY),
        "the rest went under the seventh card"
    );
}

#[test]
fn mild_mannered_librarian_stops_being_a_human() {
    // "{3}{G}: This creature becomes a Werewolf. Put two +1/+1 counters on it
    // and you draw a card. Activate only once." It loses its other creature
    // types (205.1a).
    let s = Scenario::new()
        .battlefield(P0, &[MILD_MANNERED_LIBRARIAN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = s.find_on_battlefield(P0, &MILD_MANNERED_LIBRARIAN).unwrap();
    assert!(s.characteristics(id).unwrap().has_subtype("Human"));
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(id).unwrap();
    assert!(c.has_subtype("Werewolf"));
    assert!(!c.has_subtype("Human"), "no longer a Human");
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
}

/// Treetop Snarespinner's activated ability, after Reach and Deathtouch.
const SNARESPINNER_ABILITY: usize = 2;

const P1P1: CounterKind = CounterKind::PlusOnePlusOne;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&P1P1)
}

fn tokens_named<'a>(s: &'a GameState, name: &str) -> Vec<&'a GameObject> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == name)
        .collect()
}

fn pending_trigger_targets(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

/// P1 attacks with `attackers`; returns the state where P0 declares blockers.
fn p1_attacks(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P1, attackers, P0);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

#[test]
fn magnigoth_sentry_has_reach_and_can_block_a_flier() {
    // "Reach." 4/4.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[VANGUARD_SERAPH])
        .battlefield(P0, &[MAGNIGOTH_SENTRY, BEAR_CUB])
        .build();
    let seraph = s.find_on_battlefield(P1, &VANGUARD_SERAPH).unwrap();
    let sentry = s.find_on_battlefield(P0, &MAGNIGOTH_SENTRY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(4), Some(4)));
    let s = p1_attacks(&s, &[seraph]);
    let bear_block = GameAction::declare_blockers(
        P0,
        vec![BlockDeclaration {
            blocker: bear,
            attacker: seraph,
        }],
    )
    .build();
    assert!(
        apply(&s, bear_block, &ApplyFlags::NONE).is_err(),
        "no reach"
    );
    let s = block(&s, P0, sentry, seraph);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P1, &VANGUARD_SERAPH).is_none());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn mold_adder_grows_when_an_opponent_casts_a_blue_spell() {
    // "Whenever an opponent casts a blue or black spell, you may put a +1/+1
    // counter on this creature."
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOLD_ADDER])
        .battlefield(P1, &[ISLAND, FOREST])
        .hand(P1, &[OPT, LLANOWAR_ELVES])
        .library(P1, &[FOREST, FOREST])
        .build();
    let adder = s.find_on_battlefield(P0, &MOLD_ADDER).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();

    // A green spell doesn't trigger it.
    let green = cast(&s, P1, &LLANOWAR_ELVES, vec![], Payment::tap(&[forest]));
    assert_eq!(green.stack.len(), 1);

    let s = cast(&s, P1, &OPT, vec![], Payment::tap(&[island]));
    assert_eq!(s.stack.len(), 2, "Opt and the trigger");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let declined = option(&s, P0, 0);
    assert_eq!(counters(&declined, adder), 0);
    let s = option(&s, P0, 1);
    assert_eq!(counters(&s, adder), 1);
    assert_eq!(s.power(adder), Some(2));
}

#[test]
fn needletooth_pack_morbid_puts_two_counters_at_end_step() {
    // "Morbid — At the beginning of your end step, if a creature died this
    // turn, put two +1/+1 counters on target creature you control."
    let base = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[NEEDLETOOTH_PACK, BEAR_CUB]);
    let s = base.clone().creature_died_this_turn(true).build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, pending_trigger_targets);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 2);
    assert_eq!(s.power(bear), Some(4));

    // Without a death, nothing triggers.
    let s = base.build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

#[test]
fn nessian_hornbeetle_grows_with_another_big_creature() {
    // "At the beginning of combat on your turn, if you control another
    // creature with power 4 or greater, put a +1/+1 counter on this creature."
    let at_combat = |s: &GameState| s.turn.step == Step::BeginningOfCombat && s.priority.is_some();
    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_HORNBEETLE, MAGNIGOTH_SENTRY])
        .build();
    let beetle = s.find_on_battlefield(P0, &NESSIAN_HORNBEETLE).unwrap();
    let s = advance_until(&s, at_combat);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, beetle), 1);
    assert_eq!(s.power(beetle), Some(3));

    let s = Scenario::new()
        .battlefield(P0, &[NESSIAN_HORNBEETLE, BEAR_CUB])
        .build();
    let s = advance_until(&s, at_combat);
    assert!(s.stack.is_empty(), "no other creature with power 4+");
}

#[test]
fn ordeal_of_nylea_third_counter_sacrifices_it_and_fetches_two_basics() {
    // "Whenever enchanted creature attacks, put a +1/+1 counter on it. Then if
    // it has three or more +1/+1 counters on it, sacrifice this Aura. When you
    // sacrifice this Aura, search your library for up to two basic land
    // cards, put them onto the battlefield tapped, then shuffle."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ORDEAL_OF_NYLEA, P0, &BEAR_CUB)
        .counters(P0, &BEAR_CUB, P1P1, 2)
        .library(P0, &[FOREST, BEAR_CUB, PLAINS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bear), 3);
    assert!(
        s.find_in_graveyard(P0, &ORDEAL_OF_NYLEA).is_some(),
        "sacrificed"
    );
    assert_eq!(s.stack.len(), 1, "the sacrifice trigger");
    let s = resolve_top(&s);
    let lands: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name != "Bear Cub")
        .collect();
    let s = choose(&s, P0, lands);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(plains).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn overrun_pumps_and_gives_trample() {
    // "Creatures you control get +3/+3 and gain trample until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[OVERRUN])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(&s, P0, &OVERRUN, vec![], Payment::tap(&forests)));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.power(elves), Some(1), "only your creatures");
    assert!(!s.has_keyword(elves, Keyword::Trample));
}

#[test]
fn pelakka_wurm_gains_seven_on_entering_and_draws_on_dying() {
    // "Trample. When this creature enters, you gain 7 life. When this
    // creature dies, draw a card."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[PELAKKA_WURM])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &PELAKKA_WURM, vec![], Payment::tap(&forests)));
    let wurm = s.find_on_battlefield(P0, &PELAKKA_WURM).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 27);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(7), Some(7)));
    assert!(s.has_keyword(wurm, Keyword::Trample));

    let s = Scenario::new()
        .battlefield(P0, &[PELAKKA_WURM, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[HEROS_DOWNFALL])
        .library(P0, &[FOREST])
        .build();
    let wurm = s.find_on_battlefield(P0, &PELAKKA_WURM).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(wurm)],
        Payment::tap(&swamps),
    ));
    assert!(s.find_in_graveyard(P0, &PELAKKA_WURM).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
}

#[test]
fn predator_ooze_grows_on_attack_and_when_its_victim_dies() {
    // "Indestructible. Whenever this creature attacks, put a +1/+1 counter on
    // it. Whenever a creature dealt damage by this creature this turn dies,
    // put a +1/+1 counter on this creature."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PREDATOR_OOZE])
        .battlefield(P1, &[MAGNIGOTH_SENTRY])
        .build();
    let ooze = s.find_on_battlefield(P0, &PREDATOR_OOZE).unwrap();
    let sentry = s.find_on_battlefield(P1, &MAGNIGOTH_SENTRY).unwrap();
    assert!(s.has_keyword(ooze, Keyword::Indestructible));
    let s = attack(&s, P0, &[ooze], P1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, ooze), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, sentry, ooze);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // The 2/2 Ooze took 4 damage and survived; the Sentry took 2 and lived.
    assert!(s.find_on_battlefield(P0, &PREDATOR_OOZE).is_some());
    assert_eq!(counters(&s, ooze), 1);

    // A creature it damaged dies later this turn.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PREDATOR_OOZE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ooze = s.find_on_battlefield(P0, &PREDATOR_OOZE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[ooze], P1));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, ooze);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert_eq!(counters(&s, ooze), 2);
    assert_eq!(s.power(ooze), Some(3));
}

#[test]
fn preposterous_proportions_gives_plus_ten_and_vigilance() {
    // "Creatures you control get +10/+10 and gain vigilance until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 7])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PREPOSTEROUS_PROPORTIONS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREPOSTEROUS_PROPORTIONS,
        vec![],
        Payment::tap(&forests),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(12), Some(12)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

#[test]
fn primal_might_pumps_by_x_then_fights() {
    // "Target creature you control gets +X/+X until end of turn. Then it
    // fights up to one target creature you don't control."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[MAGNIGOTH_SENTRY])
        .hand(P0, &[PRIMAL_MIGHT])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sentry = s.find_on_battlefield(P1, &MAGNIGOTH_SENTRY).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PRIMAL_MIGHT,
        vec![Target::Object(bear), Target::Object(sentry)],
        3,
        Payment::tap(&forests),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.object(bear).unwrap().damage, 4);
    assert!(s.find_on_battlefield(P1, &MAGNIGOTH_SENTRY).is_none());
    assert!(s.find_in_graveyard(P1, &MAGNIGOTH_SENTRY).is_some());
}

#[test]
fn primeval_bounty_triggers_on_creature_noncreature_and_landfall() {
    // "Whenever you cast a creature spell, create a 3/3 green Beast creature
    // token. Whenever you cast a noncreature spell, put three +1/+1 counters
    // on target creature you control. Landfall — Whenever a land you control
    // enters, you gain 3 life."
    let s = Scenario::new()
        .battlefield(P0, &[PRIMEVAL_BOUNTY, FOREST, FOREST, FOREST])
        .hand(P0, &[BEAR_CUB, GIANT_GROWTH, FOREST])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests[..2]));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    let beasts = tokens_named(&s, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert_eq!(s.power(beasts[0].id), Some(3));
    assert_eq!(s.toughness(beasts[0].id), Some(3));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::tap(&forests[2..]),
    );
    assert!(pending_trigger_targets(&s));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 3);
    assert_eq!(
        tokens_named(&s, "Beast Token").len(),
        1,
        "no Beast for Giant Growth"
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(8));

    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn quakestrider_ceratops_is_a_12_8() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[QUAKESTRIDER_CERATOPS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUAKESTRIDER_CERATOPS,
        vec![],
        Payment::tap(&forests),
    ));
    let dino = s.find_on_battlefield(P0, &QUAKESTRIDER_CERATOPS).unwrap();
    assert_eq!((s.power(dino), s.toughness(dino)), (Some(12), Some(8)));
    assert!(s.stack.is_empty());
}

#[test]
fn reclamation_sage_may_destroy_an_artifact_or_enchantment() {
    // "When this creature enters, you may destroy target artifact or
    // enchantment."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .hand(P0, &[RECLAMATION_SAGE])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECLAMATION_SAGE,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(pending_trigger_targets(&s));
    // Rule 603.3d: "you may destroy target ..." still needs its target; the
    // choice is made as it resolves.
    let untargeted = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Unchosen],
        },
        &ApplyFlags::NONE,
    );
    assert!(untargeted.is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pacifism)]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P1, &PACIFISM).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
}

#[test]
fn springbloom_druid_trades_a_land_for_two_basics() {
    // "When this creature enters, you may sacrifice a land. If you do, search
    // your library for up to two basic land cards, put them onto the
    // battlefield tapped, then shuffle."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[SPRINGBLOOM_DRUID])
        .library(P0, &[ISLAND, BEAR_CUB, SWAMP])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPRINGBLOOM_DRUID,
        vec![],
        Payment::tap(&forests),
    ));
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Sacrifice { optional: true, .. },
                ..
            })
        ),
        "got {:?}",
        s.pending
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.pending.is_none());
    assert_eq!(declined.player(P0).library.len(), 3);

    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    let island = s.player(P0).library[0];
    let swamp = s.player(P0).library[2];
    let s = choose(&s, P0, vec![island, swamp]);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert!(s.object(island).unwrap().tapped && s.object(swamp).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn surrak_formidable_gives_haste() {
    // "Formidable — At the beginning of combat on your turn, if creatures you
    // control have total power 8 or greater, target creature you control
    // gains haste until end of turn."
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SURRAK_THE_HUNT_CALLER, MAGNIGOTH_SENTRY, FOREST, FOREST],
        )
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Haste));
    let s = advance_until(&s, pending_trigger_targets);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.object(bear).unwrap().is_attacking());

    // Total power 5 isn't enough.
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_THE_HUNT_CALLER])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn sylvan_scavenging_counter_or_raccoon_at_end_step() {
    // "At the beginning of your end step, choose one — Put a +1/+1 counter on
    // target creature you control; or create a 3/3 green Raccoon creature
    // token if you control a creature with power 4 or greater."
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SYLVAN_SCAVENGING, BEAR_CUB, MAGNIGOTH_SENTRY])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let raccoon = resolve_top(&option(&s, P0, 1));
    let raccoons = tokens_named(&raccoon, "Raccoon Token");
    assert_eq!(raccoons.len(), 1);
    assert_eq!(raccoon.power(raccoons[0].id), Some(3));

    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 1);

    // Without a 4-power creature, the Raccoon mode does nothing.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SYLVAN_SCAVENGING, BEAR_CUB])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = resolve_top(&option(&s, P0, 1));
    assert!(tokens_named(&s, "Raccoon Token").is_empty());
}

#[test]
fn thrashing_brontodon_sacrifices_to_destroy_an_enchantment() {
    // "{1}, Sacrifice this creature: Destroy target artifact or enchantment."
    let s = Scenario::new()
        .battlefield(P0, &[THRASHING_BRONTODON, FOREST])
        .attached(P1, &PACIFISM, P0, &THRASHING_BRONTODON)
        .build();
    let dino = s.find_on_battlefield(P0, &THRASHING_BRONTODON).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    assert_eq!((s.power(dino), s.toughness(dino)), (Some(3), Some(4)));
    let s = activate(
        &s,
        P0,
        dino,
        0,
        vec![Target::Object(pacifism)],
        Payment::tap(&[forest]),
    )
    .unwrap();
    assert!(
        s.find_in_graveyard(P0, &THRASHING_BRONTODON).is_some(),
        "cost"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
}

#[test]
fn treetop_snarespinner_puts_counters_at_sorcery_speed() {
    // "Reach. Deathtouch. {2}{G}: Put a +1/+1 counter on target creature you
    // control. Activate only as a sorcery."
    let base = Scenario::new()
        .battlefield(P0, &[TREETOP_SNARESPINNER, BEAR_CUB])
        .battlefield(P0, &[FOREST; 3]);
    let s = base.clone().build();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert!(s.has_keyword(spider, Keyword::Deathtouch));
    let s = activate(
        &s,
        P0,
        spider,
        SNARESPINNER_ABILITY,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bear), 1);

    // Not outside a main phase.
    let s = base.step(Step::BeginningOfCombat).build();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(
        activate(
            &s,
            P0,
            spider,
            SNARESPINNER_ABILITY,
            vec![Target::Object(bear)],
            Payment::tap(&forests)
        )
        .is_err()
    );
}

#[test]
fn venom_connoisseur_alliance_gives_deathtouch_then_to_all() {
    // "Alliance — Whenever another creature you control enters, this creature
    // gains deathtouch until end of turn. If this is the second time this
    // ability has resolved this turn, all creatures you control gain
    // deathtouch until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[VENOM_CONNOISSEUR, FOREST, FOREST, FOREST])
        .hand(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let conn = s.find_on_battlefield(P0, &VENOM_CONNOISSEUR).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(conn, Keyword::Deathtouch));
    assert!(!s.has_keyword(bear, Keyword::Deathtouch));

    let s = resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::tap(&forests[2..]),
    ));
    let s = resolve_top(&s);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(s.has_keyword(elves, Keyword::Deathtouch));
}

/// Venom Connoisseur: only the second resolution this turn grants
/// deathtouch to all; the third is like the first (only it).
#[test]
fn venom_connoisseur_third_resolution_grants_only_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[VENOM_CONNOISSEUR, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[LLANOWAR_ELVES, LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let mut s = s;
    for f in &forests[..2] {
        let elf = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
        s = resolve_top(&resolve_top(
            &cast_from(&s, P0, elf, vec![], Payment::tap(&[*f])).unwrap(),
        ));
    }
    // Twice resolved: every creature has deathtouch until end of turn.
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    assert!(s.has_keyword(elves[0], Keyword::Deathtouch));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[2..]),
    )));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        !s.has_keyword(cub, Keyword::Deathtouch),
        "the third resolution isn't the second"
    );
}

#[test]
fn wary_thespian_surveils_on_entering_and_dying() {
    // "When this creature enters or dies, surveil 1."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[WARY_THESPIAN, HEROS_DOWNFALL])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WARY_THESPIAN,
        vec![],
        Payment::tap(&forests),
    )));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());

    let thespian = s.find_on_battlefield(P0, &WARY_THESPIAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(thespian)],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn wildheart_invoker_gives_plus_five_and_trample() {
    // "{8}: Target creature gets +5/+5 and gains trample until end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[WILDHEART_INVOKER, BEAR_CUB])
        .battlefield(P0, &[FOREST; 8])
        .build();
    let invoker = s.find_on_battlefield(P0, &WILDHEART_INVOKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!((s.power(invoker), s.toughness(invoker)), (Some(4), Some(3)));
    let s = activate(
        &s,
        P0,
        invoker,
        0,
        vec![Target::Object(bear)],
        Payment::tap(&forests),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(7), Some(7)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn wildwood_scourge_enters_with_x_counters_and_grows() {
    // "This creature enters with X +1/+1 counters on it. Whenever one or more
    // +1/+1 counters are put on another non-Hydra creature you control, put a
    // +1/+1 counter on this creature."
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[WILDWOOD_SCOURGE])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WILDWOOD_SCOURGE,
        vec![],
        2,
        Payment::tap(&forests),
    ));
    let hydra = s.find_on_battlefield(P0, &WILDWOOD_SCOURGE).unwrap();
    assert_eq!(counters(&s, hydra), 2);
    assert_eq!(s.power(hydra), Some(2));

    let s = Scenario::new()
        .battlefield(P0, &[WILDWOOD_SCOURGE, TREETOP_SNARESPINNER, BEAR_CUB])
        .battlefield(P0, &[FOREST; 6])
        .counters(P0, &WILDWOOD_SCOURGE, P1P1, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &WILDWOOD_SCOURGE).unwrap();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = activate(
        &s,
        P0,
        spider,
        SNARESPINNER_ABILITY,
        vec![Target::Object(bear)],
        Payment::tap(&forests[..3]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bear), 1);
    assert_eq!(s.stack.len(), 1, "the Scourge triggers");
    let s = resolve_top(&s);
    assert_eq!(counters(&s, hydra), 2);

    // Counters on the Scourge itself don't trigger it.
    let s = activate(
        &s,
        P0,
        spider,
        SNARESPINNER_ABILITY,
        vec![Target::Object(hydra)],
        Payment::tap(&forests[3..]),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(counters(&s, hydra), 3);
    assert!(s.stack.is_empty());
}

/// Elvish Regrower: a battle card is a permanent card (rule 110.4a).
#[test]
fn elvish_regrower_returns_a_battle() {
    let siege = INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE;
    let s = Scenario::new()
        .hand(P0, &[ELVISH_REGROWER])
        .mana(P0, ManaType::Green, 4)
        .graveyard(P0, std::slice::from_ref(&siege))
        .build();
    let card = s.find_in_graveyard(P0, &siege).unwrap();
    let s = play(&s, P0, &ELVISH_REGROWER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(card)]));
    assert!(s.find_in_hand(P0, &siege).is_some());
}

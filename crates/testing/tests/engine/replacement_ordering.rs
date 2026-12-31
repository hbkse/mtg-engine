//! Interaction of replacement and prevention effects (rules 614.5, 614.7,
//! 614.15-16, 615.7, 616.1-2): each effect applies to an event once, they
//! apply one at a time (by default the oldest first; the order a player could
//! choose is listed when it matters and can be redone, see
//! `rules_replacement`), and an effect can become applicable because of
//! another.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::state::ContinuousEffectKind;
use mtg_engine::*;

/// An ad-hoc "Prevent the next 3 damage that would be dealt to target
/// creature this turn" (rule 615.7).
fn shield_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-shield"), "Shield", "{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::Fixed(3))
            .effect(),
    )
}

fn shield_left(s: &GameState) -> Option<u32> {
    s.continuous_effects.iter().find_map(|e| match &e.kind {
        ContinuousEffectKind::PreventionShield(shield) => shield.amount,
        _ => None,
    })
}

fn logged(s: &GameState, text: &str) -> bool {
    s.log.iter().map(|l| l.render()).any(|l| l.contains(text))
}

#[test]
fn two_damage_doublers_each_apply_once() {
    // Rule 614.5's own example: Guttersnipe's 2 damage to the opponent is
    // doubled by Twinflame Tyrant and again by Gratuitous Violence: 8, not
    // 4 and not more.
    let s = Scenario::new()
        .battlefield(P0, &[GUTTERSNIPE, TWINFLAME_TYRANT, GRATUITOUS_VIOLENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    // Guttersnipe's trigger is on top of Giant Growth.
    let next = resolve_top(&s);
    assert_eq!(next.player(P1).life, 12, "2 doubled twice");
    // Both doublers applied to the same event, oldest first (616.1e
    // default).
    assert!(logged(
        &next,
        "applies the effect of Twinflame Tyrant first (default: earliest timestamp; also applicable: Gratuitous Violence)"
    ));
    // Doubling twice is the same in either order: nothing to choose.
    assert!(next.replacement_choices.is_empty());
}

#[test]
fn a_shield_after_a_doubler_prevents_part_of_the_doubled_damage() {
    // Twinflame Tyrant is older than the shield, so by default it applies
    // first: 2 becomes 4, the shield prevents 3 of it, 1 is dealt.
    let s = Scenario::new()
        .battlefield(P0, &[TWINFLAME_TYRANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BURST_LIGHTNING])
        .card_in_hand(P0, shield_spell())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shield = s.find_in_hand_named(P0, "Shield").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shield,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(shield_left(&s), Some(3));
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    assert_eq!(next.object(angel).unwrap().damage, 1);
    assert_eq!(shield_left(&next), None, "the shield is used up (615.7)");
    assert!(logged(
        &next,
        "Player 2 applies the effect of Twinflame Tyrant first"
    ));
    // A shield is used up as it applies, so the order is listed whenever
    // there is a choice (rule 616.1e).
    assert_eq!(next.replacement_choices.len(), 1);
    assert_eq!(next.replacement_choices[0].player, P1);
}

#[test]
fn a_shield_before_a_doubler_prevents_all_of_it_and_the_doubler_does_nothing() {
    // The shield is older than Twinflame Tyrant this time, so by default it
    // applies first: all 2 damage is prevented (the shield keeps 1), and
    // with no damage left to deal the doubler has nothing to modify (614.7).
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TWINFLAME_TYRANT, BURST_LIGHTNING])
        .card_in_hand(P0, shield_spell())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let shield = s.find_in_hand_named(P0, "Shield").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shield,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWINFLAME_TYRANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &TWINFLAME_TYRANT).is_some());
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    assert_eq!(next.object(angel).unwrap().damage, 0);
    assert_eq!(shield_left(&next), Some(1));
    assert!(!logged(&next, "deals double that damage"));
}

#[test]
fn damage_doubled_then_prevented_is_still_all_prevented() {
    // Twinflame Tyrant (older) doubles Burst Lightning's damage to the Bear
    // Cub, then Crystal Barricade prevents all of it.
    let s = Scenario::new()
        .battlefield(P0, &[TWINFLAME_TYRANT])
        .battlefield(P1, &[CRYSTAL_BARRICADE, BEAR_CUB])
        .hand(P0, &[BURST_LIGHTNING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    assert_eq!(next.object(bear).unwrap().damage, 0);
    assert!(logged(
        &next,
        "applies the effect of Twinflame Tyrant first (default: earliest timestamp; also applicable: Crystal Barricade)"
    ));
}

#[test]
fn two_life_gain_replacements_each_add_one() {
    // Rule 614.5: each Angel of Vitality adds 1, once.
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_VITALITY, ANGEL_OF_VITALITY])
        .hand(P0, &[MOMENT_OF_TRIUMPH])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_VITALITY).unwrap();
    let s = cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    assert_eq!(next.player(P0).life, 24, "2 + 1 + 1");
}

#[test]
fn doubling_season_doubles_enters_with_counters_once() {
    // Rules 614.16 / 616.2: Heroes' Bane's "enters with four +1/+1
    // counters" makes Doubling Season applicable; it doubles them once.
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[HEROES_BANE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast(&s, P0, &HEROES_BANE, vec![], Payment::from_pool());

    let next = resolve_top(&s);

    let bane = next.find_on_battlefield(P0, &HEROES_BANE).unwrap();
    assert_eq!(
        next.object(bane)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        8
    );
}

#[test]
fn doubling_season_doubles_a_planeswalkers_starting_loyalty() {
    // Rule 306.5b's "enters with loyalty counters" is a replacement effect
    // that puts counters on it, so Doubling Season applies (614.16).
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &AJANI_CALLER_OF_THE_PRIDE,
        vec![],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    let ajani = next
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    assert_eq!(
        next.object(ajani).unwrap().counter(&CounterKind::Loyalty),
        8
    );
}

/// "If one or more counters would be put on a permanent you control, twice
/// that many are put on it instead": whatever puts them.
fn doubles_all_counters() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-doubler"), "Test Doubler", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::permanent().you_control(),
                None,
                Who::Any,
            ),
            instead: Instead::Double,
        }),
    )
}

/// A game with Doubling Season ("if an effect would put one or more
/// counters") and one with "if one or more counters would be put", each
/// with the counters it should see where `n` are put, not by an effect.
fn either_doubler(n: u32) -> [(Scenario, u32); 2] {
    [
        (Scenario::new().battlefield(P0, &[DOUBLING_SEASON]), n),
        (Scenario::new().permanent(P0, doubles_all_counters()), 2 * n),
    ]
}

/// Rules 614.16 / 606.4: counters put on a permanent to pay a cost aren't
/// put on it by an effect, so "if an effect would put" doesn't see a loyalty
/// ability's cost (Doubling Season's ruling); "would be put" does.
#[test]
fn an_effect_would_put_counters_leaves_a_loyalty_cost_alone() {
    for (scenario, put) in either_doubler(1) {
        let s = scenario
            .battlefield(P0, &[LILIANA_VESS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let vess = s.find_on_battlefield(P0, &LILIANA_VESS).unwrap();
        let loyalty = |s: &GameState| s.object(vess).unwrap().counter(&CounterKind::Loyalty);
        let plus = ability_index(&s, vess, "+1:");
        let targets = vec![Target::Player(P1)];
        let next = activate(&s, P0, vess, plus, targets, Payment::default()).unwrap();
        assert_eq!(loyalty(&next), loyalty(&s) + put);
    }
}

/// Rules 614.16 / 118.1: nor a "put a [kind] counter on this" cost.
#[test]
fn an_effect_would_put_counters_leaves_a_counter_cost_alone() {
    let roots =
        CardDefinition::creature(OracleId::new("test-roots"), "Test Roots", "{0}", &[], 0, 9)
            .with_ability(
                Ability::activated(
                    vec![Cost::PutCounter {
                        counter: CounterKind::MinusOneMinusOne,
                        count: 1,
                    }],
                    vec![],
                    Effect::gain_life(1),
                )
                .with_text("Put a -1/-1 counter on this creature: You gain 1 life."),
            );
    for (scenario, put) in either_doubler(1) {
        let s = scenario.permanent(P0, roots.clone()).build();
        let roots = s.find_on_battlefield_named(P0, "Test Roots").unwrap();
        let next = activate(&s, P0, roots, 0, vec![], Payment::default()).unwrap();
        let roots = next.object(roots).unwrap();
        assert_eq!(roots.counter(&CounterKind::MinusOneMinusOne), put);
    }
}

/// Rules 614.16 / 715.3c / 703.4f: nor the turn-based action that puts a
/// lore counter on each Saga.
#[test]
fn an_effect_would_put_counters_leaves_a_sagas_turn_based_counter_alone() {
    let saga = CardDefinition::saga(OracleId::new("test-saga"), "Test Saga", "{0}").with_ability(
        Ability::chapter(&[1, 2, 3, 4, 5], vec![], Effect::gain_life(1)),
    );
    for (scenario, put) in either_doubler(1) {
        let mut g = Game::from(scenario.permanent(P0, saga.clone()).step(Step::Draw));
        let saga = g.s.find_on_battlefield_named(P0, "Test Saga").unwrap();
        let lore = |s: &GameState| s.object(saga).unwrap().counter(&CounterKind::lore());
        let before = lore(&g.s);
        g.pass();
        g.pass();
        assert_eq!(g.s.turn.step, Step::PrecombatMain);
        assert_eq!(lore(&g.s), before + put);
    }
}

#[test]
fn giadas_counters_are_doubled_by_doubling_season() {
    // Giada: "each other Angel you control enters with an additional +1/+1
    // counter on it for each Angel you already control" (Giada and Serra
    // Angel: 2); Doubling Season then doubles them (616.2).
    let s = Scenario::new()
        .battlefield(P0, &[GIADA_FONT_OF_HOPE, SERRA_ANGEL, DOUBLING_SEASON])
        .hand(P0, &[ANGEL_OF_VITALITY])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast(&s, P0, &ANGEL_OF_VITALITY, vec![], Payment::from_pool());

    let next = resolve_top(&s);

    let angel = next.find_on_battlefield(P0, &ANGEL_OF_VITALITY).unwrap();
    assert_eq!(
        next.object(angel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
}

#[test]
fn a_self_replacement_applies_before_doubling_season() {
    // Rule 614.15 / 616.1a: kicked Rite of Replication's "create five of
    // those tokens instead" is part of the spell's own effect; Doubling
    // Season then doubles the five.
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON, BEAR_CUB])
        .hand(P0, &[RITE_OF_REPLICATION])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &RITE_OF_REPLICATION,
        vec![Target::Object(bear)],
        kicked(&[]),
    );

    let next = resolve_top(&s);

    assert_eq!(next.find_all_on_battlefield(P0, &BEAR_CUB).len(), 11);
}

#[test]
fn a_life_gain_that_cant_happen_isnt_replaced() {
    // Rule 614.17c: with Giant Cindermaw out, the life gain can't happen,
    // so Angel of Vitality's "that much plus 1 instead" has nothing to
    // modify: no life at all.
    let s = Scenario::new()
        .battlefield(P0, &[ANGEL_OF_VITALITY])
        .battlefield(P1, &[GIANT_CINDERMAW])
        .hand(P0, &[MOMENT_OF_TRIUMPH])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_VITALITY).unwrap();
    let s = cast(
        &s,
        P0,
        &MOMENT_OF_TRIUMPH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    assert_eq!(next.player(P0).life, 20);
}

#[test]
fn each_untargeted_creature_gets_its_own_shield() {
    // Rule 615.11: an ad-hoc "Prevent the next 2 damage that would be dealt
    // to each creature you control this turn" shields each Bear Cub
    // separately; 2 damage to one leaves the other's shield whole.
    let barrier = CardDefinition::instant(OracleId::new("test-barrier"), "Barrier", "{W}").spell(
        vec![],
        DamageShield::to(DamageTo::Each(ObjectFilter::creature().you_control()))
            .next(Amount::Fixed(2))
            .effect(),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[BURST_LIGHTNING])
        .card_in_hand(P0, barrier)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let barrier = s.find_in_hand_named(P0, "Barrier").unwrap();
    let s = resolve_top(&cast_from(&s, P0, barrier, vec![], Payment::from_pool()).unwrap());
    let s = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    );

    let next = resolve_top(&s);

    assert_eq!(next.object(bears[0]).unwrap().damage, 0);
    assert_eq!(shield_left(&next), Some(2), "the other bear's shield");
    assert_eq!(next.continuous_effects.len(), 1);
}

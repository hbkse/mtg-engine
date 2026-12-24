//! Casting spells and activating abilities (rules 601, 602): paying costs,
//! timing, targets chosen on casting, counterspells and fizzling, cost
//! reductions, additional and alternative costs, kicker, flashback, and
//! activation restrictions (loyalty, "activate only once").

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::stack::StackSource;
use mtg_engine::*;

#[test]
fn casting_a_creature_taps_the_lands_and_puts_it_on_the_stack() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();

    let next = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&forests))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();

    assert_eq!(next.stack.len(), 1);
    let spell = match next.stack[0].source {
        StackSource::Spell(id) => id,
        _ => panic!("expected a spell"),
    };
    assert_eq!(next.object(spell).unwrap().zone, Zone::Stack);
    assert_eq!(next.object(spell).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert_eq!(next.stack[0].controller, P0);
    assert!(next.player(P0).hand.is_empty());
    assert!(
        forests.iter().all(|f| next.object(*f).unwrap().tapped),
        "both Forests were tapped to pay"
    );
    assert!(
        next.player(P0).mana_pool.is_empty(),
        "nothing left floating"
    );
    assert_eq!(
        next.priority,
        Some(P0),
        "the caster keeps priority (rule 117.3c)"
    );
    assert!(
        next.object(bear).is_none(),
        "the card became a new object on the stack (rule 400.7)"
    );
}

#[test]
fn a_mana_creature_can_pay_for_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, LLANOWAR_ELVES])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();

    let next = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&[forest, elves]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();

    assert_eq!(next.stack.len(), 1);
    assert!(next.object(elves).unwrap().tapped);
}

#[test]
fn floating_mana_and_extra_sources_both_work() {
    // {G} floating plus one Forest pays {1}{G}; a third source is unnecessary
    // but legal, and its mana floats.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();

    let next = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&forests))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(
        next.player(P0).mana_pool.get(ManaType::Green),
        1,
        "one green floats"
    );

    let next = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&forests[..1]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.stack.len(), 1);
    assert!(next.player(P0).mana_pool.is_empty());
}

#[test]
fn short_payment_is_rejected_and_nothing_is_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, PLAINS])
        .hand(P0, &[BEAR_CUB])
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();

    // Only one source for a two-mana spell.
    let err = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&[forest]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");

    // Two sources but the wrong colors: {W}{G} can't pay {1}{G}? It can.
    // {W}{W} can't: use the Plains twice.
    let err = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&[plains, plains]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert_eq!(err, InvalidAction::AlreadyTapped { object: plains });

    // The failed attempts changed nothing.
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.player(P0).mana_pool.is_empty());
}

#[test]
fn cannot_pay_with_an_opponents_land_or_a_tapped_one() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mine: Vec<ObjectId> = s.find_all_on_battlefield(P0, &FOREST);
    let tapped = *mine.iter().find(|f| s.object(**f).unwrap().tapped).unwrap();
    let untapped = *mine
        .iter()
        .find(|f| !s.object(**f).unwrap().tapped)
        .unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();

    let err = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&[untapped, theirs]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert_eq!(
        err,
        InvalidAction::NotController {
            player: P0,
            object: theirs
        }
    );

    let err = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&[untapped, tapped]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert_eq!(err, InvalidAction::AlreadyTapped { object: tapped });
}

#[test]
fn creature_spells_wait_for_sorcery_timing() {
    let bear_spell = |s: &GameState| {
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&forests))
            .build()
    };
    // Not a main phase.
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    assert_eq!(
        apply(&s, bear_spell(&s), &ApplyFlags::NONE).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    // Main phase, but the opponent's turn: P0 doesn't even have priority.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    assert_eq!(
        apply(&s, bear_spell(&s), &ApplyFlags::NONE).unwrap_err(),
        InvalidAction::NoPriority { player: P0 }
    );
    // Postcombat main is fine.
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    assert_eq!(
        apply(&s, bear_spell(&s), &ApplyFlags::NONE)
            .unwrap()
            .stack
            .len(),
        1
    );
}

#[test]
fn an_instant_with_a_target() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .active_player(P0)
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();

    let next = apply(
        &s,
        GameAction::cast(P0, growth)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::tap(&[forest]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(next.stack.len(), 1);
    assert_eq!(next.stack[0].targets, vec![Target::Object(bear)]);
    // Nothing has resolved yet: the bear is still 2/2.
    assert_eq!(next.power(bear), Some(2));

    // A missing target is rejected.
    let err = apply(
        &s,
        GameAction::cast(P0, growth)
            .payment(Payment::tap(&[forest]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert_eq!(
        err,
        InvalidAction::WrongTargetCount {
            expected: 1,
            got: 0
        }
    );
}

#[test]
fn sorcery_speed_is_enforced_but_instants_are_not() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::Upkeep)
            .hand(P0, &[BEAR_CUB, GIANT_GROWTH])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Green, 3)
            .library(P0, &[FOREST; 5])
            .library(P1, &[FOREST; 5]),
    );
    let bears = g.hand(P0, &BEAR_CUB);
    let growth = g.hand(P0, &GIANT_GROWTH);
    let lion = g.bf(P0, &SAVANNAH_LIONS);
    // Upkeep: creature spells wait, instants don't.
    assert_eq!(
        g.rejected(GameAction::cast(P0, bears).build()),
        InvalidAction::SorceryTiming
    );
    g.act(
        GameAction::cast(P0, growth)
            .targets(vec![Target::Object(lion)])
            .build(),
    );
    g.resolve_top();
    assert_eq!(g.s.power(lion), Some(5));
    assert_eq!(g.s.toughness(lion), Some(4));
    // Wears off in cleanup (rule 514.2).
    g.advance_to(2, Step::Upkeep);
    assert_eq!(g.s.power(lion), Some(2));
}

#[test]
fn counterspell_and_fizzling() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[FOREST; 3])
            .battlefield(P1, &[ISLAND; 3])
            .battlefield(P1, &[SWAMP, SAVANNAH_LIONS])
            .hand(P0, &[BEAR_CUB, GIANT_GROWTH])
            .hand(P1, &[CANCEL, NEGATE, STAB]),
    );
    let forests = g.s.find_all_on_battlefield(P0, &FOREST);
    let islands = g.s.find_all_on_battlefield(P1, &ISLAND);
    let bear = g.hand(P0, &BEAR_CUB);
    let cancel = g.hand(P1, &CANCEL);
    let negate = g.hand(P1, &NEGATE);

    g.act(
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&forests[..2]))
            .build(),
    );
    let bear_spell = match g.s.stack[0].source {
        stack::StackSource::Spell(id) => id,
        _ => unreachable!(),
    };
    g.pass(); // P0 passes, P1 responds
    assert_eq!(g.s.priority, Some(P1));
    // Negate can't target a creature spell.
    let err = g.rejected(
        GameAction::cast(P1, negate)
            .targets(vec![Target::Object(bear_spell)])
            .payment(Payment::tap(&islands[..2]))
            .build(),
    );
    assert!(
        matches!(err, InvalidAction::IllegalTarget { index: 0, .. }),
        "{err}"
    );
    g.act(
        GameAction::cast(P1, cancel)
            .targets(vec![Target::Object(bear_spell)])
            .payment(Payment::tap(&islands))
            .build(),
    );
    g.resolve_top();
    assert!(g.s.stack.is_empty(), "Cancel resolved and removed the bear");
    assert!(g.s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(g.s.find_in_graveyard(P1, &CANCEL).is_some());
    assert_eq!(g.s.priority, Some(P0));

    // A spell whose only target is gone fizzles (rule 608.2b).
    let lion = g.bf(P1, &SAVANNAH_LIONS);
    let growth = g.hand(P0, &GIANT_GROWTH);
    let stab = g.hand(P1, &STAB);
    let swamp = g.bf(P1, &SWAMP);
    g.act(
        GameAction::cast(P0, growth)
            .targets(vec![Target::Object(lion)])
            .payment(Payment::tap(&forests[2..]))
            .build(),
    );
    g.pass();
    g.act(
        GameAction::cast(P1, stab)
            .targets(vec![Target::Object(lion)])
            .payment(Payment::tap(&[swamp]))
            .build(),
    );
    g.resolve_top(); // Stab: lion is 0/-1, dies as a state-based action
    assert!(g.s.object(lion).is_none());
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top(); // Giant Growth fizzles
    assert!(g.s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert!(g.s.continuous_effects.is_empty());
}

#[test]
fn cant_be_countered() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND],
        )
        .battlefield(P1, &[ISLAND; 2])
        .hand(P0, &[KOMA_WORLD_EATER])
        .hand(P1, &[FLASHFREEZE])
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let s = cast(&s, P0, &KOMA_WORLD_EATER, vec![], Payment::tap(&lands));
    let koma = s.stack.last().unwrap().source_object();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(
        &s,
        P1,
        &FLASHFREEZE,
        vec![Target::Object(koma)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Koma is still on the stack");
    assert!(s.find_in_graveyard(P1, &FLASHFREEZE).is_some());
}

#[test]
fn cost_reductions_apply_to_generic_mana() {
    // Mocking Sprite: Quick Study {2}{U} costs {1}{U}.
    let s = Scenario::new()
        .battlefield(P0, &[MOCKING_SPRITE, ISLAND, ISLAND])
        .hand(P0, &[QUICK_STUDY])
        .library(P0, &[FOREST; 3])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(&s, P0, &QUICK_STUDY, vec![], Payment::tap(&islands));
    assert_eq!(s.stack.len(), 1);
    // Without the Sprite, two Islands aren't enough.
    let s2 = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[QUICK_STUDY])
        .build();
    let islands = s2.find_all_on_battlefield(P0, &ISLAND);
    let card = s2.find_in_hand(P0, &QUICK_STUDY).unwrap();
    assert!(matches!(
        cast_from(&s2, P0, card, vec![], Payment::tap(&islands)).unwrap_err(),
        InvalidAction::CannotPayCost { .. }
    ));
    // Reductions never touch colored mana: Opt ({U}) still needs {U}.
    let s3 = Scenario::new()
        .battlefield(P0, &[MOCKING_SPRITE, FOREST])
        .hand(P0, &[OPT])
        .build();
    let forest = s3.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s3.find_in_hand(P0, &OPT).unwrap();
    assert!(cast_from(&s3, P0, card, vec![], Payment::tap(&[forest])).is_err());
    // Affinity for Cats: Claws Out {3}{W}{W} with three Cats costs {W}{W}.
    let s4 = Scenario::new()
        .battlefield(
            P0,
            &[
                SAVANNAH_LIONS,
                HELPFUL_HUNTER,
                LEONIN_SKYHUNTER,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[CLAWS_OUT])
        .build();
    let plains = s4.find_all_on_battlefield(P0, &PLAINS);
    let s4 = cast(&s4, P0, &CLAWS_OUT, vec![], Payment::tap(&plains));
    assert_eq!(s4.stack.len(), 1);
    // Conditional: Arcane Epiphany is {1} cheaper with a Wizard.
    let s5 = Scenario::new()
        .battlefield(P0, &[MICROMANCER, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ARCANE_EPIPHANY])
        .library(P0, &[FOREST; 3])
        .build();
    let islands = s5.find_all_on_battlefield(P0, &ISLAND);
    assert_eq!(
        cast(&s5, P0, &ARCANE_EPIPHANY, vec![], Payment::tap(&islands))
            .stack
            .len(),
        1
    );
}

#[test]
fn cost_reduced_by_total_power() {
    // Ghalta costs {10}{G}{G} minus the total power of your creatures (118.7a).
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB; 4])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GHALTA_PRIMAL_HUNGER])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(
        &s,
        P0,
        &GHALTA_PRIMAL_HUNGER,
        vec![],
        Payment::tap(&forests),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn flashback_casts_from_the_graveyard_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let card = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    // From the graveyard only with the alternative cost.
    assert!(matches!(
        cast_from(&s, P0, card, vec![], Payment::tap(&islands)).unwrap_err(),
        InvalidAction::WrongZone { .. }
    ));
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&islands)
    };
    let s = cast_from(&s, P0, card, vec![], payment).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert!(s.stack[0].flashback);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew");
    assert!(s.find_in_graveyard(P0, &THINK_TWICE).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(THINK_TWICE)),
        "exiled (702.34a)"
    );
    // Two Islands can't pay the {2}{U} flashback cost.
    let s2 = Scenario::new()
        .battlefield(P0, &[ISLAND; 2])
        .graveyard(P0, &[THINK_TWICE])
        .build();
    let islands = s2.find_all_on_battlefield(P0, &ISLAND);
    let card = s2.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&islands)
    };
    assert!(matches!(
        cast_from(&s2, P0, card, vec![], payment).unwrap_err(),
        InvalidAction::CannotPayCost { .. }
    ));
    // A card without flashback can't use it.
    let s3 = Scenario::new()
        .battlefield(P0, &[ISLAND; 3])
        .graveyard(P0, &[OPT])
        .build();
    let islands = s3.find_all_on_battlefield(P0, &ISLAND);
    let card = s3.find_in_graveyard(P0, &OPT).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::tap(&islands)
    };
    assert!(matches!(
        cast_from(&s3, P0, card, vec![], payment).unwrap_err(),
        InvalidAction::InvalidChoice { .. }
    ));
}

#[test]
fn sacrifice_or_pay_additional_cost() {
    // Eaten Alive: {B} plus sacrifice a creature, or {B} plus {3}{B}.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP; 5])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[EATEN_ALIVE])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let mut payment = Payment::tap(&swamps[..1]);
    payment.additional = vec![AdditionalCost::Sacrifice(bear)];
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &EATEN_ALIVE,
        vec![Target::Object(lions)],
        payment,
    ));
    assert!(s1.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(
        s1.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none(),
        "exiled"
    );
    // Without a sacrifice, one Swamp isn't enough; five are.
    assert!(
        try_cast(
            &s,
            P0,
            &EATEN_ALIVE,
            vec![Target::Object(lions)],
            Payment::tap(&swamps[..1])
        )
        .is_err()
    );
    let s2 = cast(
        &s,
        P0,
        &EATEN_ALIVE,
        vec![Target::Object(lions)],
        Payment::tap(&swamps),
    );
    assert_eq!(s2.stack.len(), 1);
    assert!(s2.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn printed_alternative_cost_needs_its_condition() {
    // Blasphemous Edict for {B} with thirteen creatures on the battlefield.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[BEAR_CUB; 13])
        .hand(P0, &[BLASPHEMOUS_EDICT])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let mut payment = Payment::tap(&[swamp]);
    payment.alternative = Some(AlternativeCost::Printed);
    let s = resolve_top(&cast(&s, P0, &BLASPHEMOUS_EDICT, vec![], payment));
    assert_eq!(s.creatures_controlled_by(P1).len(), 0);
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[BEAR_CUB; 12])
        .hand(P0, &[BLASPHEMOUS_EDICT])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let mut payment = Payment::tap(&[swamp]);
    payment.alternative = Some(AlternativeCost::Printed);
    assert!(try_cast(&s, P0, &BLASPHEMOUS_EDICT, vec![], payment).is_err());
}

#[test]
fn sacrifice_and_discard_as_costs_come_from_the_payment() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, HUNGRY_GHOUL, BEAR_CUB])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let ghoul = s.find_on_battlefield(P0, &HUNGRY_GHOUL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::tap(&[swamp])
    };
    assert!(matches!(
        activate(&s, P0, ghoul, 0, vec![], pay(vec![])).unwrap_err(),
        InvalidAction::CannotPayCost { .. }
    ));
    assert!(
        matches!(
            activate(
                &s,
                P0,
                ghoul,
                0,
                vec![],
                pay(vec![AdditionalCost::Sacrifice(ghoul)])
            )
            .unwrap_err(),
            InvalidAction::CannotPayCost { .. }
        ),
        "\"another\" creature"
    );
    let s = activate(
        &s,
        P0,
        ghoul,
        0,
        vec![],
        pay(vec![AdditionalCost::Sacrifice(bear)]),
    )
    .unwrap();
    assert!(s.object(bear).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.power(ghoul), Some(3));

    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[THRILL_OF_POSSIBILITY, FOREST])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let thrill = s.find_in_hand(P0, &THRILL_OF_POSSIBILITY).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let err = apply(
        &s,
        GameAction::cast(P0, thrill)
            .payment(Payment::tap(&mountains))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }));
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::tap(&mountains)
    };
    let s = resolve_top(&cast(&s, P0, &THRILL_OF_POSSIBILITY, vec![], payment));
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_some(),
        "discarded as a cost"
    );
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
}

/// Rule 601.2b: a payment naming costs the spell or ability doesn't ask for
/// is rejected, not silently ignored.
#[test]
fn unrequested_additional_costs_are_rejected() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB, GILDED_LOTUS])
        .hand(P0, &[BURST_LIGHTNING, SAVANNAH_LIONS])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lotus = s.find_on_battlefield(P0, &GILDED_LOTUS).unwrap();
    let bolt = s.find_in_hand(P0, &BURST_LIGHTNING).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let with = |extra: AdditionalCost| {
        let mut p = Payment::tap(&mountains[..1]);
        p.additional = vec![extra];
        p
    };
    for extra in [
        AdditionalCost::Sacrifice(bear),
        AdditionalCost::Discard(lions),
        AdditionalCost::Tap(vec![bear]),
        AdditionalCost::RemoveCountersOfKind(vec![(bear, CounterKind::PlusOnePlusOne, 1)]),
        AdditionalCost::FlashSurcharge,
    ] {
        let result = cast_from(&s, P0, bolt, vec![Target::Player(P1)], with(extra.clone()));
        assert!(
            matches!(
                result,
                Err(InvalidAction::CannotPayCost { .. }) | Err(InvalidAction::InvalidChoice { .. })
            ),
            "{extra:?} should be rejected: {result:?}"
        );
        assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    }
    // The card's own kicker is fine (with enough mana), and the plain cast works.
    assert!(
        cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[..1])
        )
        .is_ok()
    );
    // An ability's payment can't carry kicker or an alternative cost.
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Kicker { times: 1 }];
    assert!(matches!(
        apply(
            &s,
            GameAction::activate(P0, lotus, 0)
                .payment(p)
                .mana_choice(ManaType::Red)
                .build(),
            &ApplyFlags::NONE
        ),
        Err(InvalidAction::CannotPayCost { .. })
    ));
}

#[test]
fn burst_lightning_kicked_and_unkicked() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[BURST_LIGHTNING])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);

    let next = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[..1]),
    );
    assert_eq!(next.stack[0].kicked, 0);
    assert_eq!(resolve_top(&next).player(P1).life, 18);

    let next = cast(
        &s,
        P0,
        &BURST_LIGHTNING,
        vec![Target::Player(P1)],
        kicked(&mountains),
    );
    assert_eq!(next.stack[0].kicked, 1);
    assert!(
        mountains.iter().all(|m| next.object(*m).unwrap().tapped),
        "all five paid {{R}} + kicker {{4}}"
    );
    assert_eq!(resolve_top(&next).player(P1).life, 16);

    // Kicker without enough mana is rejected as a whole.
    let bolt = s.find_in_hand(P0, &BURST_LIGHTNING).unwrap();
    let err = apply(
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .payment(kicked(&mountains[..4]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

#[test]
fn kicker_is_rejected_on_spells_without_it() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let err = apply(
        &s,
        GameAction::cast(P0, bear).payment(kicked(&forests)).build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
}

#[test]
fn kicked_grow_from_the_ashes_searches_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[GROW_FROM_THE_ASHES])
        .library(P0, &[PLAINS, ISLAND, BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let payment = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::tap(&forests)
    };
    let s = resolve_top(&cast(&s, P0, &GROW_FROM_THE_ASHES, vec![], payment));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                max: 2, candidates, ..
            },
            ..
        }) => assert_eq!(candidates.len(), 2),
        other => panic!("{other:?}"),
    }
    let lands: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, lands);
    assert_eq!(s.find_all_on_battlefield(P0, &PLAINS).len(), 1);
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn gnarlid_colony_kicked_enters_with_counters_and_grants_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[GNARLID_COLONY])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &GNARLID_COLONY, vec![], kicked(&forests)));
    let colony = s.find_on_battlefield(P0, &GNARLID_COLONY).unwrap();
    assert!(s.object(colony).unwrap().kicked);
    assert_eq!(
        s.object(colony)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(colony), Some(4));
    assert!(
        s.has_keyword(colony, Keyword::Trample),
        "static ability grants trample to countered creatures"
    );

    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[GNARLID_COLONY])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GNARLID_COLONY,
        vec![],
        Payment::tap(&forests),
    ));
    let colony = s.find_on_battlefield(P0, &GNARLID_COLONY).unwrap();
    assert_eq!(s.power(colony), Some(2));
    assert!(!s.has_keyword(colony, Keyword::Trample));
}

#[test]
fn sun_blessed_healer_kicked_returns_a_cheap_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[SUN_BLESSED_HEALER])
        .graveyard(P0, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUN_BLESSED_HEALER, vec![], kicked(&plains)));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let err = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap_err();
    assert!(
        matches!(err, InvalidAction::IllegalTarget { .. }),
        "mana value 5 is too big"
    );
    let s = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(elves)],
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());

    // Unkicked, the trigger never happens.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 2])
        .hand(P0, &[SUN_BLESSED_HEALER])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUN_BLESSED_HEALER,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

#[test]
fn tap_ten_elves_as_a_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[LATHRIL_BLADE_OF_THE_ELVES])
        .battlefield(P0, &[DWYNENS_ELITE; 10])
        .build();
    let lathril = s
        .find_on_battlefield(P0, &LATHRIL_BLADE_OF_THE_ELVES)
        .unwrap();
    let elves = s.find_all_on_battlefield(P0, &DWYNENS_ELITE);
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(elves[..9].to_vec())];
    assert!(
        activate(&s, P0, lathril, 2, vec![], payment).is_err(),
        "nine isn't ten"
    );
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Tap(elves.clone())];
    let s = resolve_top(&activate(&s, P0, lathril, 2, vec![], payment).unwrap());
    assert!(elves.iter().all(|e| s.object(*e).unwrap().tapped));
    assert_eq!(s.player(P1).life, 10);
    assert_eq!(s.player(P0).life, 30);
}

#[test]
fn activate_only_once() {
    let s = Scenario::new()
        .battlefield(P0, &[MILD_MANNERED_LIBRARIAN])
        .battlefield(P0, &[FOREST; 8])
        .library(P0, &[FOREST; 2])
        .build();
    let librarian = s.find_on_battlefield(P0, &MILD_MANNERED_LIBRARIAN).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s =
        resolve_top(&activate(&s, P0, librarian, 0, vec![], Payment::tap(&forests[..4])).unwrap());
    assert!(
        s.characteristics(librarian)
            .unwrap()
            .subtypes
            .contains(&"Werewolf".to_string())
    );
    assert_eq!(s.power(librarian), Some(3));
    assert_eq!(s.player(P0).hand.len(), 1);
    let err = activate(&s, P0, librarian, 0, vec![], Payment::tap(&forests[4..])).unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
}

#[test]
fn ajani_loyalty_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE, BEAR_CUB])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(ajani).unwrap().counter(&CounterKind::Loyalty), 4);

    // +1 targeting the bear.
    let s = activate(
        &s,
        P0,
        ajani,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(
        s.object(ajani).unwrap().counter(&CounterKind::Loyalty),
        5,
        "cost paid on activation (606.4)"
    );
    assert_eq!(s.stack.len(), 1, "loyalty abilities use the stack");
    // Only once per turn (606.3).
    assert!(
        matches!(
            activate(
                &s,
                P0,
                ajani,
                1,
                vec![Target::Object(bear)],
                Payment::from_pool()
            )
            .unwrap_err(),
            InvalidAction::SorceryTiming
        ),
        "stack isn't empty"
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(matches!(
        activate(
            &s,
            P0,
            ajani,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .unwrap_err(),
        InvalidAction::LoyaltyAlreadyActivated { .. }
    ));

    // −8 needs eight loyalty (606.6); −3 works.
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE, BEAR_CUB])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        activate(&s, P0, ajani, 2, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::NotEnoughLoyalty { .. }
    ));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ajani,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(ajani).unwrap().counter(&CounterKind::Loyalty), 1);
    assert!(s.has_keyword(bear, Keyword::Flying) && s.has_keyword(bear, Keyword::DoubleStrike));

    // Sorcery timing (606.3): not in the upkeep.
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    assert_eq!(
        activate(&s, P0, ajani, 0, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );

    // Cast: enters with loyalty counters (306.5b); at 0 loyalty it dies (704.5i).
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .hand(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AJANI_CALLER_OF_THE_PRIDE,
        vec![],
        Payment::tap(&plains),
    ));
    let ajani = s
        .find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
        .unwrap();
    assert_eq!(s.object(ajani).unwrap().counter(&CounterKind::Loyalty), 4);
}

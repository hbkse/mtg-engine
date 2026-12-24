//! Filters judged against an object as it last existed (rule 603.10a) or
//! against a spell's card (cost reductions) must check the same
//! characteristics as filters on objects as they are now.

use crate::cards::ids::*;
use crate::common::{
    P1, activate, attack, cast_from, discard_for_life, discarder, resolve_top, sacrificing,
};
use mtg_engine::*;

const P0: PlayerId = PlayerId(0);

#[test]
fn a_changeling_dying_triggers_whenever_a_vampire_you_control_dies() {
    // Rule 702.73a: Taurean Mauler (changeling) is a Vampire, so Kalastria
    // Highborn's "another Vampire you control dies" sees it die.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SWAMP, HUNGRY_GHOUL, KALASTRIA_HIGHBORN, TAUREAN_MAULER],
        )
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let ghoul = s.find_on_battlefield(P0, &HUNGRY_GHOUL).unwrap();
    let mauler = s.find_on_battlefield(P0, &TAUREAN_MAULER).unwrap();

    let next = apply(
        &s,
        GameAction::activate(P0, ghoul, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(mauler)],
                ..Payment::tap(&[swamp])
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();

    assert!(next.find_in_graveyard(P0, &TAUREAN_MAULER).is_some());
    assert!(
        matches!(next.pending, Some(Decision::TriggerTargets { .. })),
        "Kalastria Highborn triggered and wants a target player, got {:?}",
        next.pending
    );
}

#[test]
fn a_cost_reduction_for_either_of_two_subtypes_ignores_other_spells() {
    // Ballyrush Banneret reduces only Kithkin and Soldier spells: Bear Cub
    // ({1}{G}) still costs two mana.
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, BALLYRUSH_BANNERET])
        .hand(P0, &[BEAR_CUB])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();

    let err = apply(
        &s,
        GameAction::cast(P0, bear)
            .payment(Payment::tap(&[forest]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap_err();

    assert!(
        matches!(err, InvalidAction::CannotPayCost { .. }),
        "got {err:?}"
    );
}

#[test]
fn a_changeling_is_never_non_angel() {
    // Rule 702.73a: Valkyrie's Call returns "nontoken, non-Angel" creatures
    // that die; Taurean Mauler is an Angel, so it stays in the graveyard.
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, HUNGRY_GHOUL, VALKYRIES_CALL, TAUREAN_MAULER])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let ghoul = s.find_on_battlefield(P0, &HUNGRY_GHOUL).unwrap();
    let mauler = s.find_on_battlefield(P0, &TAUREAN_MAULER).unwrap();
    let next = apply(
        &s,
        GameAction::activate(P0, ghoul, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(mauler)],
                ..Payment::tap(&[swamp])
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(next.find_in_graveyard(P0, &TAUREAN_MAULER).is_some());
    assert!(next.pending.is_none(), "{:?}", next.pending);
    assert_eq!(
        next.stack.len(),
        1,
        "only Hungry Ghoul's ability, no Valkyrie's Call trigger"
    );
}

/// Sacrifices `victim` to Hungry Ghoul and returns the number of objects
/// on the stack afterwards (the Ghoul's ability plus any triggers).
fn stack_after_sacrificing(s: &GameState, victim: &OracleId) -> usize {
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let ghoul = s.find_on_battlefield(P0, &HUNGRY_GHOUL).unwrap();
    let victim = s.find_on_battlefield(P0, victim).unwrap();
    let next = apply(
        s,
        GameAction::activate(P0, ghoul, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::tap(&[swamp])
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(next.pending.is_none(), "{:?}", next.pending);
    next.stack.len()
}

#[test]
fn a_dies_trigger_judges_status_as_the_permanent_last_existed() {
    // Rule 608.2h / 603.10a: "whenever a tapped creature dies" looks at
    // whether the creature was tapped as it last existed on the
    // battlefield.
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-tapped-deaths"),
        "Test Tapped Deaths",
        "{B}",
    )
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().tapped(true)),
        vec![],
        Effect::gain_life(1),
    ));
    let base = Scenario::new()
        .battlefield(P0, &[SWAMP, HUNGRY_GHOUL, BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .permanent(P0, watcher);
    let s = base.build();
    assert_eq!(
        stack_after_sacrificing(&s, &BEAR_CUB),
        1,
        "untapped: no trigger"
    );
    assert_eq!(
        stack_after_sacrificing(&s, &SAVANNAH_LIONS),
        2,
        "tapped: triggers"
    );
}

#[test]
fn a_dies_trigger_judges_power_as_the_permanent_last_existed() {
    // Rule 603.10a: "whenever a creature with power 2 or less dies" looks
    // at its power as it last existed, counters included: Bear Cub with a
    // +1/+1 counter was a 3/3.
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-small-deaths"),
        "Test Small Deaths",
        "{B}",
    )
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().max_power(2)),
        vec![],
        Effect::gain_life(1),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, HUNGRY_GHOUL, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .permanent(P0, watcher)
        .build();
    assert_eq!(
        stack_after_sacrificing(&s, &BEAR_CUB),
        1,
        "a 3/3: no trigger"
    );
    assert_eq!(
        stack_after_sacrificing(&s, &SAVANNAH_LIONS),
        2,
        "a 2/1: triggers"
    );
}

#[test]
fn sharing_a_type_with_the_sacrificed_creature_is_judged_as_it_last_existed() {
    // Rule 608.2h: Amoeboid Changeling gave Goblin Piker every creature
    // type, so Endemic Plague finds Hill Giant sharing one with it, though
    // the card in the graveyard is only a Goblin Warrior.
    let destroyed = |animate: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_PIKER, AMOEBOID_CHANGELING])
            .battlefield(PlayerId(1), &[HILL_GIANT])
            .hand(P0, &[ENDEMIC_PLAGUE])
            .mana(P0, ManaType::Black, 4)
            .build();
        let piker = s.find_on_battlefield(P0, &GOBLIN_PIKER).unwrap();
        let changeling = s.find_on_battlefield(P0, &AMOEBOID_CHANGELING).unwrap();
        let s = if animate {
            let gain = GameAction::activate(P0, changeling, 1)
                .targets(vec![Target::Object(piker)])
                .build();
            resolve_top(&apply(&s, gain, &ApplyFlags::NONE).unwrap())
        } else {
            s
        };
        let plague = s.find_in_hand(P0, &ENDEMIC_PLAGUE).unwrap();
        let cast = GameAction::cast(P0, plague)
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(piker)],
                ..Payment::from_pool()
            })
            .build();
        let s = resolve_top(&apply(&s, cast, &ApplyFlags::NONE).unwrap());
        s.find_on_battlefield(PlayerId(1), &HILL_GIANT).is_none()
    };
    assert!(destroyed(true));
    assert!(!destroyed(false));
}

/// "As an additional cost to cast this spell, reveal a card from your hand.
/// You gain life equal to the revealed card's mana value."
fn reveal_for_life() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-reveal-for-life"), "Test Reveal", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::RevealFromHand(
            ObjectFilter::card_in_hand(),
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            },
        )
}

/// Rule 608.2h: a card revealed for a cost that has left the hand since is
/// judged as it last existed there. Rules 402.3 / 701.20a: the opponent is
/// told what it was only since they saw it.
#[test]
fn a_revealed_card_that_left_the_hand_is_judged_as_it_was_there() {
    let s = Scenario::new()
        .card_in_hand(P0, reveal_for_life())
        .hand(P0, &[HILL_GIANT, SERRA_ANGEL])
        .permanent(P0, discarder())
        .build();
    let spell = s.find_in_hand_named(P0, "Test Reveal").unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Reveal(giant)],
        ..Payment::default()
    };
    let s = cast_from(&s, P0, spell, vec![], payment).unwrap();
    let s = discard_for_life(&discard_for_life(&s, giant), angel);
    let seen = |viewer: PlayerId, id| {
        let view = s.view_for(viewer);
        view.last_known.get(&id).unwrap().card.name.clone()
    };
    assert_eq!(seen(P1, giant), "Hill Giant", "it was revealed");
    assert_ne!(seen(P1, angel), "Serra Angel", "it wasn't");
    assert_eq!(seen(P0, angel), "Serra Angel");
    assert_eq!(resolve_top(&s).player(P0).life, 20 + 2 + 4);
}

/// "As an additional cost to cast this spell, sacrifice a creature. You gain
/// life equal to [`what`] of the sacrificed creature."
fn sacrifice_for_life(what: Aggregate) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-offering"), "Test Offering", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what,
                },
            },
        )
}

/// Rule 608.2h: a number over what was sacrificed for a cost reads each as
/// it last existed on the battlefield: a token's mana value though the token
/// is gone (111.7), a creature's power with its counters.
#[test]
fn a_total_over_what_was_sacrificed_reads_it_as_it_last_existed() {
    let gained = |what: Aggregate, token: bool| {
        let mut s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
            .card_in_hand(P0, sacrifice_for_life(what))
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let card = &mut s.object_mut(giant).unwrap().card;
        std::sync::Arc::make_mut(card).is_token = token;
        let spell = s.find_in_hand_named(P0, "Test Offering").unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(giant)],
            ..Payment::default()
        };
        resolve_top(&cast_from(&s, P0, spell, vec![], payment).unwrap())
            .player(P0)
            .life
            - 20
    };
    for token in [false, true] {
        assert_eq!(gained(Aggregate::TotalManaValue, token), 4);
        assert_eq!(gained(Aggregate::GreatestManaValue, token), 4);
        assert_eq!(gained(Aggregate::TotalPower, token), 5);
        assert_eq!(gained(Aggregate::GreatestPower, token), 5);
        assert_eq!(gained(Aggregate::TotalToughness, token), 5);
        let counters = Aggregate::TotalCounters(CounterKind::PlusOnePlusOne);
        assert_eq!(gained(counters, token), 2);
    }
}

/// Rule 608.2h: "the greatest power among them" of attackers that have left
/// is their power as they last existed.
#[test]
fn the_greatest_power_among_attackers_that_died_is_as_they_last_existed() {
    let captain = CardDefinition::enchantment(OracleId::new("test-drums"), "Test Drums", "{0}")
        .with_ability(Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().you_control()),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::named("them"),
                    what: Aggregate::GreatestPower,
                },
            },
        ));
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS, FOREST])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .permanent(P0, captain)
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("test-altar"), "Test Altar", "{0}")
                .with_ability(Ability::activated(
                    vec![Cost::SacrificeMatching(ObjectFilter::creature())],
                    vec![],
                    Effect::seq(vec![]),
                )),
        )
        .step(Step::DeclareAttackers)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[giant, lions], P1);
    assert_eq!(resolve_top(&s).player(P0).life, 24);
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let s = resolve_top(&activate(&s, P0, altar, 0, vec![], sacrificing(giant)).unwrap());
    assert_eq!(resolve_top(&s).player(P0).life, 24);
}

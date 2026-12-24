//! Scavenge (rule 702.97a): "[Cost], Exile this card from your graveyard:
//! Put a number of +1/+1 counters equal to the power of the card you
//! exiled on target creature. Activate only as a sorcery." Printed or
//! granted with a cost equal to the card's mana cost (613.1f).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 3/2 creature card with "Scavenge {1}{G}".
fn scavenger() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-scavenger"),
        "Scavenger",
        "{3}{G}",
        &["Ooze"],
        3,
        2,
    )
    .with_ability(Ability::scavenge("{1}{G}"))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Rule 702.97a: exiled from the graveyard as a cost, it puts counters
/// equal to its power on the target creature.
#[test]
fn rule_702_97a_scavenge_puts_counters_equal_to_its_power() {
    let s = Scenario::new()
        .card_in_graveyard(P0, scavenger())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_graveyard_named(P0, "Scavenger").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Scavenge");
    let s = activate(
        &s,
        P0,
        card,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard_named(P0, "Scavenger").is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.card.name == "Scavenger")),
        "exiled as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bears), 3);
}

/// Rule 702.97a: "activate only as a sorcery".
#[test]
fn rule_702_97a_scavenge_only_as_a_sorcery() {
    let s = Scenario::new()
        .card_in_graveyard(P0, scavenger())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[], P1);
    let s = advance_until(&s, |s| {
        s.priority == Some(P0) && s.turn.step != Step::PrecombatMain
    });
    let card = s.find_in_graveyard_named(P0, "Scavenger").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, card, "Scavenge");
    assert!(
        activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rule 613.1f: "each creature card in your graveyard has scavenge; the
/// scavenge cost is equal to its mana cost": Grizzly Bears' is {1}{G}.
#[test]
fn rule_702_97a_granted_scavenge_costs_its_mana_cost() {
    let granter = CardDefinition::enchantment(OracleId::new("test-granter"), "Granter", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
            ability: Box::new(Ability::scavenge_equal_to_mana_cost()),
        }));
    let s = Scenario::new()
        .permanent(P0, granter)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let i = ability_index(&s, card, "Scavenge");
    assert!(
        activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(elves)],
            Payment::from_pool()
        )
        .is_err(),
        "one mana isn't {{1}}{{G}}"
    );
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::enchantment(OracleId::new("test-granter"), "Granter", "{0}")
                .with_ability(Ability::Static(StaticAbility::GrantAbility {
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                    ability: Box::new(Ability::scavenge_equal_to_mana_cost()),
                })),
        )
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, elves), 2);
}

/// Rules 602.2b / 608.2h: "whenever you activate an ability of a card in
/// your graveyard" triggers for one whose cost exiled the card: it's judged
/// as it last existed there; a permanent's ability isn't one.
#[test]
fn rule_608_2h_activating_an_ability_that_exiles_its_card_from_the_graveyard() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::Source(
                        ObjectFilter::card_in_graveyard().you_own(),
                    )),
            ),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(vec![], vec![], Effect::gain_life(10)));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_graveyard(P0, scavenger())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_graveyard_named(P0, "Scavenger").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let watcher = s.find_on_battlefield_named(P0, "Watcher").unwrap();
    let i = ability_index(&s, card, "Scavenge");
    let at = vec![Target::Object(bears)];
    let s = resolve_stack(&activate(&s, P0, card, i, at, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 21);
    let s = resolve_stack(&activate(&s, P0, watcher, 1, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 31);
}

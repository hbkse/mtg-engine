use crate::helpers::*;
use crate::ids::BALDIN_CENTURY_HERDMASTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baldin, Century Herdmaster: During your turn, each creature assigns combat damage equal to its toughness rather than its power.
// Whenever Baldin attacks, up to one hundred target creatures each get +0/+X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALDIN_CENTURY_HERDMASTER, "Baldin, Century Herdmaster", "{4}{W}{W}", &["Human", "Warrior"], 0, 7)
        .legendary()
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::AssignCombatDamageByToughness { filter: ObjectFilter::creature() },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().up_to(Amount::Fixed(100))],
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(0),
                    toughness: cards_in_your_hand(),
                },
            )
            .with_text("Whenever Baldin attacks, up to one hundred target creatures each get +0/+X until end of turn, where X is the number of cards in your hand."),
        )
}

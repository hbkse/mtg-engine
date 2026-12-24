use crate::ids::CONSULS_LIEUTENANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Consul's Lieutenant: First strike
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// Whenever this creature attacks, if it's renowned, other attacking creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSULS_LIEUTENANT,
        "Consul's Lieutenant",
        "{W}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::renown(1))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().renowned(true),
            },
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature().you_control().attacking().other(),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks, if it's renowned, other attacking creatures you control get +1/+1 until end of turn."),
    )
}

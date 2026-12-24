use crate::helpers::*;
use crate::ids::WILDWOOD_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wildwood Mentor: Whenever a token you control enters, put a +1/+1 counter on this creature.
// Whenever this creature attacks, another target attacking creature gets +X/+X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDWOOD_MENTOR,
        "Wildwood Mentor",
        "{2}{G}",
        &["Treefolk"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().token(true).you_control()),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever a token you control enters, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::at_least_zero(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
                toughness: Amount::at_least_zero(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
            },
        )
        .with_text("Whenever this creature attacks, another target attacking creature gets +X/+X until end of turn, where X is this creature's power."),
    )
}

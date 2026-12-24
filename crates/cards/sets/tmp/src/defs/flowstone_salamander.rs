use crate::helpers::*;
use crate::ids::FLOWSTONE_SALAMANDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flowstone Salamander: {R}: This creature deals 1 damage to target creature blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_SALAMANDER,
        "Flowstone Salamander",
        "{3}{R}{R}",
        &["Salamander"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().blocking(ObjectFilter::attached_self()),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{R}: This creature deals 1 damage to target creature blocking it."),
    )
}

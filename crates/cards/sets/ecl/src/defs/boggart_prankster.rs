use crate::helpers::*;
use crate::ids::BOGGART_PRANKSTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Boggart Prankster: Whenever you attack, target attacking Goblin you control gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_PRANKSTER,
        "Boggart Prankster",
        "{1}{B}",
        &["Goblin", "Warrior"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(
                ObjectFilter::permanent().you_control().subtype("Goblin").attacking(),
            )],
            Effect::pump(0, 1, 0),
        )
        .with_text("Whenever you attack, target attacking Goblin you control gets +1/+0 until end of turn."),
    )
}

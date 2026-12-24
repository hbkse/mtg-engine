use crate::ids::MAYHEM_DEVIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mayhem Devil: Whenever a player sacrifices a permanent, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAYHEM_DEVIL, "Mayhem Devil", "{1}{B}{R}", &["Devil"], 3, 3)
        .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent()),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever a player sacrifices a permanent, this creature deals 1 damage to any target.",
        ),
    )
}

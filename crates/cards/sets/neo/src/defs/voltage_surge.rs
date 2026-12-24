use crate::helpers::*;
use crate::ids::VOLTAGE_SURGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voltage Surge: As an additional cost to cast this spell, you may sacrifice an artifact.
// Voltage Surge deals 2 damage to target creature or planeswalker. If this spell's additional cost was paid, Voltage Surge deals 4 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLTAGE_SURGE, "Voltage Surge", "{R}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::if_else(
                Condition::AdditionalCostPaid,
                Effect::damage(4, 0),
                Effect::damage(2, 0),
            ),
        )
}

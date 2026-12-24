use crate::ids::MOLTEN_NURSERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Molten Nursery: Devoid (This card has no color.)
// Whenever you cast a colorless spell, this enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOLTEN_NURSERY, "Molten Nursery", "{2}{R}")
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().colorless()),
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("Whenever you cast a colorless spell, this enchantment deals 1 damage to any target."),
        )
}

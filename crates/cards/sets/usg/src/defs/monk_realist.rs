use crate::ids::MONK_REALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Monk Realist: When this creature enters, destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONK_REALIST,
        "Monk Realist",
        "{1}{W}",
        &["Human", "Monk", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target enchantment."),
    )
}

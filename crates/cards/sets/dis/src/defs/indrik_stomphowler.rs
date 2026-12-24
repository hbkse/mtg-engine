use crate::ids::INDRIK_STOMPHOWLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Indrik Stomphowler: When this creature enters, destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDRIK_STOMPHOWLER,
        "Indrik Stomphowler",
        "{4}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact or enchantment."),
    )
}

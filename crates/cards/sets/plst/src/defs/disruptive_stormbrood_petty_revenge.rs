use crate::helpers::*;
use crate::ids::DISRUPTIVE_STORMBROOD_PETTY_REVENGE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Disruptive Stormbrood: Flying
// When this creature enters, destroy up to one target artifact or enchantment.
// // Petty Revenge: Destroy target creature with power 3 or less. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISRUPTIVE_STORMBROOD_PETTY_REVENGE,
        "Disruptive Stormbrood",
        "{4}{G}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy up to one target artifact or enchantment."),
    )
    .with_omen(
        CardDefinition::sorcery(
            DISRUPTIVE_STORMBROOD_PETTY_REVENGE,
            "Petty Revenge",
            "{1}{B}",
        )
        .with_subtypes(&["Omen"])
        .spell(
            vec![TargetSpec::object(
                mtg_engine_core::target::ObjectFilter::creature().max_power(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}

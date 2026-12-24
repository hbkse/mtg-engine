use crate::ids::OUBLIETTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Oubliette: When this enchantment enters, target creature phases out until this enchantment leaves the battlefield. Tap that creature as it phases in this way. (Auras and Equipment phase out with it. While permanents are phased out, they're treated as though they don't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OUBLIETTE, "Oubliette", "{1}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::PhaseOutUntilSourceLeaves {
                what: Objects::Target(0),
                tapped: true,
            },
        )
        .with_text("When this enchantment enters, target creature phases out until this enchantment leaves the battlefield. Tap that creature as it phases in this way. (Auras and Equipment phase out with it. While permanents are phased out, they're treated as though they don't exist.)"),
    )
}

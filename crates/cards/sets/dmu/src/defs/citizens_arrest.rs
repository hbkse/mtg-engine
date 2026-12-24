use crate::helpers::*;
use crate::ids::CITIZENS_ARREST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Citizen's Arrest: When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CITIZENS_ARREST, "Citizen's Arrest", "{1}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker().opponent_controls())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves the battlefield."),
    )
}

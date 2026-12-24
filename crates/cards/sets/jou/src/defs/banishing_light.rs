use crate::helpers::*;
use crate::ids::BANISHING_LIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Banishing Light: When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BANISHING_LIGHT, "Banishing Light", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        ).with_text("When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.")
    )
}

use crate::helpers::*;
use crate::ids::SEAM_RIP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seam Rip: When this enchantment enters, exile target nonland permanent an opponent controls with mana value 2 or less until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAM_RIP, "Seam Rip", "{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                nonland_permanent().opponent_controls().max_mana_value(2),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, exile target nonland permanent an opponent controls with mana value 2 or less until this enchantment leaves the battlefield."),
    )
}

use crate::helpers::*;
use crate::ids::TEMPORARY_LOCKDOWN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Temporary Lockdown: When this enchantment enters, exile each nonland permanent with mana value 2 or less until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEMPORARY_LOCKDOWN, "Temporary Lockdown", "{1}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Exile {
                what: Objects::Matching(nonland_permanent().max_mana_value(2)),
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, exile each nonland permanent with mana value 2 or less until this enchantment leaves the battlefield."),
    )
}

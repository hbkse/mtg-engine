use crate::helpers::*;
use crate::ids::NOBLE_STEEDS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Noble Steeds: {1}{W}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NOBLE_STEEDS, "Noble Steeds", "{2}{W}").with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{1}{W}: Target creature gains first strike until end of turn."),
    )
}

use crate::helpers::*;
use crate::ids::HOWLPACK_RESURGENCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::Predicate;

// Howlpack Resurgence: Flash
// Each creature you control that's a Wolf or a Werewolf gets +1/+1 and has trample.
pub fn card() -> CardDefinition {
    let pack =
        || creatures_you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()]));
    CardDefinition::enchantment(HOWLPACK_RESURGENCE, "Howlpack Resurgence", "{2}{G}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(pack(), 1, 1))
        .with_ability(Ability::grant(pack(), Keyword::Trample))
}

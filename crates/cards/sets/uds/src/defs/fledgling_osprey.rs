use crate::helpers::*;
use crate::ids::FLEDGLING_OSPREY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fledgling Osprey: This creature has flying as long as it's enchanted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLEDGLING_OSPREY, "Fledgling Osprey", "{U}", &["Bird"], 1, 1)
        .with_ability(Ability::as_long_as(
            this_is_enchanted(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}

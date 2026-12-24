use crate::helpers::*;
use crate::ids::SUN_CRESTED_PTERODON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sun-Crested Pterodon: Flying
// This creature has vigilance as long as you control another Dinosaur.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_CRESTED_PTERODON,
        "Sun-Crested Pterodon",
        "{4}{W}",
        &["Dinosaur"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Dinosaur").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}

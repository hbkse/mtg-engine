use crate::helpers::*;
use crate::ids::EXPEDITION_HEALER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Expedition Healer: Vigilance
// This creature has lifelink as long as you control another Cleric.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_HEALER,
        "Expedition Healer",
        "{1}{W}",
        &["Kor", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Cleric").other()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
}

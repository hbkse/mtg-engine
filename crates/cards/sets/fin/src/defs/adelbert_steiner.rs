use crate::helpers::*;
use crate::ids::ADELBERT_STEINER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Adelbert Steiner: Lifelink
// Adelbert Steiner gets +1/+1 for each Equipment you control.
pub fn card() -> CardDefinition {
    let equipment = || count(ObjectFilter::permanent().subtype("Equipment").you_control());
    CardDefinition::creature(
        ADELBERT_STEINER,
        "Adelbert Steiner",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: equipment(),
        toughness: equipment(),
    }))
}

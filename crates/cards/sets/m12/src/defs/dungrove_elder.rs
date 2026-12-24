use crate::helpers::*;
use crate::ids::DUNGROVE_ELDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dungrove Elder: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Dungrove Elder's power and toughness are each equal to the number of Forests you control.
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::creature(
        DUNGROVE_ELDER,
        "Dungrove Elder",
        "{2}{G}",
        &["Treefolk"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: forests(),
            toughness: forests(),
        },
    ))
}

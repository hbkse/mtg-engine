use crate::ids::WHISPERSILK_CLOAK;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Whispersilk Cloak: Equipped creature can't be blocked and has shroud. (It can't be the target of spells or abilities.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WHISPERSILK_CLOAK, "Whispersilk Cloak", "{3}", "{2}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
}

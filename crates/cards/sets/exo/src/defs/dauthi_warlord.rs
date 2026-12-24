use crate::helpers::*;
use crate::ids::DAUTHI_WARLORD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Dauthi Warlord: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Dauthi Warlord's power is equal to the number of creatures on the battlefield with shadow.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_WARLORD,
        "Dauthi Warlord",
        "{1}{B}",
        &["Dauthi", "Soldier"],
        0,
        1,
    )
    .star_pt(true, false)
    .with_keywords(&[Keyword::Shadow])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::creature().with_keyword(Keyword::Shadow)),
            toughness: Amount::Fixed(1),
        },
    ))
}

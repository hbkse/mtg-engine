use crate::helpers::*;
use crate::ids::AKIRI_LINE_SLINGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Akiri, Line-Slinger: First strike, vigilance
// Akiri gets +1/+0 for each artifact you control.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKIRI_LINE_SLINGER,
        "Akiri, Line-Slinger",
        "{R}{W}",
        &["Kor", "Soldier", "Ally"],
        0,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Partner])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: artifacts_you_control(),
        toughness: Amount::Fixed(0),
    }))
}

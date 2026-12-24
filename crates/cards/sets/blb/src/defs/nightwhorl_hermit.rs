use crate::helpers::*;
use crate::ids::NIGHTWHORL_HERMIT;
use mtg_engine_core::ability::{Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Nightwhorl Hermit: Vigilance
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+0 and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTWHORL_HERMIT,
        "Nightwhorl Hermit",
        "{2}{U}",
        &["Rat", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(self_static(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        threshold(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}

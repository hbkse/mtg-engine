use crate::helpers::*;
use crate::ids::GNARLWOOD_DRYAD;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gnarlwood Dryad: Deathtouch
// Delirium — This creature gets +2/+2 as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLWOOD_DRYAD,
        "Gnarlwood Dryad",
        "{G}",
        &["Dryad", "Horror"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}

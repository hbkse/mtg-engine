use crate::helpers::*;
use crate::ids::MUTAGEN_CONNOISSEUR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Mutagen Connoisseur: Flying, vigilance
// This creature gets +1/+0 for each transformed permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUTAGEN_CONNOISSEUR,
        "Mutagen Connoisseur",
        "{1}{G}{U}",
        &["Vedalken", "Mutant"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    // Rule 701.27h: back face up (a transformed Incubator token counts).
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(ObjectFilter::permanent().you_control().transformed()),
        toughness: Amount::Fixed(0),
    }))
}

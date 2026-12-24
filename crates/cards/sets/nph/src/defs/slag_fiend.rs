use crate::helpers::*;
use crate::ids::SLAG_FIEND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Slag Fiend: Slag Fiend's power and toughness are each equal to the number of artifact cards in all graveyards.
pub fn card() -> CardDefinition {
    let artifacts = || count(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact));
    CardDefinition::creature(
        SLAG_FIEND,
        "Slag Fiend",
        "{R}",
        &["Phyrexian", "Construct"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts(),
            toughness: artifacts(),
        },
    ))
}

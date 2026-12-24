use crate::helpers::*;
use crate::ids::VOID_EXTRAPOLATOR_OMIT_VARIABLES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Void Extrapolator: This creature enters prepared. Threshold — This creature gets +1/+1 as long as there are seven or more cards in your graveyard.
// // Omit Variables: Mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOID_EXTRAPOLATOR_OMIT_VARIABLES,
        "Void Extrapolator",
        "{1}{B}",
        &["Aetherborn", "Warlock"],
        2,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(self_static(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_prepare_spell(omit_variables(VOID_EXTRAPOLATOR_OMIT_VARIABLES))
}

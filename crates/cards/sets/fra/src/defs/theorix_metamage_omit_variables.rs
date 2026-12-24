use crate::helpers::*;
use crate::ids::THEORIX_METAMAGE_OMIT_VARIABLES;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Theorix Metamage: This creature enters prepared. Threshold — This creature gets +1/+0 and has flying as long as there are seven or more cards in your graveyard.
// // Omit Variables: Mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THEORIX_METAMAGE_OMIT_VARIABLES,
        "Theorix Metamage",
        "{2}{U/B}",
        &["Shade", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::enters_prepared())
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
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
    .with_prepare_spell(omit_variables(THEORIX_METAMAGE_OMIT_VARIABLES))
}

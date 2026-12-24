use crate::helpers::*;
use crate::ids::PESTILENCE_RATS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Pestilence Rats: Pestilence Rats's power is equal to the number of other Rats on the battlefield. (For example, as long as there are two other Rats on the battlefield, Pestilence Rats's power and toughness are 2/3.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PESTILENCE_RATS, "Pestilence Rats", "{2}{B}", &["Rat"], 0, 3)
        .star_pt(true, false)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(ObjectFilter::permanent().subtype("Rat").other()),
                toughness: Amount::Fixed(3),
            },
        ))
}

use crate::helpers::*;
use crate::ids::SWARM_OF_RATS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Swarm of Rats: Swarm of Rats's power is equal to the number of Rats you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWARM_OF_RATS, "Swarm of Rats", "{1}{B}", &["Rat"], 0, 1)
        .star_pt(true, false)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(ObjectFilter::permanent().subtype("Rat").you_control()),
                toughness: Amount::Fixed(1),
            },
        ))
}

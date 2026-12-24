use crate::helpers::*;
use crate::ids::MARO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Maro: Maro's power and toughness are each equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    let cards = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(MARO, "Maro", "{2}{G}{G}", &["Elemental"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: cards(),
                toughness: cards(),
            },
        ))
}

use crate::helpers::*;
use crate::ids::BONEYARD_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Boneyard Wurm: Boneyard Wurm's power and toughness are each equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BONEYARD_WURM, "Boneyard Wurm", "{1}{G}", &["Wurm"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(creature_card_in_your_graveyard()),
                toughness: count(creature_card_in_your_graveyard()),
            },
        ))
}

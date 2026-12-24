use crate::helpers::*;
use crate::ids::OBORO_PALACE_IN_THE_CLOUDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Blue;

// Oboro, Palace in the Clouds: {T}: Add {U}.
// {1}: Return Oboro to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(OBORO_PALACE_IN_THE_CLOUDS, "Oboro, Palace in the Clouds")
        .legendary()
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{1}: Return Oboro to its owner's hand."),
        )
}

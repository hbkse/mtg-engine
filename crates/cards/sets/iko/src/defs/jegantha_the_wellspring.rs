use crate::helpers::*;
use crate::ids::JEGANTHA_THE_WELLSPRING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::mechanics::companion::CompanionCondition;

// Jegantha, the Wellspring: Companion — No card in your starting deck has more than one of the same mana symbol in its mana cost. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// {T}: Add {W}{U}{B}{R}{G}. This mana can't be spent to pay generic mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEGANTHA_THE_WELLSPRING,
        "Jegantha, the Wellspring",
        "{4}{R/G}",
        &["Elemental", "Elk"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::NoRepeatedManaSymbol))
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ]),
        restriction: Some(ManaRestriction::not_for_generic_costs()),
        rider: None,
        persistent: false,
    }))
}

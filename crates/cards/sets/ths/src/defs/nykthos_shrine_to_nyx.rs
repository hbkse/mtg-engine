use crate::helpers::*;
use crate::ids::NYKTHOS_SHRINE_TO_NYX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Nykthos, Shrine to Nyx: {T}: Add {C}.
// {2}, {T}: Choose a color. Add an amount of mana of that color equal to your devotion to that color. (Your devotion to a color is the number of mana symbols of that color in the mana costs of permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::land(NYKTHOS_SHRINE_TO_NYX, "Nykthos, Shrine to Nyx")
        .legendary()
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::DevotionToChosenColor,
            }),
        ))
}

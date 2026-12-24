use crate::helpers::*;
use crate::ids::NYX_LOTUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};

// Nyx Lotus: Nyx Lotus enters tapped.
// {T}: Choose a color. Add an amount of mana of that color equal to your devotion to that color. (Your devotion to a color is the number of mana symbols of that color in the mana costs of permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NYX_LOTUS, "Nyx Lotus", "{4}")
        .legendary()
        .with_ability(Ability::enters_tapped())
        // Rules 700.5 / 106.1a: counted for the color chosen.
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::DevotionToChosenColor,
            },
        )))
}

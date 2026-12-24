use crate::helpers::*;
use crate::ids::THRIVING_GROVE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Thriving Grove: This land enters tapped. As it enters, choose a color other than green.
// {T}: Add {G} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::land(THRIVING_GROVE, "Thriving Grove")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::Color,
            &["White", "Blue", "Black", "Red"],
        ))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceOrChosenColor {
                options: vec![ManaType::Green],
            },
        )))
}

use crate::helpers::*;
use crate::ids::THRIVING_ISLE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Thriving Isle: This land enters tapped. As it enters, choose a color other than blue.
// {T}: Add {U} or one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::land(THRIVING_ISLE, "Thriving Isle")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::Color,
            &["White", "Black", "Red", "Green"],
        ))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceOrChosenColor {
                options: vec![ManaType::Blue],
            },
        )))
}

use crate::helpers::*;
use crate::ids::COLDSTEEL_HEART;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Coldsteel Heart: This artifact enters tapped.
// As this artifact enters, choose a color.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLDSTEEL_HEART, "Coldsteel Heart", "{2}")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor { count: 1.into() },
        )))
}

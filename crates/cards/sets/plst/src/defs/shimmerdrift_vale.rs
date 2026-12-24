use crate::helpers::*;
use crate::ids::SHIMMERDRIFT_VALE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Shimmerdrift Vale: This land enters tapped.
// As this land enters, choose a color.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIMMERDRIFT_VALE, "Shimmerdrift Vale")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor { count: 1.into() },
        )))
}

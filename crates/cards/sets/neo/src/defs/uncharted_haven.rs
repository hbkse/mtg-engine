use crate::helpers::*;
use crate::ids::UNCHARTED_HAVEN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Uncharted Haven: This land enters tapped. As it enters, choose a color. {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNCHARTED_HAVEN, "Uncharted Haven")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChosenColor { count: 1.into() },
            restriction: None,
            rider: None,
            persistent: false,
        }))
}

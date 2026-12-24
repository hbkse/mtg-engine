use crate::helpers::*;
use crate::ids::HERALDIC_BANNER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Heraldic Banner: As this artifact enters, choose a color. Creatures you control of the chosen color get +1/+0. {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HERALDIC_BANNER, "Heraldic Banner", "{3}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::anthem(
            creatures_you_control().chosen_color(),
            1,
            0,
        ))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChosenColor { count: 1.into() },
            restriction: None,
            rider: None,
            persistent: false,
        }))
}

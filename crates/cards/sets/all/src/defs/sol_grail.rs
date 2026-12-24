use crate::helpers::*;
use crate::ids::SOL_GRAIL;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Sol Grail: As this artifact enters, choose a color.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOL_GRAIL, "Sol Grail", "{3}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChosenColor { count: 1.into() }),
        ))
}

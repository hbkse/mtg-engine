use crate::helpers::*;
use crate::ids::ENERGY_REFRACTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Energy Refractor: When this artifact enters, draw a card.
// {2}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENERGY_REFRACTOR, "Energy Refractor", "{2}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(mana_ability(
            vec![mana("{2}")],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}

use crate::helpers::*;
use crate::ids::GOLDEN_EGG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Golden Egg: When this artifact enters, draw a card.
// {1}, {T}, Sacrifice this artifact: Add one mana of any color.
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLDEN_EGG, "Golden Egg", "{2}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(food_ability("artifact"))
}

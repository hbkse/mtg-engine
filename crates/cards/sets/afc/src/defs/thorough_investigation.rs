use crate::ids::THOROUGH_INVESTIGATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thorough Investigation: Whenever you attack, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOROUGH_INVESTIGATION, "Thorough Investigation", "{2}{W}")
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 1), vec![], Effect::investigate())
                .with_text("Whenever you attack, investigate."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().subtype("Clue").you_control()),
                vec![],
                Effect::venture(),
            )
            .with_text("Whenever you sacrifice a Clue, venture into the dungeon."),
        )
}

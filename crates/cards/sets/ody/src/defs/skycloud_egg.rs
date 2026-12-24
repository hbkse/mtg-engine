use crate::helpers::*;
use crate::ids::SKYCLOUD_EGG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Skycloud Egg: {2}, {T}, Sacrifice this artifact: Add {W}{U}. Draw a card. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYCLOUD_EGG, "Skycloud Egg", "{1}")
        // Rule 605.1a: it draws a card, so it isn't a mana ability.
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::White, ManaType::Blue])),
                    Effect::draw(1),
                ]),
            )
            .activate_only_as_instant()
            .with_text("{2}, {T}, Sacrifice this artifact: Add {W}{U}. Draw a card."),
        )
}

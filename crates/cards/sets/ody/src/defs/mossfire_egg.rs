use crate::helpers::*;
use crate::ids::MOSSFIRE_EGG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Mossfire Egg: {2}, {T}, Sacrifice this artifact: Add {R}{G}. Draw a card. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOSSFIRE_EGG, "Mossfire Egg", "{1}")
        // Rule 605.1a: it draws a card, so it isn't a mana ability.
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Green])),
                    Effect::draw(1),
                ]),
            )
            .activate_only_as_instant()
            .with_text("{2}, {T}, Sacrifice this artifact: Add {R}{G}. Draw a card."),
        )
}

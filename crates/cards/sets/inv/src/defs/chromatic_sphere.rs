use crate::ids::CHROMATIC_SPHERE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaCost, ManaType::*};

// Chromatic Sphere: {1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    // Rule 605.1a: an ability whose effect moves a card out of a library
    // (it draws) isn't a mana ability: it uses the stack.
    CardDefinition::artifact(CHROMATIC_SPHERE, "Chromatic Sphere", "{1}").with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{1}").unwrap()),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: vec![White, Blue, Black, Red, Green],
                    count: 1,
                }),
                Effect::draw(1),
            ]),
        )
        .with_text("{1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card."),
    )
}

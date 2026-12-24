use crate::helpers::mana;
use crate::ids::FLOODHOUND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Floodhound: {3}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLOODHOUND, "Floodhound", "{U}", &["Elemental", "Dog"], 1, 2)
        .with_ability(
            Ability::activated(vec![mana("{3}"), Cost::Tap], vec![], Effect::investigate())
                .with_text("{3}, {T}: Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
}

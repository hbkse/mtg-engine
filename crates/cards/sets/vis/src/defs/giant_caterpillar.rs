use crate::helpers::*;
use crate::ids::GIANT_CATERPILLAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Giant Caterpillar: {G}, Sacrifice this creature: Create a 1/1 green Insect creature token with flying named Butterfly at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let butterfly = CardDefinition::creature_token("Butterfly", &[Color::Green], &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(
        GIANT_CATERPILLAR,
        "Giant Caterpillar",
        "{3}{G}",
        &["Insect"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::SacrificeThis],
            vec![],
            at_next_end_step(Effect::create_tokens(butterfly, 1)),
        )
        .with_text("{G}, Sacrifice this creature: Create a 1/1 green Insect creature token with flying named Butterfly at the beginning of the next end step."),
    )
}

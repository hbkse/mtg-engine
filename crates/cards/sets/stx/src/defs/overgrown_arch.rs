use crate::helpers::*;
use crate::ids::OVERGROWN_ARCH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Overgrown Arch: Defender
// {T}: You gain 1 life.
// {2}, Sacrifice this creature: Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERGROWN_ARCH,
        "Overgrown Arch",
        "{1}{G}",
        &["Plant", "Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{T}: You gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::learn(),
        )
        .with_text("{2}, Sacrifice this creature: Learn."),
    )
}

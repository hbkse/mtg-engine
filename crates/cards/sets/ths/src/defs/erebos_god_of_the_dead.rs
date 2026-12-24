use crate::helpers::*;
use crate::ids::EREBOS_GOD_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Erebos, God of the Dead: Indestructible
// As long as your devotion to black is less than five, Erebos isn't a creature. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
// Your opponents can't gain life.
// {1}{B}, Pay 2 life: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EREBOS_GOD_OF_THE_DEAD,
        "Erebos, God of the Dead",
        "{3}{B}",
        &["God"],
        5,
        7,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Black], 5))
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), mtg_engine_core::ability::Cost::PayLife(2)],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Pay 2 life: Draw a card."),
    )
}

use crate::helpers::*;
use crate::ids::QUICKSILVER_WALL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Quicksilver Wall: Defender (This creature can't attack.)
// {4}: Return this creature to its owner's hand. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_WALL,
        "Quicksilver Wall",
        "{2}{U}",
        &["Wall"],
        1,
        6,
    )
    .with_keywords(&[Defender])
    .with_ability(
        // Rule 602.1b: any player may activate it.
        Ability::Activated(ActivatedAbility {
            activator: Activator::AnyPlayer,
            ..ActivatedAbility::new(
                vec![mana("{4}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
        })
        .with_text(
            "{4}: Return this creature to its owner's hand. Any player may activate this ability.",
        ),
    )
}

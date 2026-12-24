use crate::helpers::*;
use crate::ids::DESTRUCTIVE_DIGGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Destructive Digger: {3}, {T}, Sacrifice an artifact or land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESTRUCTIVE_DIGGER,
        "Destructive Digger",
        "{2}{R}",
        &["Goblin"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().any_type(&[Artifact, Land])),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{3}, {T}, Sacrifice an artifact or land: Draw a card."),
    )
}

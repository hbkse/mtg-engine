use crate::helpers::*;
use crate::ids::EXCAVATED_WALL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Excavated Wall: Defender
// {1}, {T}: Mill a card. (Put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXCAVATED_WALL, "Excavated Wall", "{1}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Wall"])
        .with_pt(0, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}, {T}: Mill a card."),
        )
}

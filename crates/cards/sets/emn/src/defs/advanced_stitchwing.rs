use crate::helpers::*;
use crate::ids::ADVANCED_STITCHWING;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Advanced Stitchwing: Flying
// {2}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADVANCED_STITCHWING,
        "Advanced Stitchwing",
        "{3}{U}{U}",
        &["Zombie", "Horror"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(graveyard_ability(
        vec![mana("{2}{U}"), Cost::DiscardCard, Cost::DiscardCard],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{2}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.",
    ))
}

use crate::helpers::*;
use crate::ids::STITCHWING_SKAAB;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stitchwing Skaab: Flying
// {1}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STITCHWING_SKAAB,
        "Stitchwing Skaab",
        "{3}{U}",
        &["Zombie", "Horror"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(graveyard_ability(
        vec![mana("{1}{U}"), Cost::DiscardCard, Cost::DiscardCard],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{1}{U}, Discard two cards: Return this card from your graveyard to the battlefield tapped.",
    ))
}

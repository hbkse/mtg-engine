use crate::helpers::*;
use crate::ids::REASSEMBLING_SKELETON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Reassembling Skeleton: {1}{B}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REASSEMBLING_SKELETON,
        "Reassembling Skeleton",
        "{1}{B}",
        &["Skeleton", "Warrior"],
        1,
        1,
    )
    .with_ability(
        activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            false,
            true,
            None,
        )
        .with_text("{1}{B}: Return this card from your graveyard to the battlefield tapped."),
    )
}

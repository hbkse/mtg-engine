use crate::helpers::*;
use crate::ids::PERSISTENT_SPECIMEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Persistent Specimen: {2}{B}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERSISTENT_SPECIMEN,
        "Persistent Specimen",
        "{B}",
        &["Skeleton"],
        1,
        1,
    )
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}")],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{2}{B}: Return this card from your graveyard to the battlefield tapped.",
    ))
}

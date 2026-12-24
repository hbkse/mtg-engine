use crate::helpers::*;
use crate::ids::PURPLE_PENTAPUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Purple Pentapus: When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {2}{B}, Tap an untapped creature you control: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURPLE_PENTAPUS,
        "Purple Pentapus",
        "{B}",
        &["Octopus", "Starfish"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
    .with_ability(graveyard_ability(
        vec![
            mana("{2}{B}"),
            Cost::tap_matching(creatures_you_control(), 1),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
        None,
        "{2}{B}, Tap an untapped creature you control: Return this card from your graveyard to the battlefield tapped.",
    ))
}

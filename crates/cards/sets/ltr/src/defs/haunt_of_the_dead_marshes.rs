use crate::helpers::*;
use crate::ids::HAUNT_OF_THE_DEAD_MARSHES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Haunt of the Dead Marshes: When this creature enters, scry 1.
// {2}{B}: Return this card from your graveyard to the battlefield tapped. Activate only if you control a legendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNT_OF_THE_DEAD_MARSHES,
        "Haunt of the Dead Marshes",
        "{B}",
        &["Nightmare", "Elf"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::scry(1)).with_text("When this creature enters, scry 1."),
    )
    .with_ability(
        activated(
            vec![mana("{2}{B}")],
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
            Some(control_at_least(
                ObjectFilter::creature().supertype(Supertype::Legendary),
                1,
            )),
        )
        .with_text("{2}{B}: Return this card from your graveyard to the battlefield tapped. Activate only if you control a legendary creature."),
    )
}

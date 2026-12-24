use crate::helpers::*;
use crate::ids::GHOULSTEED;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ghoulsteed: {2}{B}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOULSTEED, "Ghoulsteed", "{4}{B}", &["Zombie", "Horse"], 4, 4)
        .with_ability(graveyard_ability(
            vec![mana("{2}{B}"), Cost::DiscardCard, Cost::DiscardCard],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            None,
            "{2}{B}, Discard two cards: Return this card from your graveyard to the battlefield tapped.",
        ))
}

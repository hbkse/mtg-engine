use crate::helpers::*;
use crate::ids::TUNNEL_RATS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tunnel Rats: {4}{B}: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TUNNEL_RATS, "Tunnel Rats", "{1}{B}", &["Rat"], 2, 2).with_ability(
        graveyard_ability(
            vec![mana("{4}{B}")],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            None,
            "{4}{B}: Return this card from your graveyard to the battlefield tapped.",
        ),
    )
}

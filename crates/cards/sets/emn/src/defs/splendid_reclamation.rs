use crate::ids::SPLENDID_RECLAMATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Splendid Reclamation: Return all land cards from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLENDID_RECLAMATION, "Splendid Reclamation", "{3}{G}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            ),
            owner_controls: false,
            tapped: true,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    )
}

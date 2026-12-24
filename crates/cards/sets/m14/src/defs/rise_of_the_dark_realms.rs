use crate::ids::RISE_OF_THE_DARK_REALMS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rise of the Dark Realms: Put all creature cards from all graveyards onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        RISE_OF_THE_DARK_REALMS,
        "Rise of the Dark Realms",
        "{7}{B}{B}",
    )
    .spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().with_type(Creature)),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

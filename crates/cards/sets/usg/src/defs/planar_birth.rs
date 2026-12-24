use crate::ids::PLANAR_BIRTH;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Planar Birth: Return all basic land cards from all graveyards to the battlefield tapped under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANAR_BIRTH, "Planar Birth", "{1}{W}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
            ),
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: true,
            counters: vec![],
        },
    )
}

use crate::ids::ROAR_OF_RECLAMATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Roar of Reclamation: Each player returns all artifact cards from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROAR_OF_RECLAMATION, "Roar of Reclamation", "{5}{W}{W}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
            ),
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

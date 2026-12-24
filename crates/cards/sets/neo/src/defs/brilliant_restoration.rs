use crate::ids::BRILLIANT_RESTORATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brilliant Restoration: Return all artifact and enchantment cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BRILLIANT_RESTORATION,
        "Brilliant Restoration",
        "{3}{W}{W}{W}{W}",
    )
    .spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .you_control(),
            ),
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    )
}

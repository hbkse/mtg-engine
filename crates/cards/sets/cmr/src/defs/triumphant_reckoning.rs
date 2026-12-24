use crate::ids::TRIUMPHANT_RECKONING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Triumphant Reckoning: Return all artifact, enchantment, and planeswalker cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRIUMPHANT_RECKONING, "Triumphant Reckoning", "{6}{W}{W}{W}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Enchantment,
                        CardType::Planeswalker,
                    ])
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

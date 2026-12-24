use crate::ids::RETURN_TO_THE_LIGHT_REALMS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Return to the Light Realms: Return all nonland permanent cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        RETURN_TO_THE_LIGHT_REALMS,
        "Return to the Light Realms",
        "{7}{W}{W}",
    )
    .spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[Artifact, Battle, Creature, Enchantment, Planeswalker])
                    .not_type(Land)
                    .you_control(),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

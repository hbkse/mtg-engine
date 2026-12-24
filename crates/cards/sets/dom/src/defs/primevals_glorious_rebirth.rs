use crate::ids::PRIMEVALS_GLORIOUS_REBIRTH;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Primevals' Glorious Rebirth: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
// Return all legendary permanent cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        PRIMEVALS_GLORIOUS_REBIRTH,
        "Primevals' Glorious Rebirth",
        "{5}{W}{B}",
    )
    .legendary()
    .spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Land,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])
                    .supertype(Supertype::Legendary),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}

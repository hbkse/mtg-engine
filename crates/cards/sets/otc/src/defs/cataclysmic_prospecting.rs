use crate::helpers::*;
use crate::ids::CATACLYSMIC_PROSPECTING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Cataclysmic Prospecting: Cataclysmic Prospecting deals X damage to each creature. For each mana from a Desert spent to cast this spell, create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CATACLYSMIC_PROSPECTING,
        "Cataclysmic Prospecting",
        "{X}{R}{R}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::X,
            },
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otc", token_ids::TREASURE)),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ManaFromSourcesSpentToCast(
                        ObjectFilter::permanent().subtype("Desert"),
                    ),
                },
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}

use crate::helpers::*;
use crate::ids::SCRAPYARD_SALVO;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrapyard Salvo: Scrapyard Salvo deals damage to target player or planeswalker equal to the number of artifact cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCRAPYARD_SALVO, "Scrapyard Salvo", "{1}{R}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            ),
        },
    )
}

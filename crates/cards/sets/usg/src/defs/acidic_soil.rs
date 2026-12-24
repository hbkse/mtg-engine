use crate::helpers::*;
use crate::ids::ACIDIC_SOIL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Acidic Soil: Acidic Soil deals damage to each player equal to the number of lands they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACIDIC_SOIL, "Acidic Soil", "{2}{R}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ThatPlayer),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by_that_player(),
                ),
            }),
        },
    )
}

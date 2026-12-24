use crate::helpers::*;
use crate::ids::TREACHEROUS_TERRAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Treacherous Terrain: Treacherous Terrain deals damage to each opponent equal to the number of lands that player controls.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREACHEROUS_TERRAIN, "Treacherous Terrain", "{6}{R}{G}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                ),
            },
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}

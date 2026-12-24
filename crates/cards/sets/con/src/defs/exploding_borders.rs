use crate::helpers::*;
use crate::ids::EXPLODING_BORDERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Exploding Borders: Domain — Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Exploding Borders deals X damage to target player or planeswalker, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLODING_BORDERS, "Exploding Borders", "{2}{R}{G}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::BattlefieldTapped),
            // Counted as the damage is dealt (608.2h), after the land arrived.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: domain(),
            },
        ]),
    )
}

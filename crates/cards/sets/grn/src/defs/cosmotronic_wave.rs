use crate::helpers::*;
use crate::ids::COSMOTRONIC_WAVE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Cosmotronic Wave: Cosmotronic Wave deals 1 damage to each creature your opponents control. Creatures your opponents control can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COSMOTRONIC_WAVE, "Cosmotronic Wave", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Fixed(1),
            },
            // Rule 611.2c: a rules change, so it covers creatures that come
            // under an opponent's control later this turn (ruling).
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: opponents_creatures(),
                restriction: Restriction::CantBlock,
            })]),
        ]),
    )
}

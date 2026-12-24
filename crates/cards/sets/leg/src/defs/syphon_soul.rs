use crate::ids::SYPHON_SOUL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Syphon Soul: Syphon Soul deals 2 damage to each other player. You gain life equal to the damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYPHON_SOUL, "Syphon Soul", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(2),
            }
            .named("damaged"),
            // Rule 120.3: the damage actually dealt.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("damaged"),
            },
        ]),
    )
}

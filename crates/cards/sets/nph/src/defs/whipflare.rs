use crate::ids::WHIPFLARE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Whipflare: Whipflare deals 2 damage to each nonartifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHIPFLARE, "Whipflare", "{1}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().not_type(CardType::Artifact)),
            amount: Amount::Fixed(2),
        },
    )
}

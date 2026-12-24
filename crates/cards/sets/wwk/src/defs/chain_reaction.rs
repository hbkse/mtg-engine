use crate::helpers::*;
use crate::ids::CHAIN_REACTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain Reaction: Chain Reaction deals X damage to each creature, where X is the number of creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHAIN_REACTION, "Chain Reaction", "{2}{R}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: count(ObjectFilter::creature()),
        },
    )
}

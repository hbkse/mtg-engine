use crate::helpers::*;
use crate::ids::MONSTROUS_ONSLAUGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Monstrous Onslaught: Monstrous Onslaught deals X damage divided as you choose among any number of target creatures, where X is the greatest power among creatures you control as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MONSTROUS_ONSLAUGHT, "Monstrous Onslaught", "{3}{G}{G}").spell(
        // Rules 601.2b / 601.2d: X is computed as the spell is cast.
        vec![TargetSpec::creature().divided_amount(Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::GreatestPower,
        })],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

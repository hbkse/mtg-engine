use crate::helpers::*;
use crate::ids::METEOR_SWARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Meteor Swarm: Meteor Swarm deals 8 damage divided as you choose among X target creatures and/or planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(METEOR_SWARM, "Meteor Swarm", "{X}{R}{R}{R}").spell(
        // Rules 601.2c-d: exactly X different targets, at least 1 damage to
        // each.
        vec![
            TargetSpec::object(creature_or_planeswalker())
                .divided(8)
                .exactly(Amount::X),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

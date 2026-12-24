use crate::ids::METEOR_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Meteor Blast: Meteor Blast deals 4 damage to each of X targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(METEOR_BLAST, "Meteor Blast", "{X}{R}{R}{R}").spell(
        // Rule 115.3: X different targets.
        vec![TargetSpec::any_target().exactly(Amount::X)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(4),
        },
    )
}

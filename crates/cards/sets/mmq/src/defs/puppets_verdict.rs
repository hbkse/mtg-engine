use crate::ids::PUPPETS_VERDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Puppet's Verdict: Flip a coin. If you win the flip, destroy all creatures with power 2 or less. If you lose the flip, destroy all creatures with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUPPETS_VERDICT, "Puppet's Verdict", "{1}{R}{R}").spell(
        vec![],
        Effect::flip_coin(
            Some(Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().max_power(2),
            ))),
            Some(Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().min_power(3),
            ))),
        ),
    )
}

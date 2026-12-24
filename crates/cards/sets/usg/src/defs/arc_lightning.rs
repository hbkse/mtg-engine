use crate::ids::ARC_LIGHTNING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arc Lightning: Arc Lightning deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARC_LIGHTNING, "Arc Lightning", "{2}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

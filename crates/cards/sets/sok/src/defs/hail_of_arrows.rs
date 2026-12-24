use crate::ids::HAIL_OF_ARROWS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hail of Arrows: Hail of Arrows deals X damage divided as you choose among any number of target attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAIL_OF_ARROWS, "Hail of Arrows", "{X}{W}").spell(
        // Rules 601.2b / 601.2d: X is announced, then divided with the
        // targets.
        vec![TargetSpec::object(ObjectFilter::creature().attacking()).divided_x()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

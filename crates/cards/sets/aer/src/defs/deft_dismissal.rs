use crate::ids::DEFT_DISMISSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deft Dismissal: Deft Dismissal deals 3 damage divided as you choose among one, two, or three target attacking or blocking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFT_DISMISSAL, "Deft Dismissal", "{3}{W}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::object(ObjectFilter::creature().in_combat()).divided_among_at_most(3, 3)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

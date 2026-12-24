use crate::ids::IGNITE_DISORDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ignite Disorder: Ignite Disorder deals 3 damage divided as you choose among one, two, or three target white and/or blue creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IGNITE_DISORDER, "Ignite Disorder", "{1}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![
            TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::White)
                    .color(Color::Blue),
            )
            .divided_among_at_most(3, 3),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

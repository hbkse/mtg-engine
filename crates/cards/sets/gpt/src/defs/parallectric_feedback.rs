use crate::ids::PARALLECTRIC_FEEDBACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parallectric Feedback: Parallectric Feedback deals damage to target spell's controller equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PARALLECTRIC_FEEDBACK, "Parallectric Feedback", "{3}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            },
        },
    )
}

use crate::ids::METEOR_SHOWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Meteor Shower: Meteor Shower deals X plus 1 damage divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(METEOR_SHOWER, "Meteor Shower", "{X}{X}{R}").spell(
        // Rule 601.2d: divided as it's cast.
        vec![TargetSpec::any_target().divided_amount(Amount::Plus(Box::new(Amount::X), 1))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}

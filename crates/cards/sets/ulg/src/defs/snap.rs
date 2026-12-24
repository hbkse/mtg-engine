use crate::ids::SNAP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Snap: Return target creature to its owner's hand. Untap up to two lands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNAP, "Snap", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 2,
            },
        ]),
    )
}

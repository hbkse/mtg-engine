use crate::ids::BLOW_YOUR_HOUSE_DOWN;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blow Your House Down: Up to three target creatures can't block this turn. Destroy any of them that are Walls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOW_YOUR_HOUSE_DOWN, "Blow Your House Down", "{2}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::seq(vec![
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().subtype("Wall").among_targets(),
            )),
        ]),
    )
}

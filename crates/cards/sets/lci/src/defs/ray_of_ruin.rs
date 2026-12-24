use crate::ids::RAY_OF_RUIN;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ray of Ruin: Exile target creature, Vehicle, or nonbasic land. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAY_OF_RUIN, "Ray of Ruin", "{4}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().subtype("Vehicle"),
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        ]))],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
            Effect::scry(1),
        ]),
    )
}

use crate::ids::SPATIAL_BINDING;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spatial Binding: Pay 1 life: Until your next upkeep, target permanent can't phase out.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPATIAL_BINDING, "Spatial Binding", "{U}{B}").with_ability(
        Ability::activated(
            vec![Cost::PayLife(1)],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilYourNextUpkeep,
                effect: Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantPhaseOut,
                )),
            },
        )
        .with_text("Pay 1 life: Until your next upkeep, target permanent can't phase out."),
    )
}

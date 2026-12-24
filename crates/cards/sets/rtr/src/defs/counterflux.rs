use crate::ids::COUNTERFLUX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Counterflux: This spell can't be countered.
// Counter target spell you don't control.
// Overload {1}{U}{U}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERFLUX, "Counterflux", "{U}{U}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::spell().opponent_controls(),
            )],
            Effect::counter(0),
        )
        .with_overload(
            "{1}{U}{U}{R}",
            Effect::counter_all(Some(ObjectFilter::spell().opponent_controls()), None),
        )
}

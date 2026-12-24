use crate::ids::CONSIGN_TO_MEMORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Consign to Memory: Replicate {1} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Counter target triggered ability or colorless spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSIGN_TO_MEMORY, "Consign to Memory", "{U}")
        .with_ability(Ability::replicate("{1}"))
        .spell(
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::stack_ability(ControllerFilter::Any).triggered_only(),
                TargetFilter::Object(ObjectFilter::spell().colorless()),
            ]))],
            Effect::counter(0),
        )
}

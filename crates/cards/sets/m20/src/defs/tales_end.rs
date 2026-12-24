use crate::ids::TALES_END;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Tale's End: Counter target activated ability, triggered ability, or legendary spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TALES_END, "Tale's End", "{1}{U}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::stack_ability(ControllerFilter::Any),
            TargetFilter::Object(ObjectFilter::spell().supertype(Supertype::Legendary)),
        ]))],
        Effect::counter(0),
    )
}

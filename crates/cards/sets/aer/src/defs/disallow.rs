use crate::ids::DISALLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Disallow: Counter target spell, activated ability, or triggered ability. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISALLOW, "Disallow", "{1}{U}{U}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::stack_ability(ControllerFilter::Any),
        ]))],
        Effect::counter(0),
    )
}

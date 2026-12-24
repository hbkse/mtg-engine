use crate::ids::BIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Bind: Counter target activated ability. (Mana abilities can't be targeted.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BIND, "Bind", "{1}{G}").spell(
        // Rule 115.1d: an activated ability on the stack.
        vec![TargetSpec::with_filter(
            TargetFilter::stack_ability(ControllerFilter::Any).activated_only(),
        )],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}

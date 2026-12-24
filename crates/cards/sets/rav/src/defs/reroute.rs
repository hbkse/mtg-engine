use crate::ids::REROUTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Reroute: Change the target of target activated ability with a single target. (Mana abilities can't be targeted.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REROUTE, "Reroute", "{1}{R}").spell(
        vec![TargetSpec::with_filter(
            TargetFilter::stack_ability(ControllerFilter::Any)
                .activated_only()
                .with_single_target(),
        )],
        // Rule 115.7b: to another legal target when there is one.
        Effect::seq(vec![Effect::change_target(0), Effect::draw(1)]),
    )
}

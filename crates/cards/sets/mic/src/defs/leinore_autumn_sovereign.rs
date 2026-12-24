use crate::helpers::*;
use crate::ids::LEINORE_AUTUMN_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Leinore, Autumn Sovereign: Coven — At the beginning of combat on your turn, put a +1/+1 counter on up to one target creature you control. Then if you control three or more creatures with different powers, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEINORE_AUTUMN_SOVEREIGN,
        "Leinore, Autumn Sovereign",
        "{2}{G}{W}",
        &["Human", "Noble"],
        0,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().optional()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::when(coven(), Effect::draw(1)),
            ]),
        )
        .with_text("Coven — At the beginning of combat on your turn, put a +1/+1 counter on up to one target creature you control. Then if you control three or more creatures with different powers, draw a card."),
    )
}

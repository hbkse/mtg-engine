use crate::ids::SACRED_PREY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sacred Prey: Whenever this creature becomes blocked, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SACRED_PREY, "Sacred Prey", "{G}", &["Horse"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever this creature becomes blocked, you gain 1 life."),
    )
}

use crate::helpers::*;
use crate::ids::LIGHTLESS_EVANGEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lightless Evangel: Whenever you sacrifice another creature or artifact, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTLESS_EVANGEL,
        "Lightless Evangel",
        "{1}{B}",
        &["Vampire", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(artifact_or_creature().you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you sacrifice another creature or artifact, put a +1/+1 counter on this creature."),
    )
}

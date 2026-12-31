use crate::helpers::*;
use crate::ids::THREE_TREE_SCRIBE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Three Tree Scribe: Whenever this creature or another creature you control leaves the battlefield without dying, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THREE_TREE_SCRIBE,
        "Three Tree Scribe",
        "{1}{G}",
        &["Frog", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            // Rules 700.4 / 603.10a: this creature's own departure too,
            // looking back.
            Trigger::leaves_battlefield_without_dying(this_or(creatures_you_control())),
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Whenever this creature or another creature you control leaves the battlefield without dying, put a +1/+1 counter on target creature you control."),
    )
}

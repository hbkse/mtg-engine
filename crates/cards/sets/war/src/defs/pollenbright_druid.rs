use crate::helpers::*;
use crate::ids::POLLENBRIGHT_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pollenbright Druid: When this creature enters, choose one —
// • Put a +1/+1 counter on target creature.
// • Proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLLENBRIGHT_DRUID,
        "Pollenbright Druid",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    plus_one_counter(Objects::Target(0)),
                ),
                (vec![], Effect::Proliferate),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}

use crate::helpers::*;
use crate::ids::CATHEDRAL_ACOLYTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cathedral Acolyte: Each creature you control with a counter on it has ward {1}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// {T}: Put a +1/+1 counter on target creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATHEDRAL_ACOLYTE,
        "Cathedral Acolyte",
        "{1}{G}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(have(
        creatures_you_control().with_any_counter(),
        Ability::ward("{1}", 0),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().entered_zone_this_turn(),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{T}: Put a +1/+1 counter on target creature that entered this turn."),
    )
}

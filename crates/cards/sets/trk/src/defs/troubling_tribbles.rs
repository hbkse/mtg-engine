use crate::helpers::*;
use crate::ids::TROUBLING_TRIBBLES;
use mtg_engine_core::ability::{Ability, CopyExceptions, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Troubling Tribbles: This creature can't block.
// At the beginning of your upkeep, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROUBLING_TRIBBLES,
        "Troubling Tribbles",
        "{2}{W}",
        &["Tribble"],
        0,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            token_copy(Objects::This, CopyExceptions::default()),
        )
        .with_text(
            "At the beginning of your upkeep, create a token that's a copy of this creature.",
        ),
    )
}

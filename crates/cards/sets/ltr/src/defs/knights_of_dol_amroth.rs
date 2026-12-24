use crate::helpers::*;
use crate::ids::KNIGHTS_OF_DOL_AMROTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Knights of Dol Amroth: Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHTS_OF_DOL_AMROTH,
        "Knights of Dol Amroth",
        "{3}{U}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
    )
}

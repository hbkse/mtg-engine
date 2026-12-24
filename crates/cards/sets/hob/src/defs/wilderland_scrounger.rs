use crate::helpers::*;
use crate::ids::WILDERLAND_SCROUNGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Wilderland Scrounger: Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDERLAND_SCROUNGER,
        "Wilderland Scrounger",
        "{4}{G}",
        &["Wolf"],
        3,
        6,
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2: "while" is part of the trigger event.
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: ferocious(),
            },
            vec![],
            plus_one_counter(Objects::Matching(creatures_you_control())),
        )
        .with_text("Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, put a +1/+1 counter on each creature you control."),
    )
}

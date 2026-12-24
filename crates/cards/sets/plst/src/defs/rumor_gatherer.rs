use crate::helpers::*;
use crate::ids::RUMOR_GATHERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Rumor Gatherer: Alliance — Whenever another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, draw a card instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUMOR_GATHERER,
        "Rumor Gatherer",
        "{1}{W}{W}",
        &["Elf", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::if_else(
                Condition::AmountEquals {
                    amount: Amount::ThisAbilityResolutionsThisTurn,
                    n: 2,
                },
                Effect::draw(1),
                Effect::scry(1),
            ),
        )
        .with_text("Alliance — Whenever another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, draw a card instead."),
    )
}

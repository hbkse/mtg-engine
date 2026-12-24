use crate::helpers::*;
use crate::ids::WOLVERINE_RIDERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Wolverine Riders: At the beginning of each upkeep, create a 1/1 green Elf Warrior creature token.
// Whenever another Elf you control enters, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLVERINE_RIDERS,
        "Wolverine Riders",
        "{4}{G}{G}",
        &["Elf", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::create_tokens(token("j22", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
        )
        .with_text(
            "At the beginning of each upkeep, create a 1/1 green Elf Warrior creature token.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Elf")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text(
            "Whenever another Elf you control enters, you gain life equal to its toughness.",
        ),
    )
}

use crate::helpers::*;
use crate::ids::RUTHLESS_WINNOWER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ruthless Winnower: At the beginning of each player's upkeep, that player sacrifices a non-Elf creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_WINNOWER,
        "Ruthless Winnower",
        "{3}{B}{B}",
        &["Elf", "Rogue"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::creature().not_subtype("Elf"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's upkeep, that player sacrifices a non-Elf creature of their choice."),
    )
}

use crate::helpers::*;
use crate::ids::SLEDDING_OTTER_PENGUIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Sledding Otter-Penguin: {3}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLEDDING_OTTER_PENGUIN,
        "Sledding Otter-Penguin",
        "{2}{W}",
        &["Otter", "Bird"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{3}: Put a +1/+1 counter on this creature."),
    )
}

use crate::ids::LYS_ALANA_INFORMANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lys Alana Informant: When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYS_ALANA_INFORMANT,
        "Lys Alana Informant",
        "{1}{G}",
        &["Elf", "Scout"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::surveil(1),
        )
        .with_text("When this creature enters or dies, surveil 1."),
    )
}

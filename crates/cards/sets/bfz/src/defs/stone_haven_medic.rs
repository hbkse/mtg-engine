use crate::helpers::*;
use crate::ids::STONE_HAVEN_MEDIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stone Haven Medic: {W}, {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_HAVEN_MEDIC,
        "Stone Haven Medic",
        "{1}{W}",
        &["Kor", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}"), Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{W}, {T}: You gain 1 life."),
    )
}

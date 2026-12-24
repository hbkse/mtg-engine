use crate::helpers::*;
use crate::ids::STONEWORK_PACKBEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Stonework Packbeast: Stonework Packbeast is also a Cleric, Rogue, Warrior, and Wizard.
// {2}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEWORK_PACKBEAST,
        "Stonework Packbeast",
        "{2}",
        &["Beast"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_ability(Ability::is_also_creature_types(&[
        "Cleric", "Rogue", "Warrior", "Wizard",
    ]))
    .with_ability(Ability::mana_ability(
        vec![mana("{2}")],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}

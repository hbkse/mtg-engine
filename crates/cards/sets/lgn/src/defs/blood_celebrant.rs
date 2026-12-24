use crate::helpers::*;
use crate::ids::BLOOD_CELEBRANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blood Celebrant: {B}, Pay 1 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_CELEBRANT,
        "Blood Celebrant",
        "{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{B}"), Cost::PayLife(1)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}

use crate::helpers::*;
use crate::ids::SUPPORTIVE_PARENTS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Supportive Parents: Tap two untapped creatures you control: Add one mana of any color.
// (Not {T}: summoning-sick creatures, this one included, can pay it, rule 302.6.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPPORTIVE_PARENTS,
        "Supportive Parents",
        "{2}{G}",
        &["Human", "Citizen"],
        3,
        3,
    )
    .with_ability(mana_ability(
        vec![Cost::tap_matching(creatures_you_control(), 2)],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}

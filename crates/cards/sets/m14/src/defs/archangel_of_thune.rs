use crate::helpers::*;
use crate::ids::ARCHANGEL_OF_THUNE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Archangel of Thune: Flying
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Whenever you gain life, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHANGEL_OF_THUNE,
        "Archangel of Thune",
        "{3}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one(Objects::Matching(creatures_you_control()), 1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on each creature you control."),
    )
}

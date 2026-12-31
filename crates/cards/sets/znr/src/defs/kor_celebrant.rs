use crate::helpers::*;
use crate::ids::KOR_CELEBRANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kor Celebrant: Whenever this creature or another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_CELEBRANT,
        "Kor Celebrant",
        "{2}{W}",
        &["Kor", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text(
            "Whenever this creature or another creature you control enters, you gain 1 life.",
        ),
    )
}

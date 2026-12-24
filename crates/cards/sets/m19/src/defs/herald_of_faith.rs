use crate::ids::HERALD_OF_FAITH;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Herald of Faith: Flying. Whenever this creature attacks, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_FAITH,
        "Herald of Faith",
        "{3}{W}{W}",
        &["Angel"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::gain_life(2))
            .with_text("Whenever this creature attacks, you gain 2 life."),
    )
}

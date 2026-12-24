use crate::helpers::*;
use crate::ids::TEMPLE_ELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Temple Elder: {T}: You gain 1 life. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPLE_ELDER,
        "Temple Elder",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        before_attackers_on_your_turn(Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::gain_life(1),
        ))
        .with_text(
            "{T}: You gain 1 life. Activate only during your turn, before attackers are declared.",
        ),
    )
}

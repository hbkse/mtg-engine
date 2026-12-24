use crate::helpers::*;
use crate::ids::LU_SU_WU_ADVISOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lu Su, Wu Advisor: {T}: Draw a card. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LU_SU_WU_ADVISOR,
        "Lu Su, Wu Advisor",
        "{3}{U}{U}",
        &["Human", "Advisor"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1)))
            .with_text(
                "{T}: Draw a card. Activate only during your turn, before attackers are declared.",
            ),
    )
}

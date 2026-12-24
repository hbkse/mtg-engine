use crate::helpers::*;
use crate::ids::SHU_FARMER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shu Farmer: {T}: You gain 1 life. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHU_FARMER, "Shu Farmer", "{1}{W}", &["Human"], 1, 1).with_ability(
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

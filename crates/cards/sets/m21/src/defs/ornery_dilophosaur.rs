use crate::helpers::*;
use crate::ids::ORNERY_DILOPHOSAUR;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ornery Dilophosaur: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever this creature attacks, if you control a creature with power 4 or greater, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORNERY_DILOPHOSAUR,
        "Ornery Dilophosaur",
        "{3}{G}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_attacks(),
            you_control_one(creatures_you_control().min_power(4)),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever this creature attacks, if you control a creature with power 4 or greater, this creature gets +2/+2 until end of turn."),
    )
}

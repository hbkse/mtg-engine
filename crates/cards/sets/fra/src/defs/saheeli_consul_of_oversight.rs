use crate::helpers::*;
use crate::ids::SAHEELI_CONSUL_OF_OVERSIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Saheeli, Consul of Oversight: Flying
// Whenever you scry or surveil, create a 1/1 colorless Thopter artifact creature token with flying. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAHEELI_CONSUL_OF_OVERSIGHT,
        "Saheeli, Consul of Oversight",
        "{3}{W}{W}",
        &["Human", "Advisor"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::AnyOf(vec![
                Trigger::scries(Who::You),
                Trigger::surveils(Who::You),
            ]),
            vec![],
            Effect::create_tokens(
                token("fra", token_ids::THOPTER_1_1_COLORLESS),
                1,
            ),
        )
        .with_text("Whenever you scry or surveil, create a 1/1 colorless Thopter artifact creature token with flying. This ability triggers only once each turn."),
    )
}

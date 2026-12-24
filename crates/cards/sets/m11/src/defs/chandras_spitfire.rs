use crate::ids::CHANDRAS_SPITFIRE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chandra's Spitfire: Flying. Whenever an opponent is dealt noncombat damage, this creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRAS_SPITFIRE,
        "Chandra's Spitfire",
        "{2}{R}",
        &["Elemental"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::player_dealt_damage(Who::Opponent, Some(false)),
            vec![],
            Effect::pump_self(3, 0),
        )
        .with_text("Whenever an opponent is dealt noncombat damage, this creature gets +3/+0 until end of turn."),
    )
}

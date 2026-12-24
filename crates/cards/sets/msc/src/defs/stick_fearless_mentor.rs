use crate::helpers::*;
use crate::ids::STICK_FEARLESS_MENTOR;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Stick, Fearless Mentor: First strike
// Whenever a source you control deals damage to you, exile the top card of your library. You may play it until the end of your next turn. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STICK_FEARLESS_MENTOR,
        "Stick, Fearless Mentor",
        "{1}{R}",
        &["Human", "Monk", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(
        // Rule 603.2h: it triggers only once each turn.
        Ability::triggered_once_per_turn(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever a source you control deals damage to you, exile the top card of your library. You may play it until the end of your next turn. This ability triggers only once each turn."),
    )
}

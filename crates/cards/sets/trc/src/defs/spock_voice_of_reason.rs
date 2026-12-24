use crate::helpers::*;
use crate::ids::SPOCK_VOICE_OF_REASON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spock, Voice of Reason: {2}, {T}: Draw a card for each nontoken permanent you control that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOCK_VOICE_OF_REASON,
        "Spock, Voice of Reason",
        "{2}{U}",
        &["Vulcan", "Human", "Scientist"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    ObjectFilter::permanent()
                        .you_control()
                        .token(false)
                        .entered_zone_this_turn(),
                ),
            },
        )
        .with_text(
            "{2}, {T}: Draw a card for each nontoken permanent you control that entered this turn.",
        ),
    )
}

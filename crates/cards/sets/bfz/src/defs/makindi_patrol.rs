use crate::helpers::*;
use crate::ids::MAKINDI_PATROL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Makindi Patrol: Rally — Whenever this creature or another Ally you control enters, creatures you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKINDI_PATROL,
        "Makindi Patrol",
        "{2}{W}",
        &["Human", "Knight", "Ally"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Vigilance,
            ),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain vigilance until end of turn."),
    )
}

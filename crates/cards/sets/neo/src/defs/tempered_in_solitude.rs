use crate::helpers::*;
use crate::ids::TEMPERED_IN_SOLITUDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Tempered in Solitude: Whenever a creature you control attacks alone, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEMPERED_IN_SOLITUDE, "Tempered in Solitude", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(creatures_you_control()),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("Whenever a creature you control attacks alone, exile the top card of your library. You may play that card this turn."),
        )
}

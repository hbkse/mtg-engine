use crate::helpers::*;
use crate::ids::RAIDERS_WAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Raiders' Wake: Whenever an opponent discards a card, that player loses 2 life.
// Raid — At the beginning of your end step, if you attacked this turn, target opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAIDERS_WAKE, "Raiders' Wake", "{3}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::Opponent),
                vec![],
                lose(2, PlayerRef::Triggering),
            )
            .with_text("Whenever an opponent discards a card, that player loses 2 life."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::you_attacked_this_turn(),
                vec![TargetSpec::opponent()],
                discard_for(1, PlayerRef::Target(0)),
            )
            .with_text("Raid — At the beginning of your end step, if you attacked this turn, target opponent discards a card."),
        )
}

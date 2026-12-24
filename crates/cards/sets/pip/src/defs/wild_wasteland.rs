use crate::helpers::*;
use crate::ids::WILD_WASTELAND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::turn::Step;

// Wild Wasteland: Skip your draw step.
// At the beginning of your upkeep, exile the top two cards of your library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WILD_WASTELAND, "Wild Wasteland", "{2}{R}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                may_play_top(2, None, PlayUntil::EndOfTurn),
            )
            .with_text("At the beginning of your upkeep, exile the top two cards of your library. You may play those cards this turn."),
        )
}

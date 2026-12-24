use crate::helpers::*;
use crate::ids::HARNESSER_OF_STORMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Harnesser of Storms: Whenever you cast a noncreature or Otter spell, you may exile the top card of your library. Until end of turn, you may play that card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARNESSER_OF_STORMS,
        "Harnesser of Storms",
        "{2}{R}",
        &["Otter", "Wizard"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::you_cast(
                ObjectFilter::spell().any_of(vec![
                    noncreature_spell(),
                    ObjectFilter::spell().subtype("Otter"),
                ]),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(may_play_top(1, None, PlayUntil::EndOfTurn)),
            },
        )
        .with_text("Whenever you cast a noncreature or Otter spell, you may exile the top card of your library. Until end of turn, you may play that card. This ability triggers only once each turn."),
    )
}

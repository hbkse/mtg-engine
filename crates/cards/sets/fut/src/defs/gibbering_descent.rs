use crate::helpers::*;
use crate::ids::GIBBERING_DESCENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Gibbering Descent: At the beginning of each player's upkeep, that player loses 1 life and discards a card.
// Hellbent — Skip your upkeep step if you have no cards in hand.
// Madness {2}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GIBBERING_DESCENT, "Gibbering Descent", "{4}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Triggering),
                    discard_for(1, PlayerRef::Triggering),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player loses 1 life and discards a card."),
        )
        .with_ability(Ability::as_long_as(
            hellbent(),
            StaticAbility::SkipStep {
                who: Who::You,
                step: Step::Upkeep,
            },
        ))
        .with_ability(Ability::madness("{2}{B}{B}"))
}

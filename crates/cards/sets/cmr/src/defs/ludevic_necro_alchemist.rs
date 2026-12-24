use crate::helpers::*;
use crate::ids::LUDEVIC_NECRO_ALCHEMIST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Ludevic, Necro-Alchemist: At the beginning of each player's end step, that player may draw a card if a player other than you lost life this turn.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUDEVIC_NECRO_ALCHEMIST,
        "Ludevic, Necro-Alchemist",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            // Ruling: checked only as it resolves.
            Effect::when(
                Condition::happened_this_turn(EventFilter::life_lost(Who::Opponent)),
                Effect::ChosenBy {
                    chooser: PlayerRef::Triggering,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::Triggering,
                            count: Amount::Fixed(1),
                        }),
                    }),
                },
            ),
        )
        .with_text(
            "At the beginning of each player's end step, that player may draw a card if a player other than you lost life this turn.",
        ),
    )
}

use crate::ids::TROUBLE_IN_PAIRS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Trouble in Pairs: If an opponent would begin an extra turn, that player skips that turn instead.
// Whenever an opponent attacks you with two or more creatures, draws their second card each turn, or casts their second spell each turn, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TROUBLE_IN_PAIRS, "Trouble in Pairs", "{2}{W}{W}")
        // Rules 500.7, 614.10.
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::SkipExtraTurns),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    // Creatures attacking you, not your planeswalkers.
                    Trigger::On(EventFilter::attacked(Who::Opponent).with(
                        EventPredicate::ObjectsAtLeast {
                            filter: ObjectFilter::creature().attacking_player(ControllerFilter::You),
                            n: 2,
                        },
                    )),
                    Trigger::draws(Who::Opponent, Some(2)),
                    Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 2),
                ]),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an opponent attacks you with two or more creatures, draws their second card each turn, or casts their second spell each turn, you draw a card."),
        )
}

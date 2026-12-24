use crate::ids::CORRUPTION_OF_TOWASHI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Corruption of Towashi: When this enchantment enters, incubate 4. (Create an Incubator token with four +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Whenever a permanent you control transforms or a permanent you control enters transformed, you may draw a card. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CORRUPTION_OF_TOWASHI, "Corruption of Towashi", "{4}{U}")
        .with_ability(
            Ability::when_enters(Effect::incubate(Amount::Fixed(4)))
                .with_text("When this enchantment enters, incubate 4."),
        )
        .with_ability(
            // Rule 603.2h: once it's done this turn, it doesn't trigger.
            Ability::triggered(
                Trigger::AnyOf(vec![
                    // Rule 701.27: either direction.
                    Trigger::On(
                        EventFilter::new(EventKind::Transformed)
                            .object(ObjectFilter::permanent().you_control()),
                    ),
                    // Rules 712.11a / 701.27h: entering with its back face
                    // up.
                    Trigger::On(
                        EventFilter::new(EventKind::Entered)
                            .object(ObjectFilter::permanent().you_control().transformed()),
                    ),
                ]),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::draw(1),
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever a permanent you control transforms or a permanent you control enters transformed, you may draw a card. Do this only once each turn."),
        )
}

use crate::ids::MISTER_HYDE_MONSTER_WITHIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mister Hyde, Monster Within: At the beginning of your upkeep, choose one —
// • Put a +1/+1 counter on Mister Hyde.
// • Remove a counter from a creature you control. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTER_HYDE_MONSTER_WITHIN,
        "Mister Hyde, Monster Within",
        "{2}{G}",
        &["Human", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                (vec![], Effect::plus_one_counters_on_self(1)),
                (
                    vec![],
                    // The creature is chosen as this resolves (608.2d); the
                    // counter's kind too, when it has several (122.1).
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::creature().you_control().with_any_counter(),
                            1,
                        ).named("chosen"),
                        Effect::RemoveCountersOfAnyKind {
                            from: Objects::named("chosen"),
                            count: Amount::Fixed(1),
                        }.named("counters"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("counters"),
                                n: 1,
                            },
                            Effect::draw(1),
                        ),
                    ]),
                ),
            ],
            false,
        )
        .with_text("At the beginning of your upkeep, choose one —\n• Put a +1/+1 counter on Mister Hyde.\n• Remove a counter from a creature you control. If you do, draw a card."),
    )
}

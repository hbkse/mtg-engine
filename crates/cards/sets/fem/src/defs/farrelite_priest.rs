use crate::helpers::*;
use crate::ids::FARRELITE_PRIEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::ManaType;

// Farrelite Priest: {1}: Add {W}. If this ability has been activated four or more times this turn, sacrifice this creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let earlier_activations = Amount::CountEvents {
        event: EventFilter::new(EventKind::ManaAbilityResolved).with(EventPredicate::ThisAbility),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(
        FARRELITE_PRIEST,
        "Farrelite Priest",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(mana_ability(
        vec![mana("{1}")],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![ManaType::White])),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: earlier_activations,
                    n: 3,
                },
                at_next_end_step(Effect::sacrifice(Objects::This)),
            ),
        ]),
    ))
}
